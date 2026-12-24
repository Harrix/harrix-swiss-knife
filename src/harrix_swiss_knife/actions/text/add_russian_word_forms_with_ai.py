"""Ask AI for word forms and merge them into spellcheck dictionaries."""

from __future__ import annotations

from typing import Any

from harrix_swiss_knife.actions.common.base import ActionBase
from harrix_swiss_knife.apps.common import message_box
from harrix_swiss_knife.integrations.bothub import run_bothub_request
from harrix_swiss_knife.integrations.bothub.errors import show_bothub_prompt_build_error
from harrix_swiss_knife.integrations.bothub.russian_word_forms import (
    build_russian_word_forms_prompt,
    parse_russian_word_forms,
    parse_russian_word_forms_reply,
)
from harrix_swiss_knife.spellcheck.engine import get_spell_engine
from harrix_swiss_knife.spellcheck.notepad_pp_hunspell import (
    is_notepad_pp_installed,
    is_notepad_pp_running,
    sync_hsk_user_dict_to_notepad_pp,
)
from harrix_swiss_knife.spellcheck.user_dict import add_user_words, load_user_words
from harrix_swiss_knife.spellcheck.vscode_cspell import sync_hsk_user_dict_to_vscode_cspell


class OnAddRussianWordFormsWithAI(ActionBase):
    """Expand a lemma into forms and add them to the user dictionaries."""

    icon = "📖"
    title = "Add word forms with AI…"
    bold_title = False
    cli_available = False
    quick_launcher = True

    @ActionBase.handle_exceptions("adding word forms with AI")
    def execute(self, *args: Any, **kwargs: Any) -> None:  # noqa: ARG002
        """Ask for a word, generate forms with AI, then merge into spellcheck."""
        self._run(initial_word=kwargs.get("initial_word"))

    def _run(self, *, initial_word: str | None = None) -> None:
        word = (initial_word or "").strip()
        if not word:
            entered = self.dialogs.get_text_input(
                "Word forms",
                "Enter a word (lemma). Russian and English are supported:",
            )
            if entered is None:
                return
            word = entered.strip()
        if not word:
            self.show_toast("❌ Word is empty.", duration=4000)
            return

        try:
            prompt_text = build_russian_word_forms_prompt(word, self.config)
        except ValueError as exc:
            show_bothub_prompt_build_error(None, exc)
            return

        def on_success(response_text: str) -> None:
            reply = parse_russian_word_forms_reply(response_text, lemma=word)
            forms = reply.forms
            if not forms:
                message_box.critical(None, "AI Error", "No word forms in the AI response.")
                return
            forms_text = "\n".join(forms)
            self.text_to_clipboard(forms_text)
            edited = self.dialogs.get_text_textarea(
                "Word forms",
                "Review the forms (one per line), then click OK to add them to the "
                "HSK spellcheck dictionary and sync Notepad++ / VS Code-family "
                "cSpell dictionaries when those apps are installed.",
                default_text=forms_text,
                copy_button=True,
                warning=self._unknown_word_warning(word, reply.suggestion) if reply.is_unknown else "",
                replacement_label=f"Use “{reply.suggestion[0]}”" if reply.suggestion else "",
                replacement_text="\n".join(reply.suggestion),
            )
            if edited is None:
                return
            # Only what is left in the editor: the typed word may be a rejected typo.
            final_forms = parse_russian_word_forms(edited)
            if not final_forms:
                self.show_toast("❌ No word forms to add.", duration=4000)
                return
            before = load_user_words()
            add_user_words(final_forms)
            get_spell_engine().reload_user_dictionary()
            added = [form for form in final_forms if form not in before]
            already = len(final_forms) - len(added)
            self.add_line(
                f"📖 `{final_forms[0]}`: added {len(added)} form(s) to the HSK dictionary ({already} already present).",
            )
            npp_status = self._sync_notepad_pp(final_forms)
            vscode_status = self._sync_vscode_cspell(final_forms)
            self.show_toast(
                f"✅ HSK +{len(added)} ({already} present). {npp_status}. {vscode_status}.",
                duration=7000,
            )
            self.show_result()

        def on_error(message: str) -> None:
            message_box.critical(None, "AI Error", message)

        run_bothub_request(
            None,
            self.config,
            prompt_text,
            on_success,
            on_error=on_error,
        )

    def _sync_notepad_pp(self, forms: list[str]) -> str:
        """Push HSK dictionary (+ new forms) into Notepad++ Hunspell `.usr` files."""
        if not is_notepad_pp_installed():
            self.add_line("⚠️ Notepad++ not installed — Hunspell sync skipped.")
            return "Notepad++ not installed"
        try:
            results = sync_hsk_user_dict_to_notepad_pp(self.config, extra_words=forms)
        except FileNotFoundError as exc:
            self.add_line(f"⚠️ Notepad++ dictionary skipped: {exc}")
            return "Notepad++ Hunspell folder missing"
        except OSError as exc:
            self.add_line(f"⚠️ Could not update Notepad++ dictionary: {exc}")
            return f"Notepad++ update failed: {exc}"

        if not results:
            return "Notepad++: nothing to sync"
        parts: list[str] = []
        total_added = 0
        for locale, (added, already, used_path) in results.items():
            total_added += added
            self.add_line(
                f"📝 Notepad++ `{used_path.name}` ({locale}): added {added} word(s) ({already} already present).",
            )
            parts.append(f"{used_path.name} +{added}")
        if is_notepad_pp_running():
            self.add_line(
                "Notepad++ is open — reload dictionaries: "
                "Plugins → DSpellCheck → Additional Actions → Reload Hunspell Dictionaries "
                "(or restart Notepad++). Otherwise an in-memory copy may ignore or overwrite the file.",
            )
            return f"Notepad++ {', '.join(parts)} (reload DSpellCheck)"
        if total_added == 0:
            return "Notepad++ already in sync"
        return f"Notepad++ {', '.join(parts)}"

    def _sync_vscode_cspell(self, forms: list[str]) -> str:
        """Push HSK dictionary (+ new forms) into shared cSpell + editor settings."""
        try:
            report = sync_hsk_user_dict_to_vscode_cspell(extra_words=forms)
        except OSError as exc:
            self.add_line(f"⚠️ Could not update VS Code cSpell dictionary: {exc}")
            return f"VS Code cSpell failed: {exc}"

        dict_result = report.get("dict")
        editors_raw = report.get("editors")
        editors = editors_raw if isinstance(editors_raw, dict) else {}
        if not isinstance(dict_result, tuple):
            self.add_line("⚠️ Unexpected cSpell sync report.")
            return "VS Code cSpell failed"
        try:
            added, already, dict_path = dict_result
        except ValueError:
            self.add_line("⚠️ Unexpected cSpell sync report.")
            return "VS Code cSpell failed"
        self.add_line(
            f"🧩 cSpell `{dict_path.name}`: added {added} word(s) ({already} already present).",
        )
        if not editors:
            self.add_line("⚠️ No VS Code-family User folders found — cSpell settings not wired.")
            return f"cSpell +{added} (no editors)"
        for label, status in editors.items():
            self.add_line(f"🧩 {label} settings: {status}.")
        wired = sum(1 for status in editors.values() if status in {"already", "added", "created"})
        if added == 0 and wired:
            return f"cSpell already in sync ({wired} editor(s))"
        return f"cSpell +{added} ({wired} editor(s))"

    @staticmethod
    def _unknown_word_warning(word: str, suggestion: list[str]) -> str:
        """Return the note shown under the forms of a word the AI does not know."""
        text = f"⚠️ According to the AI, there is no such word: “{word}”."
        if suggestion:
            return f"{text} Did you mean “{suggestion[0]}”?"
        return f"{text} It could not suggest a correction."
