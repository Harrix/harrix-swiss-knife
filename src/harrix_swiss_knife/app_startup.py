"""File logging, fatal-error UI, and tray application bootstrap."""

from __future__ import annotations

import faulthandler
import logging
import os
import sys
import threading
import traceback
from logging.handlers import RotatingFileHandler
from pathlib import Path
from time import perf_counter
from typing import TYPE_CHECKING, cast

import harrix_pylib as h
from PySide6.QtCore import Qt, QTimer, QtMsgType, qInstallMessageHandler
from PySide6.QtGui import QAction
from PySide6.QtWidgets import QApplication, QMessageBox

from harrix_swiss_knife import resources_rc  # noqa: F401
from harrix_swiss_knife.action_hotkeys import load_action_hotkeys
from harrix_swiss_knife.action_output_bus import ActionOutputBus
from harrix_swiss_knife.actions.common.quick_launcher_context import QuickLauncherContext, set_quick_launcher_context
from harrix_swiss_knife.actions.common.quick_launcher_registry import iter_menu_structure
from harrix_swiss_knife.actions.development.setup_data_for_hsk import run_setup_data_for_hsk_dialog
from harrix_swiss_knife.apps.common.uic_compile import install_safe_qt_translate
from harrix_swiss_knife.apps.finance.exchange_rate_fx import configure_yfinance_logging
from harrix_swiss_knife.capture_action_picker import choose_capture_hotkey_action
from harrix_swiss_knife.capture_hotkey import CAPTURE_HOTKEY_ACTIONS, CAPTURE_HOTKEY_LONG_PRESS_MS
from harrix_swiss_knife.cli_menu import CliContextMenu
from harrix_swiss_knife.config_model import get_show_main_window_on_startup
from harrix_swiss_knife.data_for_hsk import (
    ensure_missing_tracker_databases,
    needs_data_for_hsk_setup,
    persist_config_updates,
    relocate_sqlite_paths,
)
from harrix_swiss_knife.early_splash import close_early_splash, early_splash_hwnd
from harrix_swiss_knife.fluent.theme import FluentTheme
from harrix_swiss_knife.global_hotkey import GlobalHotkeyManager
from harrix_swiss_knife.installer.icon_assets import apply_window_icon, make_tray_icon
from harrix_swiss_knife.main_menu_base import set_menu_tooltips_visible_recursive
from harrix_swiss_knife.menu_structure import get_menu_structure
from harrix_swiss_knife.paths import get_config_path_str, prune_action_output_dir
from harrix_swiss_knife.qt_app_font import install_app_fonts
from harrix_swiss_knife.qt_flexible_decimal import install_flexible_decimal_separators
from harrix_swiss_knife.qt_ui_effects import install_ui_effects
from harrix_swiss_knife.qt_widget_identity_menu import install_widget_identity_context_menus
from harrix_swiss_knife.screenshot.capture import (
    clear_pending_screen_freeze,
    prepare_capture_long_press_freeze,
    shutdown_capture_worker,
    warmup_capture_worker,
)
from harrix_swiss_knife.screenshot.window_visibility import defer_until_popups_close
from harrix_swiss_knife.single_instance import acquire_tray_instance
from harrix_swiss_knife.tray_icon import TrayIcon
from harrix_swiss_knife.uv_upgrade_resume import pop_uv_upgrade_resume
from harrix_swiss_knife.win11_backdrop import ensure_windows_app_user_model_id

if TYPE_CHECKING:
    from types import TracebackType
    from typing import TextIO

    from harrix_swiss_knife.main_menu_base import MainMenuBase

# Keeps the faulthandler target alive when there is no console to dump into.
_FAULTHANDLER_FILE: TextIO | None = None


# Harmless Qt noise: phantom displays, QSvg from stock/Illustrator dumps,
# DirectWrite failing on old Windows bitmap OEM fonts (e.g. 8514oem), and
# Windows destroying overlay HWNDs outside Qt's WithinDestroy path.
_QT_IGNORED_SUBSTRINGS = (
    "monitorData: Unable to obtain handle for monitor",
    "Could not resolve property:",
    "Invalid path data; path truncated",
    "is undefined!",
    "QFont::setPointSize: Point size <= 0",
    "QWindowsWindow::setGeometry",
    "AUDCLNT_E_DEVICE_INVALIDATED",
    "IAudioClient3::GetCurrentPadding failed",
    "DirectWrite: CreateFontFaceFromHDC() failed",
    "External WM_DESTROY received for",
    # Frameless windows flush once while DWM recreates the HWND. Harmless.
    "QWindowsBackingStore::flush: GetDC failed",
    # Qt WebEngine / Chromium HDR probe on some GPUs (AI Markdown view).
    "QueryVideoProcessorCustomExtForHDR",
    "direct_composition_support.cc",
    # Popup/dialog transient parent briefly points at a native child (e.g. centralWidget).
    "must be a top level window",
    # Residual race if an editor is destroyed mid-close during screenshot conceal.
    "commitData called with an editor that does not belong to this view",
    "closeEditor called with an editor that does not belong to this view",
)
_WEBENGINE_CHROMIUM_LOG_LEVEL_FLAG = "--log-level=3"


def configure_qt_webengine_chromium_flags() -> None:
    """Quiet Chromium ERROR spam (HDR / DirectComposition) before WebEngine starts.

    These lines often bypass `qInstallMessageHandler` and print straight to
    stderr. `--log-level=3` keeps FATAL only. Existing user flags are preserved.

    """
    existing = os.environ.get("QTWEBENGINE_CHROMIUM_FLAGS", "").strip()
    if "--log-level=" in existing or "--disable-logging" in existing:
        return
    os.environ["QTWEBENGINE_CHROMIUM_FLAGS"] = (
        f"{existing} {_WEBENGINE_CHROMIUM_LOG_LEVEL_FLAG}".strip() if existing else _WEBENGINE_CHROMIUM_LOG_LEVEL_FLAG
    )


def get_log_dir() -> Path:
    """Pick a writable log directory: <repo>/logs first, then %LOCALAPPDATA%/harrix-swiss-knife/logs."""
    here = Path(__file__).resolve().parent  # src/harrix_swiss_knife
    project_root = here.parent.parent
    candidates = [project_root / "logs"]
    appdata = os.environ.get("LOCALAPPDATA") or os.environ.get("APPDATA")
    if appdata:
        candidates.append(Path(appdata) / "harrix-swiss-knife" / "logs")
    candidates.append(Path.home() / ".harrix-swiss-knife" / "logs")
    for c in candidates:
        try:
            c.mkdir(parents=True, exist_ok=True)
            test = c / ".write-test"
            test.write_text("ok", encoding="utf-8")
            test.unlink(missing_ok=True)
        except Exception:
            logging.getLogger(__name__).debug("Log dir candidate is not writable: %s", c, exc_info=True)
        else:
            return c
    return Path.cwd()


def install_diagnostic_handlers(log: logging.Logger) -> None:
    """Route uncaught errors, thread failures, segfaults, and Qt messages to stderr and log.

    Console (stderr) receives only WARNING and above; full INFO logs stay in the file handler.
    Shortcuts run the app through `pythonw.exe` (or the GUI script wrapper), where
    `sys.stderr` is `None`, so every console hookup here stays optional.

    """
    configure_qt_webengine_chromium_flags()
    stderr = _usable_stderr()
    root = logging.getLogger()
    if stderr is not None:
        stderr_handler: logging.Handler | None = None
        for h_ in root.handlers:
            if isinstance(h_, logging.StreamHandler) and h_.stream is stderr:
                stderr_handler = h_
                break
        if stderr_handler is None:
            stream_handler = logging.StreamHandler(stderr)
            stream_handler.setFormatter(logging.Formatter("%(asctime)s %(levelname)s %(name)s: %(message)s"))
            root.addHandler(stream_handler)
            stderr_handler = stream_handler
        stderr_handler.setLevel(logging.WARNING)

    def _excepthook(
        exc_type: type[BaseException],
        exc_value: BaseException,
        exc_tb: TracebackType | None,
    ) -> None:
        if issubclass(exc_type, KeyboardInterrupt):
            return
        tb_text = "".join(traceback.format_exception(exc_type, exc_value, exc_tb))
        print(tb_text, file=sys.stderr, end="")
        log.error("Uncaught exception", exc_info=(exc_type, exc_value, exc_tb))

    sys.excepthook = _excepthook

    if hasattr(threading, "excepthook"):

        def _thread_excepthook(args: threading.ExceptHookArgs) -> None:
            tb_text = "".join(traceback.format_exception(args.exc_type, args.exc_value, args.exc_traceback))
            print(tb_text, file=sys.stderr, end="")
            thread_name = getattr(args.thread, "name", args.thread)
            if args.exc_value is None:
                log.error("Uncaught exception in thread %s", thread_name)
            else:
                log.error(
                    "Uncaught exception in thread %s",
                    thread_name,
                    exc_info=(args.exc_type, args.exc_value, args.exc_traceback),
                )

        threading.excepthook = _thread_excepthook

    _enable_faulthandler(log)

    _qt_msg_levels = {
        QtMsgType.QtWarningMsg: logging.WARNING,
        QtMsgType.QtCriticalMsg: logging.ERROR,
        QtMsgType.QtFatalMsg: logging.CRITICAL,
    }

    def _qt_message_handler(msg_type: QtMsgType, context: object, message: str) -> None:
        if msg_type not in _qt_msg_levels:
            return
        if is_ignored_qt_message(message):
            return
        level = _qt_msg_levels[msg_type]
        location = ""
        if context is not None and hasattr(context, "file") and hasattr(context, "line"):
            location = f" ({context.file}:{context.line})"
        text = f"Qt: {message}{location}"
        print(text, file=sys.stderr)
        log.log(level, text)

    qInstallMessageHandler(_qt_message_handler)


def is_ignored_qt_message(message: str) -> bool:
    """Return whether a Qt message is known harmless renderer or display noise."""
    return any(part in message for part in _QT_IGNORED_SUBSTRINGS)


def log_startup_context(log: logging.Logger, log_path: Path) -> None:
    """Write one-shot startup diagnostics (Python version, argv, CWD, log path)."""
    log.info("=" * 60)
    log.info("Starting Harrix Swiss Knife")
    log.info("Log file: %s", log_path)
    log.info("Python: %s", sys.version.replace("\n", " "))
    log.info("Platform: %s", sys.platform)
    log.info("Executable: %s", sys.executable)
    log.info("Argv: %s", sys.argv)
    log.info("CWD: %s", Path.cwd())


def run_tray_application(log: logging.Logger, *, main_menu_cls: type[MainMenuBase]) -> int:
    """Create QApplication, tray, main window, and run until the event loop exits."""
    from harrix_swiss_knife.spellcheck import install_spellcheck  # noqa: PLC0415

    startup_t0 = perf_counter()
    config: dict = h.dev.config_load(get_config_path_str())

    _log_startup_phase(log, "Creating QApplication", startup_t0)
    ensure_windows_app_user_model_id()
    # Required before QApplication when QWebEngineView is used later (AI Markdown).
    # Without it Chromium can FATAL with CalledOnValidBrowserThread / Unknown Thread.
    if QApplication.instance() is None:
        QApplication.setAttribute(Qt.ApplicationAttribute.AA_ShareOpenGLContexts, on=True)
    existing = QApplication.instance()
    app = cast("QApplication", existing) if existing is not None else QApplication(sys.argv)
    app.setQuitOnLastWindowClosed(False)
    _prime_qt_webengine_on_main_thread(log)
    apply_window_icon(app)
    install_flexible_decimal_separators(app)
    install_spellcheck(app)
    install_app_fonts(app)
    install_ui_effects(app)
    install_widget_identity_context_menus(app)
    install_safe_qt_translate()
    FluentTheme.instance().load_from_config(config)
    if early_splash_hwnd():
        _log_startup_phase(log, "Startup splash already visible", startup_t0)

    tray_ready = False
    pending_show = False
    tray_icon_holder: TrayIcon | None = None

    def show_command_cards() -> None:
        nonlocal pending_show
        if tray_icon_holder is None or not tray_ready:
            pending_show = True
            return
        tray_icon_holder.show_command_window()

    if acquire_tray_instance(show_command_cards) is None:
        log.info("Another instance is already running; asked it to show the command window")
        close_early_splash()
        return 0

    output_bus = ActionOutputBus()
    placeholder_menu = _make_placeholder_menu()

    _log_startup_phase(log, "Creating tray icon", startup_t0)
    tray_icon = TrayIcon(make_tray_icon(), menu=placeholder_menu)
    tray_icon_holder = tray_icon
    tray_icon.setToolTip("Harrix Swiss Knife — Python")
    tray_icon.show()
    _log_startup_phase(log, "Tray visible", startup_t0)

    if not tray_icon.isSystemTrayAvailable():
        log.warning("System tray is not available on this system; tray icon will not be visible.")
    if not tray_icon.isVisible():
        log.warning("Tray icon failed to become visible. Windows may hide tray icons by default.")

    show_main_window = get_show_main_window_on_startup(config)

    def finish_startup() -> None:
        nonlocal tray_ready
        try:
            _log_startup_phase(log, "Building main menu", startup_t0)
            main_menu = main_menu_cls(output_bus=output_bus, config=config)
            set_menu_tooltips_visible_recursive(main_menu.menu)
            tray_icon.setContextMenu(main_menu.menu)
            tray_icon.menu = main_menu.menu
            _log_startup_phase(log, "Main menu ready", startup_t0)
            tray_ready = True
        finally:
            close_early_splash()

        if show_main_window or pending_show:
            log.info("Showing main window on startup")
            tray_icon.show_command_window()

        _offer_data_for_hsk_setup_if_needed(config, log)
        _apply_uv_upgrade_resume(output_bus, log)
        QTimer.singleShot(500, warmup_capture_worker)

    def _offer_data_for_hsk_setup_if_needed(cfg: dict, startup_log: logging.Logger) -> None:
        remapped = relocate_sqlite_paths(cfg)
        if remapped:
            persist_config_updates(remapped)
            startup_log.info("Remapped unreachable database path(s): %s", ", ".join(sorted(remapped)))
        created = ensure_missing_tracker_databases(cfg)
        if created:
            startup_log.info("Created missing tracker database(s): %s", ", ".join(created))
        if not needs_data_for_hsk_setup(cfg):
            return
        reply = QMessageBox.question(
            None,
            "Set up personal data folder?",
            (
                "Harrix Swiss Knife can create a `data-for-hsk` folder with SQLite databases "
                "and Notes subfolders outside the application directory.\n\n"
                "Recommended before using Finance, Food, Fitness, Habits, Quick paste, "
                "and note actions.\n\n"
                "You can also run Dev → Set up data-for-hsk later."
            ),
            QMessageBox.StandardButton.Yes | QMessageBox.StandardButton.No,
            QMessageBox.StandardButton.Yes,
        )
        if reply != QMessageBox.StandardButton.Yes:
            startup_log.info("User skipped data-for-hsk setup on first run")
            return
        run_setup_data_for_hsk_dialog(cfg, parent=None, log=startup_log)

    QTimer.singleShot(0, finish_startup)
    QTimer.singleShot(0, prune_action_output_dir)

    context = QuickLauncherContext(
        output_bus=output_bus,
        menu_structure_provider=get_menu_structure,
        parent=None,
    )
    set_quick_launcher_context(context)

    hotkey_manager = GlobalHotkeyManager(app) if sys.platform == "win32" else None
    if hotkey_manager is not None:
        action_by_name = {cls.__name__: cls for cls in iter_menu_structure(get_menu_structure())}

        def run_hotkey_action(
            action_name: str,
            _popup_attempt: int = 0,
            *,
            freeze_ready: bool = False,
        ) -> None:
            # Capture short-press must freeze before dismissing menus/combos so
            # they remain in the keep-visible overlay (same order as long-press).
            capture_family = action_name in CAPTURE_HOTKEY_ACTIONS
            if capture_family and not freeze_ready:
                prepare_capture_long_press_freeze()
                freeze_ready = True
            if defer_until_popups_close(
                lambda name=action_name, attempt=_popup_attempt + 1, ready=freeze_ready: run_hotkey_action(
                    name,
                    attempt,
                    freeze_ready=ready,
                ),
                attempt=_popup_attempt,
            ):
                return
            action_cls = action_by_name.get(action_name)
            if action_cls is None:
                log.warning("Hotkey bound to unknown action %r", action_name)
                if capture_family:
                    clear_pending_screen_freeze()
                return
            try:
                action_cls(parent=None, output_bus=output_bus)()
            except Exception:
                log.exception("Hotkey action %s failed", action_name)
            finally:
                # Leftover freeze if the action never opened an overlay; no-op when
                # capture already consumed it. Long-press passes freeze_ready and
                # also clears in its own finally.
                if capture_family:
                    clear_pending_screen_freeze()

        def run_capture_long_press(
            action_name: str,
            _popup_attempt: int = 0,
            *,
            freeze_ready: bool = False,
        ) -> None:
            # Freeze while menus/combos are still open, then dismiss popups so the
            # picker and overlay can receive mouse input.
            if not freeze_ready:
                prepare_capture_long_press_freeze()
                freeze_ready = True
            if defer_until_popups_close(
                lambda name=action_name, attempt=_popup_attempt + 1: run_capture_long_press(
                    name,
                    attempt,
                    freeze_ready=True,
                ),
                attempt=_popup_attempt,
            ):
                return
            try:
                try:
                    chosen = choose_capture_hotkey_action(parent=None)
                except Exception:
                    log.exception("Capture hotkey picker failed")
                    return
                if chosen:
                    # Keep the pre-picker freeze; do not re-grab after menus closed.
                    run_hotkey_action(chosen, freeze_ready=True)
            finally:
                # Leftover freeze if the picker was cancelled or the action never
                # opened an overlay; no-op when capture already consumed it.
                clear_pending_screen_freeze()

        bindings = load_action_hotkeys(config)
        hotkey_manager.set_long_press_actions(
            CAPTURE_HOTKEY_ACTIONS,
            hold_ms=CAPTURE_HOTKEY_LONG_PRESS_MS,
        )
        hotkey_manager.registration_failed.connect(lambda msg: log.warning("Global hotkey: %s", msg))
        registered = hotkey_manager.register_all(bindings)
        log.info("Registered %s global hotkey(s) from config.json", registered)
        hotkey_manager.action_triggered.connect(
            run_hotkey_action,
            Qt.ConnectionType.QueuedConnection,
        )
        hotkey_manager.action_long_press.connect(
            run_capture_long_press,
            Qt.ConnectionType.QueuedConnection,
        )

    if hotkey_manager is not None:
        app.aboutToQuit.connect(hotkey_manager.unregister_all)
    app.aboutToQuit.connect(_on_about_to_quit)

    _log_startup_phase(log, "Entering Qt event loop", startup_t0)
    rc = app.exec()
    log.info("Qt event loop exited with code %s", rc)
    return rc


def setup_file_logging() -> Path:
    """Add a rotating file handler so we can diagnose tray-not-appearing issues."""
    log_dir = get_log_dir()
    log_path = log_dir / "main.log"
    root = logging.getLogger()
    if not any(isinstance(h_, RotatingFileHandler) for h_ in root.handlers):
        fh = RotatingFileHandler(str(log_path), maxBytes=2_000_000, backupCount=3, encoding="utf-8")
        fh.setLevel(logging.INFO)
        fh.setFormatter(logging.Formatter("%(asctime)s %(levelname)s %(name)s: %(message)s"))
        root.addHandler(fh)
    if root.level == logging.NOTSET or root.level > logging.INFO:
        root.setLevel(logging.INFO)
    # Finance FX updates: yfinance WARNING/ERROR (SSL crumb, empty history) spam stderr otherwise.
    configure_yfinance_logging()
    return log_path


def show_fatal_error_dialog(text: str) -> None:
    """Try to show a Qt error dialog when the app fails before reaching the tray."""
    try:
        if QApplication.instance() is None:
            QApplication(sys.argv)
        QMessageBox.critical(None, "Harrix Swiss Knife - Error", text)
    except Exception:
        logging.getLogger(__name__).debug("Failed to show Qt error dialog.", exc_info=True)


def _apply_uv_upgrade_resume(output_bus: ActionOutputBus, log: logging.Logger) -> None:
    """Reopen the maintenance checklist after a detached uv package upgrade."""
    resume = pop_uv_upgrade_resume()
    if resume is None or not resume["reopen_maintenance_checklist"]:
        return
    from harrix_swiss_knife.actions.apps.maintenance_checklist import (  # noqa: PLC0415
        OnRunMaintenanceChecklist,
    )

    log.info("Restoring maintenance checklist after uv package upgrade")
    OnRunMaintenanceChecklist(output_bus=output_bus)()
    dialog = OnRunMaintenanceChecklist.checklist_dialog
    if dialog is not None:
        dialog.apply_restored_session_done(resume["maintenance_session_done"])


def _dispose_overlay_singletons() -> None:
    """Tear down frameless overlay singletons before Qt tears down the event loop."""
    # Lazy: overlay modules are heavy and unused unless the user opened them.
    from harrix_swiss_knife.actions.common.quick_launcher_dialog import (  # noqa: PLC0415
        QuickLauncherDialog,
    )
    from harrix_swiss_knife.apps.snippets.dialog import SnippetsDialog  # noqa: PLC0415

    QuickLauncherDialog.dispose_instance()
    SnippetsDialog.dispose_instance()


def _enable_faulthandler(log: logging.Logger) -> None:
    """Dump native crashes to stderr, or to `<logs>/faulthandler.log` when there is no console."""
    global _FAULTHANDLER_FILE  # noqa: PLW0603
    stderr = _usable_stderr()
    if stderr is not None:
        try:
            faulthandler.enable(file=stderr, all_threads=True)
        except (AttributeError, OSError, RuntimeError, ValueError):
            log.debug("faulthandler could not use stderr", exc_info=True)
        else:
            return
    try:
        crash_file = (get_log_dir() / "faulthandler.log").open("a", encoding="utf-8", buffering=1)
        faulthandler.enable(file=crash_file, all_threads=True)
    except (OSError, RuntimeError, ValueError):
        log.debug("faulthandler not enabled (no usable stderr or log file)", exc_info=True)
    else:
        _FAULTHANDLER_FILE = crash_file


def _log_startup_phase(log: logging.Logger, label: str, startup_t0: float) -> None:
    """Log a startup phase with elapsed seconds since tray bootstrap began."""
    log.info("%s (+%.3fs)", label, perf_counter() - startup_t0)


def _make_placeholder_menu() -> CliContextMenu:
    """Minimal tray menu shown before the full menu is built."""
    menu = CliContextMenu()
    loading = QAction("Loading…")
    loading.setEnabled(False)
    menu.addAction(loading)
    exit_action = QAction("Exit")
    exit_action.triggered.connect(QApplication.quit)
    menu.addAction(exit_action)
    return menu


def _on_about_to_quit() -> None:
    """Stop background QThreads, then drop overlay singletons.

    Qt 6.12 calls `qFatal` when a still-running `QThread` is destroyed, which
    aborts the process during tray Exit / restart. Join workers first.

    """
    from harrix_swiss_knife.actions.common.base import stop_active_action_workers  # noqa: PLC0415
    from harrix_swiss_knife.apps.finance.exchange_rates_operations import (  # noqa: PLC0415
        join_released_qthreads,
    )
    from harrix_swiss_knife.apps.git_commit.window import stop_active_git_commit_window  # noqa: PLC0415
    from harrix_swiss_knife.integrations.bothub.qt_runner import (  # noqa: PLC0415
        stop_active_bothub_workers,
    )
    from harrix_swiss_knife.single_instance import release_held_instance  # noqa: PLC0415

    stop_active_bothub_workers()
    stop_active_action_workers()
    # Git commit window keeps unparented QThreads for scans / Charts / summary.
    stop_active_git_commit_window()
    # Finance may have detached exchange-rate workers while a yfinance call is in flight.
    join_released_qthreads()
    shutdown_capture_worker()
    release_held_instance()
    _dispose_overlay_singletons()


def _prime_qt_webengine_on_main_thread(log: logging.Logger) -> None:
    """Import WebEngine on the GUI thread so Chromium binds to the correct Qt main thread.

    Lazy first use from a dialog can race worker threads (BotHub probes) and trip
    `CalledOnValidBrowserThread` FATAL checks on Windows.

    """
    try:
        from PySide6.QtWebEngineWidgets import QWebEngineView  # noqa: F401, PLC0415
    except Exception:
        log.debug("Qt WebEngine not available; AI Markdown will use Qt fallback", exc_info=True)


def _usable_stderr() -> TextIO | None:
    """Return `sys.stderr` when it can be written to, else `None` (pythonw has no console)."""
    stream = sys.stderr
    if stream is None:
        return None
    write = getattr(stream, "write", None)
    if not callable(write):
        return None
    return stream
