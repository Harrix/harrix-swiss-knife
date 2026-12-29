//! GPUI Fluent / gpui-kit widget gallery — Python `OnFluentGallery` shell.

use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::alert::Alert;
use gpui_kit::component::avatar::Avatar;
use gpui_kit::component::breadcrumb::{Breadcrumb, BreadcrumbItem};
use gpui_kit::component::button::{Button, ButtonVariants as _, DropdownButton};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::color_picker::{ColorPicker, ColorPickerState};
use gpui_kit::component::combobox::{Combobox, ComboboxState};
use gpui_kit::component::dialog::DialogFooter;
use gpui_kit::component::input::{
    Editor, EditorState, Input, InputContentType, InputEvent, InputState, NumberInput, OtpInput,
    OtpState, Textarea, TextareaState,
};
use gpui_kit::component::link::Link;
use gpui_kit::component::list::ListItem;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::pagination::Pagination;
use gpui_kit::component::popover::Popover;
use gpui_kit::component::progress::{Progress, ProgressCircle};
use gpui_kit::component::radio::Radio;
use gpui_kit::component::rating::Rating;
use gpui_kit::component::scroll::{ScrollableElement as _, Scrollbar};
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::separator::Separator;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::status_bar::StatusBar;
use gpui_kit::component::stepper::{Stepper, StepperItem};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::text::TextView;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::tree::{tree as tree_view, TreeItem, TreeState};
use gpui_kit::component::Selectable as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::{
    Disableable as _, Icon, IconName, IndexPath, Placement, TitleBar, WindowExt as _,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

use crate::caption_chrome::{hexa, px_f32};
use crate::identity_menu::{div, h_flex, v_flex};
use crate::soft_calendar::{
    days_in_month, month_labels, CivilDate, SoftCalPanel, SoftCalendarModel, POPUP_WIDTH, WEEKDAYS,
};

const GALLERY_EMOJIS: &[&str] = &[
    "😀", "😃", "😄", "😁", "😅", "😂", "🤣", "😊", "😇", "🙂", "😉", "😍", "😘", "😜", "🤔", "😎",
    "🤝", "👍", "👎", "👏", "🙏", "💪", "✅", "❌", "⭐", "🔥", "💡", "📌", "📎", "📝", "📦", "🚀",
    "🎉", "☕", "🍕", "🌈", "☀️",
];
/// Expanded nav width — Python `FluentNavigationWindow`.
const SIDEBAR_W: f32 = 240.;
/// Compact nav width — Python `_NAV_COMPACT_WIDTH`.
const SIDEBAR_COMPACT_W: f32 = 48.;
const NAV_ITEM_H: f32 = 36.;
const NAV_ICON: f32 = 16.;
const NAV_INDICATOR_W: f32 = 3.;
const NAV_INDICATOR_H: f32 = 16.;
pub const WINDOW_TITLE: &str = "Fluent widget gallery - Harrix Swiss Knife";
const TEXT_FIELD_W: f32 = 200.;
const STATUS_CRITICAL: u32 = 0x00C4_2B1C;
const STATUS_SUCCESS: u32 = 0x000F_7B0F;
const ROLLER_ROW_H: f32 = 40.;
const ROLLER_VISIBLE: i32 = 7;
const ROLLER_W: f32 = 80.;
const CODE_SAMPLE: &str = "def hello(name: str) -> str:\n    \"\"\"Greet.\"\"\"\n    return f\"Hello, {name}!\"  # comment\n";
const MARKDOWN_SAMPLE: &str = "# Title\n\nSome **bold** text and `code`.\n\n- One\n- Two\n";
const LOG_LEVELS: [(&str, i32); 4] = [("Debug", 10), ("Info", 20), ("Warning", 30), ("Error", 40)];
const LOG_RECORDS: [(i32, &str); 2] = [
    (20, "12:00:00  INFO     Started"),
    (30, "12:00:05  WARNING  Slow response"),
];
const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const QR_HARRIX: [[bool; 25]; 25] = [
    [
        true, true, true, true, true, true, true, false, true, true, false, false, true, false,
        true, false, false, false, true, true, true, true, true, true, true,
    ],
    [
        true, false, false, false, false, false, true, false, true, false, false, true, false,
        true, false, false, true, false, true, false, false, false, false, false, true,
    ],
    [
        true, false, true, true, true, false, true, false, true, true, false, true, false, true,
        true, false, false, false, true, false, true, true, true, false, true,
    ],
    [
        true, false, true, true, true, false, true, false, false, false, true, true, false, true,
        true, true, true, false, true, false, true, true, true, false, true,
    ],
    [
        true, false, true, true, true, false, true, false, true, true, false, true, true, true,
        true, false, true, false, true, false, true, true, true, false, true,
    ],
    [
        true, false, false, false, false, false, true, false, false, true, true, false, true, true,
        true, false, false, false, true, false, false, false, false, false, true,
    ],
    [
        true, true, true, true, true, true, true, false, true, false, true, false, true, false,
        true, false, true, false, true, true, true, true, true, true, true,
    ],
    [
        false, false, false, false, false, false, false, false, false, true, true, true, false,
        true, false, true, false, false, false, false, false, false, false, false, false,
    ],
    [
        true, false, false, true, true, true, true, true, true, false, false, true, false, true,
        true, true, true, true, false, false, true, false, true, true, true,
    ],
    [
        true, false, false, true, false, true, false, false, true, false, true, true, false, true,
        true, true, false, false, false, true, true, true, true, true, false,
    ],
    [
        true, false, true, true, true, true, true, true, true, true, true, false, true, false,
        true, true, false, true, false, true, false, true, false, false, true,
    ],
    [
        false, false, false, true, false, false, false, true, false, false, false, false, true,
        false, false, true, false, false, true, true, false, true, true, true, true,
    ],
    [
        true, true, false, true, false, false, true, true, false, true, true, true, true, false,
        false, false, true, false, true, true, false, false, false, false, true,
    ],
    [
        true, true, false, true, true, false, false, false, false, true, true, false, false, true,
        true, true, false, true, false, false, true, false, false, true, false,
    ],
    [
        true, true, false, false, true, true, true, false, false, false, true, true, true, true,
        false, true, true, true, true, false, true, true, true, true, true,
    ],
    [
        true, false, true, false, true, true, false, false, false, true, false, true, false, false,
        false, true, true, false, true, true, false, true, true, false, true,
    ],
    [
        true, false, true, false, false, false, true, true, false, false, true, false, true, true,
        false, true, true, true, true, true, true, false, true, true, false,
    ],
    [
        false, false, false, false, false, false, false, false, true, false, true, true, true,
        false, true, false, true, false, false, false, true, false, true, true, false,
    ],
    [
        true, true, true, true, true, true, true, false, true, true, false, true, true, false,
        true, false, true, false, true, false, true, false, false, false, true,
    ],
    [
        true, false, false, false, false, false, true, false, true, false, false, false, true,
        true, true, true, true, false, false, false, true, false, false, true, true,
    ],
    [
        true, false, true, true, true, false, true, false, true, true, false, true, false, false,
        true, true, true, true, true, true, true, false, false, false, false,
    ],
    [
        true, false, true, true, true, false, true, false, true, false, false, true, false, false,
        false, true, true, true, true, false, false, false, false, true, true,
    ],
    [
        true, false, true, true, true, false, true, false, false, true, false, true, false, true,
        true, false, false, true, false, false, true, true, true, true, true,
    ],
    [
        true, false, false, false, false, false, true, false, false, false, false, true, true,
        false, false, true, false, true, false, true, true, false, true, true, true,
    ],
    [
        true, true, true, true, true, true, true, false, true, true, true, false, true, false,
        false, false, true, true, true, false, false, true, false, false, true,
    ],
];

type GallerySelect = SelectState<SearchableVec<&'static str>>;
type GalleryCombo = ComboboxState<SearchableVec<&'static str>>;
type GalleryScreenSelect = SelectState<SearchableVec<SharedString>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Apps,
    Basic,
    Text,
    Display,
    Cards,
    Navigation,
    Collections,
    Dialogs,
    Pickers,
    Editors,
    System,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CalTarget {
    Popup,
    Inline,
    Fluent,
    FluentPicker,
}

#[derive(Clone, Copy)]
enum RollerId {
    Standalone,
    DateDay,
    DateMonth,
    DateYear,
    TimeHour,
    TimeMinute,
    PairLeft,
    PairRight,
}

impl Page {
    fn all() -> &'static [Page] {
        &[
            Page::Apps,
            Page::Basic,
            Page::Text,
            Page::Display,
            Page::Cards,
            Page::Navigation,
            Page::Collections,
            Page::Dialogs,
            Page::Pickers,
            Page::Editors,
            Page::System,
        ]
    }

    fn title(self) -> &'static str {
        match self {
            Page::Apps => "Apps chrome",
            Page::Basic => "Basic input",
            Page::Text => "Text and selection",
            Page::Display => "Status and info",
            Page::Cards => "Cards",
            Page::Navigation => "Navigation",
            Page::Collections => "Collections",
            Page::Dialogs => "Dialogs and flyouts",
            Page::Pickers => "Date and time",
            Page::Editors => "Editors",
            Page::System => "System helpers",
        }
    }

    /// Lucide IDs from Python `build_gallery`.
    fn icon(self) -> LucideIcon {
        match self {
            Page::Apps => LucideIcon::AppWindow,
            Page::Basic => LucideIcon::MousePointerClick,
            Page::Text => LucideIcon::TextCursorInput,
            Page::Display => LucideIcon::Info,
            Page::Cards => LucideIcon::LayoutGrid,
            Page::Navigation => LucideIcon::Navigation,
            Page::Collections => LucideIcon::List,
            Page::Dialogs => LucideIcon::MessageSquare,
            Page::Pickers => LucideIcon::Calendar,
            Page::Editors => LucideIcon::Code,
            Page::System => LucideIcon::Monitor,
        }
    }
}

#[derive(Clone, Copy)]
struct Palette {
    window_bg: Hsla,
    titlebar_bg: Hsla,
    sidebar_bg: Hsla,
    tile_bg: Hsla,
    border: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    accent: Hsla,
    hover: Hsla,
    selection: Hsla,
}

impl Palette {
    fn from_dark(dark: bool) -> Self {
        if dark {
            Self {
                window_bg: hexa(0x20_20_20, 0.40),
                titlebar_bg: hexa(0x1C_1C_1C, 0.0),
                sidebar_bg: hexa(0x00_00_00, 0.0),
                tile_bg: hexa(0xFF_FF_FF, 0.06),
                border: hexa(0xFF_FF_FF, 0.08),
                text: hexa(0xFF_FF_FF, 0.94),
                text_secondary: hexa(0xFF_FF_FF, 0.70),
                accent: hexa(0x8F_BB_E0, 1.0),
                hover: hexa(0xFF_FF_FF, 0.08),
                selection: hexa(0x3A_78_BC, 0.35),
            }
        } else {
            Self {
                window_bg: crate::caption_chrome::light_window_bg(),
                titlebar_bg: hexa(0xEB_EB_EB, 0.0),
                sidebar_bg: hexa(0xFF_FF_FF, 0.0),
                tile_bg: hexa(0xFF_FF_FF, 0.85),
                border: hexa(0x00_00_00, 0.07),
                text: hexa(0x00_00_00, 0.90),
                text_secondary: hexa(0x00_00_00, 0.62),
                accent: hexa(0x3A_78_BC, 1.0),
                hover: hexa(0xF3_F7_FB, 1.0),
                selection: hexa(0xEA_F1_F8, 1.0),
            }
        }
    }
}

fn run_shell_command(command: &str) -> (String, i32) {
    let mut process = if cfg!(windows) {
        let mut command_line = Command::new("cmd.exe");
        command_line.args(["/c", command]);
        command_line
    } else {
        let mut command_line = Command::new("/bin/sh");
        command_line.args(["-c", command]);
        command_line
    };
    match process.output() {
        Ok(output) => {
            let mut text = decode_shell_bytes(&output.stdout);
            let err = decode_shell_bytes(&output.stderr);
            if !err.is_empty() {
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&err);
            }
            (text, output.status.code().unwrap_or(-1))
        }
        Err(err) => (err.to_string(), -1),
    }
}

fn decode_shell_bytes(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn rgba_to_render_image(w: u32, h: u32, mut rgba: Vec<u8>) -> Option<Arc<RenderImage>> {
    // GPUI GPU path expects premultiplied BGRA (same as its SVG renderer).
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buffer = RgbaImage::from_raw(w, h, rgba)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_const([
        Frame::new(buffer),
    ]))))
}

fn gallery_tree_items(filter: &str) -> Vec<TreeItem> {
    let folded = filter.trim().to_lowercase();
    let matches = |label: &str| folded.is_empty() || label.to_lowercase().contains(&folded);
    let report = matches("Report.md") || matches("Work") || matches("Documents");
    let list = matches("List.md") || matches("Home") || matches("Documents");
    let mut children = Vec::new();
    if report {
        children.push(
            TreeItem::new("Documents/Work", "Work")
                .expanded(true)
                .child(TreeItem::new("Documents/Work/Report.md", "Report.md")),
        );
    }
    if list {
        children.push(
            TreeItem::new("Documents/Home", "Home")
                .expanded(true)
                .child(TreeItem::new("Documents/Home/List.md", "List.md")),
        );
    }
    if children.is_empty() {
        Vec::new()
    } else {
        vec![TreeItem::new("Documents", "Documents")
            .expanded(true)
            .children(children)]
    }
}

fn format_key_binding(keystroke: &Keystroke) -> String {
    let mut parts = Vec::new();
    if keystroke.modifiers.control {
        parts.push("Ctrl".to_string());
    }
    if keystroke.modifiers.alt {
        parts.push("Alt".to_string());
    }
    if keystroke.modifiers.shift {
        parts.push("Shift".to_string());
    }
    if keystroke.modifiers.platform {
        parts.push("Win".to_string());
    }
    let key = if keystroke.key.len() == 1 {
        keystroke.key.to_uppercase()
    } else {
        let mut chars = keystroke.key.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => String::new(),
        }
    };
    if !key.is_empty() {
        parts.push(key);
    }
    parts.join("+")
}

fn apply_theme(dark: bool, cx: &mut App) {
    Theme::change(
        if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        None,
        cx,
    );
    let mut theme = Theme::global(cx).clone();
    theme.background = gpui_kit::transparent_black();
    Theme::global_mut(cx).clone_from(&theme);
    crate::field_chrome::apply_to_theme(cx);
    crate::fonts::apply_ui_font(cx);
}

pub struct GalleryView {
    caption_icon: PathBuf,
    dark: bool,
    page: Page,
    nav_compact: bool,
    check: bool,
    toggle: bool,
    pill: bool,
    switch_on: bool,
    basic_on: bool,
    basic_check: bool,
    radio: bool,
    rating: usize,
    emoji: SharedString,
    emoji_open: bool,
    slider: Entity<SliderState>,
    name_input: Entity<InputState>,
    apps_date_input: Entity<InputState>,
    code_editor: Entity<EditorState>,
    terminal_input: Entity<InputState>,
    terminal_lines: Vec<SharedString>,
    terminal_running: bool,
    terminal_clear: bool,
    log_level: Entity<GallerySelect>,
    text_line: Entity<InputState>,
    text_search: Entity<InputState>,
    text_password: Entity<InputState>,
    text_suggest: Entity<GalleryCombo>,
    text_auto: Entity<GalleryCombo>,
    text_spin: Entity<InputState>,
    text_dspin: Entity<InputState>,
    text_number: f64,
    text_combo: Entity<GallerySelect>,
    text_edit_combo: Entity<GalleryCombo>,
    text_multi: Entity<GalleryCombo>,
    text_tree: Entity<TreeState>,
    text_tree_filter: Entity<InputState>,
    text_tree_open: bool,
    text_tree_label: SharedString,
    text_key: SharedString,
    text_key_recording: bool,
    text_key_focus: FocusHandle,
    text_selector: usize,
    text_otp: Entity<OtpState>,
    text_plain: Entity<TextareaState>,
    text_rich: Entity<TextareaState>,
    transfer_left: Vec<SharedString>,
    transfer_right: Vec<SharedString>,
    transfer_left_sel: Vec<usize>,
    transfer_right_sel: Vec<usize>,
    transfer_left_filter: Entity<InputState>,
    transfer_right_filter: Entity<InputState>,
    display_tag_closed: bool,
    display_tag_checked: bool,
    display_step: usize,
    card_theme_on: bool,
    card_expander_open: bool,
    card_expander_on: bool,
    card_expander_content_on: bool,
    card_reminder_dismissed: bool,
    card_popular_hover: bool,
    nav_pivot: usize,
    nav_page: usize,
    nav_item: usize,
    nav_doc_tab: usize,
    nav_ribbon: usize,
    nav_crumb: usize,
    coll_list: usize,
    coll_view: usize,
    coll_carousel: usize,
    dialog_input: Entity<InputState>,
    dialog_color: Entity<ColorPickerState>,
    dialog_popconfirm: bool,
    dialog_flyout: bool,
    dialog_tip: bool,
    dialog_message_bar: bool,
    dialog_splash: bool,
    dialog_spotlight: bool,
    dialog_wizard: bool,
    dialog_wizard_step: usize,
    dialog_info: [bool; 4],
    dialog_note_a: bool,
    dialog_note_b: bool,
    dialog_tip_bounds: Bounds<Pixels>,
    sidebar_scroll: ScrollHandle,
    page_scroll: ScrollHandle,
    status: String,
    date_field_date: CivilDate,
    date_popup_open: bool,
    date_popup_cal: SoftCalendarModel,
    inline_cal: SoftCalendarModel,
    date_field_bounds: Bounds<Pixels>,
    fluent_cal: SoftCalendarModel,
    fluent_picker_date: CivilDate,
    fluent_picker_cal: SoftCalendarModel,
    fluent_picker_open: bool,
    fluent_picker_bounds: Bounds<Pixels>,
    roller_day: usize,
    roller_date: CivilDate,
    roller_date_open: bool,
    roller_date_draft: [usize; 3],
    roller_date_bounds: Bounds<Pixels>,
    roller_hour: usize,
    roller_minute: usize,
    roller_time_open: bool,
    roller_time_draft: [usize; 2],
    roller_time_bounds: Bounds<Pixels>,
    roller_pair: Option<(usize, usize)>,
    roller_pair_open: bool,
    roller_pair_draft: [usize; 2],
    roller_pair_bounds: Bounds<Pixels>,
    system_screen: Entity<GalleryScreenSelect>,
    system_blur: Entity<SliderState>,
    system_source: Option<hsk_win::CapturedScreen>,
    system_preview: Option<Arc<RenderImage>>,
    system_preview_message: SharedString,
    system_busy: bool,
    system_preview_gen: u64,
    _apps_date_sub: Subscription,
    _text_tree_sub: Subscription,
    _text_tree_filter_sub: Subscription,
    _transfer_left_filter_sub: Subscription,
    _transfer_right_filter_sub: Subscription,
    _terminal_sub: Subscription,
    _system_blur_sub: Subscription,
}

impl GalleryView {
    fn new(caption_icon: PathBuf, dark: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        window.on_window_should_close(cx, |_window, _cx| {
            hsk_win::hide_gpui_window(WINDOW_TITLE);
            false
        });
        crate::window_placement::place_opened_app_window(WINDOW_TITLE);
        crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        window.defer(cx, |window, _| {
            crate::window_placement::place_opened_app_window(WINDOW_TITLE);
            crate::caption_chrome::raise_app_window(window, WINDOW_TITLE);
        });
        apply_theme(dark, cx);
        let today = CivilDate::today();
        let apps_date_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("yyyy-MM-dd")
                .default_value(today.format())
        });
        let apps_date_sub =
            cx.subscribe(&apps_date_input, |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    if let Some(date) = CivilDate::parse(&input.read(cx).value()) {
                        this.date_field_date = date;
                        this.date_popup_cal.select(date);
                        cx.notify();
                    }
                }
            });
        let terminal_input = cx.new(|cx| InputState::new(window, cx).placeholder("Command"));
        let terminal_sub = cx.subscribe(&terminal_input, |this, _input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.run_terminal_command(cx);
            }
        });
        let screens = hsk_win::list_screens();
        let screen_labels: Vec<SharedString> = if screens.is_empty() {
            vec!["0: (no screen)".into()]
        } else {
            screens
                .iter()
                .map(|screen| format!("{}: {}", screen.index, screen.name).into())
                .collect()
        };
        let system_screen = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(screen_labels),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
        });
        let system_blur = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(40.)
                .step(1.)
                .default_value(12.)
        });
        let system_blur_sub = cx.subscribe(&system_blur, |this, _, event: &SliderEvent, cx| {
            if matches!(event, SliderEvent::Change(_) | SliderEvent::Release(_)) {
                this.rebuild_system_preview(cx);
            }
        });
        let text_tree = cx.new(|cx| TreeState::new(cx).items(gallery_tree_items("")));
        let text_tree_sub = cx.observe(&text_tree, |this, tree, cx| {
            if let Some(item) = tree.read(cx).selected_item().cloned() {
                if !item.is_folder() {
                    this.text_tree_label = item.id.replace('/', " / ").into();
                    this.text_tree_open = false;
                    cx.notify();
                }
            }
        });
        let text_tree_filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter"));
        let text_tree_filter_sub =
            cx.subscribe(&text_tree_filter, |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let filter = input.read(cx).value().to_string();
                    this.text_tree.update(cx, |tree, cx| {
                        tree.set_items(gallery_tree_items(&filter), cx);
                    });
                    cx.notify();
                }
            });
        let transfer_left_filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter"));
        let transfer_right_filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter"));
        let transfer_left_filter_sub = cx.subscribe(
            &transfer_left_filter,
            |_this, _input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        );
        let transfer_right_filter_sub = cx.subscribe(
            &transfer_right_filter,
            |_this, _input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        );
        Self {
            caption_icon,
            dark,
            page: Page::Apps,
            nav_compact: false,
            check: true,
            toggle: false,
            pill: false,
            switch_on: true,
            basic_on: false,
            basic_check: false,
            radio: false,
            rating: 0,
            emoji: "Emoji".into(),
            emoji_open: false,
            slider: cx.new(|_| SliderState::new().default_value(0.)),
            name_input: cx.new(|cx| InputState::new(window, cx).placeholder("Name / amount peer")),
            apps_date_input,
            code_editor: cx.new(|cx| {
                EditorState::new(window, cx)
                    .language("python")
                    .default_value(CODE_SAMPLE)
            }),
            terminal_input: terminal_input.clone(),
            terminal_lines: Vec::new(),
            terminal_running: false,
            terminal_clear: false,
            log_level: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(
                        LOG_LEVELS.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
                    ),
                    Some(IndexPath::new(1)),
                    window,
                    cx,
                )
            }),
            text_line: cx.new(|cx| InputState::new(window, cx).placeholder("Text")),
            text_search: cx.new(|cx| InputState::new(window, cx).placeholder("Search")),
            text_password: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Password")
                    .masked(true)
            }),
            text_suggest: cx.new(|cx| {
                ComboboxState::new(
                    SearchableVec::new(vec!["Apple", "Banana", "Cherry"]),
                    vec![],
                    window,
                    cx,
                )
                .searchable(true)
            }),
            text_auto: cx.new(|cx| {
                ComboboxState::new(
                    SearchableVec::new(vec!["Python", "PySide6", "Qt"]),
                    vec![],
                    window,
                    cx,
                )
                .searchable(true)
            }),
            text_spin: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value("0")
                    .step(1.)
                    .min(0.)
                    .max(99.)
            }),
            text_dspin: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value("0.00")
                    .step(1.)
                    .min(0.)
                    .max(99.99)
            }),
            text_number: 0.,
            text_combo: cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(vec!["One", "Two", "Three"]),
                    Some(IndexPath::new(0)),
                    window,
                    cx,
                )
            }),
            text_edit_combo: cx.new(|cx| {
                ComboboxState::new(
                    SearchableVec::new(vec!["Red", "Green"]),
                    vec![IndexPath::new(0)],
                    window,
                    cx,
                )
                .searchable(true)
            }),
            text_multi: cx.new(|cx| {
                ComboboxState::new(SearchableVec::new(vec!["A", "B", "C"]), vec![], window, cx)
                    .multiple(true)
                    .searchable(true)
            }),
            text_tree: text_tree.clone(),
            text_tree_filter: text_tree_filter.clone(),
            text_tree_open: false,
            text_tree_label: "Select item".into(),
            text_key: "Ctrl+K".into(),
            text_key_recording: false,
            text_key_focus: cx.focus_handle(),
            text_selector: 0,
            text_otp: cx.new(|cx| OtpState::new(6, window, cx)),
            text_plain: cx.new(|cx| TextareaState::new(window, cx).placeholder("Plain text")),
            text_rich: cx.new(|cx| TextareaState::new(window, cx).placeholder("Rich text")),
            transfer_left: vec!["One".into(), "Two".into(), "Three".into()],
            transfer_right: Vec::new(),
            transfer_left_sel: Vec::new(),
            transfer_right_sel: Vec::new(),
            transfer_left_filter: transfer_left_filter.clone(),
            transfer_right_filter: transfer_right_filter.clone(),
            display_tag_closed: false,
            display_tag_checked: false,
            display_step: 0,
            card_theme_on: false,
            card_expander_open: false,
            card_expander_on: false,
            card_expander_content_on: false,
            card_reminder_dismissed: false,
            card_popular_hover: false,
            nav_pivot: 0,
            nav_page: 1,
            nav_item: 0,
            nav_doc_tab: 0,
            nav_ribbon: 0,
            nav_crumb: 3,
            coll_list: 1,
            coll_view: 0,
            coll_carousel: 0,
            dialog_input: cx.new(|cx| InputState::new(window, cx).placeholder("New name")),
            dialog_color: cx.new(|cx| {
                let mut picker = ColorPickerState::new(window, cx);
                picker.set_value(hexa(0x00_5F_B8, 1.), window, cx);
                picker
            }),
            dialog_popconfirm: false,
            dialog_flyout: false,
            dialog_tip: false,
            dialog_message_bar: false,
            dialog_splash: false,
            dialog_spotlight: false,
            dialog_wizard: false,
            dialog_wizard_step: 0,
            dialog_info: [true; 4],
            dialog_note_a: true,
            dialog_note_b: true,
            dialog_tip_bounds: Bounds::default(),
            sidebar_scroll: ScrollHandle::new(),
            page_scroll: ScrollHandle::new(),
            status: "GPUI Fluent gallery".into(),
            date_field_date: today,
            date_popup_open: false,
            date_popup_cal: SoftCalendarModel::from_date(today),
            inline_cal: SoftCalendarModel::today(),
            date_field_bounds: Bounds::default(),
            fluent_cal: SoftCalendarModel::today(),
            fluent_picker_date: today,
            fluent_picker_cal: SoftCalendarModel::from_date(today),
            fluent_picker_open: false,
            fluent_picker_bounds: Bounds::default(),
            roller_day: 0,
            roller_date: today,
            roller_date_open: false,
            roller_date_draft: [0; 3],
            roller_date_bounds: Bounds::default(),
            roller_hour: 9,
            roller_minute: 30,
            roller_time_open: false,
            roller_time_draft: [9, 30],
            roller_time_bounds: Bounds::default(),
            roller_pair: None,
            roller_pair_open: false,
            roller_pair_draft: [0; 2],
            roller_pair_bounds: Bounds::default(),
            system_screen,
            system_blur,
            system_source: None,
            system_preview: None,
            system_preview_message: "Capture a monitor to preview, then blur with the slider."
                .into(),
            system_busy: false,
            system_preview_gen: 0,
            _apps_date_sub: apps_date_sub,
            _text_tree_sub: text_tree_sub,
            _text_tree_filter_sub: text_tree_filter_sub,
            _transfer_left_filter_sub: transfer_left_filter_sub,
            _transfer_right_filter_sub: transfer_right_filter_sub,
            _terminal_sub: terminal_sub,
            _system_blur_sub: system_blur_sub,
        }
    }

    fn palette(&self) -> Palette {
        Palette::from_dark(self.dark)
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        crate::caption_chrome::toggle_cached_theme(&mut self.dark, cx);
        apply_theme(self.dark, cx);
        cx.notify();
    }

    fn toggle_nav(&mut self, cx: &mut Context<Self>) {
        self.nav_compact = !self.nav_compact;
        cx.notify();
    }

    fn launch_classic(&mut self, cx: &mut Context<Self>) {
        self.status = "GPUI gallery is the current Fluent showcase".into();
        cx.notify();
    }

    fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let content_w = (px_f32(window.viewport_size().width)
            - crate::caption_chrome::TITLEBAR_CONTROLS_W)
            .max(200.);
        let dark = self.dark;
        crate::caption_chrome::caption_title_bar()
            .h(px(crate::caption_chrome::CAPTION_ROW_PX))
            .bg(p.titlebar_bg)
            .border_color(gpui_kit::transparent_black())
            .child(
                h_flex()
                    .id("gallery-caption")
                    .h_full()
                    .w(px(content_w))
                    .min_w_0()
                    .pr_1()
                    .gap_2()
                    .items_center()
                    .overflow_hidden()
                    .child(crate::caption_chrome::caption_icon_button(
                        self.caption_icon.clone(),
                        p.text,
                        WINDOW_TITLE,
                        window,
                    ))
                    .child(crate::caption_chrome::caption_title(
                        "Fluent widget gallery",
                        p.text,
                    ))
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex_shrink_0()
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(
                                Button::new("gallery-classic")
                                    .ghost()
                                    .icon(LucideIcon::AppWindow)
                                    .label("Classic…")
                                    .text_color(p.text)
                                    .tooltip("GPUI gallery is the current Fluent showcase")
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.launch_classic(cx)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(crate::caption_chrome::caption_theme_toggle(
                                "gallery-theme",
                                "gallery-theme-btn",
                                dark,
                                p.text,
                                cx.listener(|this, _, _, cx| this.toggle_theme(cx)),
                            )),
                    ),
            )
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let compact = self.nav_compact;
        let sidebar_w = if compact {
            SIDEBAR_COMPACT_W
        } else {
            SIDEBAR_W
        };
        let mut list = v_flex()
            .id("gallery-nav-list")
            .w_full()
            .flex_none()
            .gap_1()
            .px_1()
            .pb_2();
        for page in Page::all() {
            let selected = *page == self.page;
            let page = *page;
            let title = page.title();
            list = list.child(
                h_flex()
                    .id(SharedString::from(title))
                    .relative()
                    .w_full()
                    .h(px(NAV_ITEM_H))
                    .px_2()
                    .gap_2()
                    .items_center()
                    .when(compact, |el| el.justify_center().px_0())
                    .rounded_md()
                    .cursor_pointer()
                    .bg(if selected {
                        p.selection
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .hover(|el| el.bg(p.hover))
                    .when(selected, |el| {
                        el.child(
                            div()
                                .absolute()
                                .left(px(1.))
                                .top(px((NAV_ITEM_H - NAV_INDICATOR_H) / 2.))
                                .w(px(NAV_INDICATOR_W))
                                .h(px(NAV_INDICATOR_H))
                                .rounded_full()
                                .bg(p.accent),
                        )
                    })
                    .child(
                        Icon::new(page.icon())
                            .with_size(px(NAV_ICON))
                            .text_color(p.text)
                            .flex_shrink_0(),
                    )
                    .when(!compact, |el| {
                        el.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .text_sm()
                                .text_color(p.text)
                                .child(title),
                        )
                    })
                    .when(compact, |el| {
                        el.tooltip(move |window, cx| Tooltip::new(title).build(window, cx))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = page;
                        this.close_picker_popups();
                        this.page_scroll.set_offset(point(px(0.), px(0.)));
                        cx.notify();
                    })),
            );
        }
        v_flex()
            .id("gallery-sidebar")
            .w(px(sidebar_w))
            .flex_shrink_0()
            .h_full()
            .overflow_hidden()
            .border_r_1()
            .border_color(p.border)
            .bg(p.sidebar_bg)
            .child(
                div().flex_shrink_0().px_1().pt_1().child(
                    Button::new("gallery-nav-toggle")
                        .ghost()
                        .icon(IconName::Menu)
                        .tooltip("Toggle navigation")
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_nav(cx))),
                ),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(
                        div()
                            .id("gallery-nav-scroll")
                            .size_full()
                            .flex()
                            .flex_col()
                            .overflow_y_scroll()
                            .track_scroll(&self.sidebar_scroll)
                            .child(list),
                    )
                    .child(div().absolute().inset_0().child(crate::scroll_pane::styled(
                        Scrollbar::vertical(&self.sidebar_scroll),
                    ))),
            )
    }

    fn section_title(title: &'static str, p: &Palette) -> impl IntoElement {
        div()
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.text)
            .child(title)
    }

    fn card(p: &Palette, child: impl IntoElement) -> impl IntoElement {
        div()
            .w_full()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(child)
    }

    fn basic_copy_paste_menu(
        menu: PopupMenu,
        _: &mut Window,
        cx: &mut Context<PopupMenu>,
    ) -> PopupMenu {
        crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
        menu.item(PopupMenuItem::new("Copy").icon(crate::app_menu::menu_icon(LucideIcon::Copy)))
            .item(
                PopupMenuItem::new("Paste")
                    .icon(crate::app_menu::menu_icon(LucideIcon::ClipboardPaste)),
            )
    }

    fn render_basic_emoji_grid(view: Entity<Self>, hover: Hsla) -> AnyElement {
        let mut cells = Vec::with_capacity(GALLERY_EMOJIS.len());
        for (index, glyph) in GALLERY_EMOJIS.iter().enumerate() {
            let view = view.clone();
            let glyph = *glyph;
            cells.push(
                div()
                    .id(("b-emoji-cell", index))
                    .w(px(36.))
                    .h(px(36.))
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|el| el.bg(hover))
                    .on_click(move |_, _, cx| {
                        view.update(cx, |this, cx| {
                            this.emoji = glyph.into();
                            this.emoji_open = false;
                            cx.notify();
                        });
                    })
                    .child(glyph)
                    .into_any_element(),
            );
        }
        h_flex()
            .w(px(288.))
            .flex_wrap()
            .gap_1()
            .children(cells)
            .into_any_element()
    }

    fn render_basic_buttons(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let hover = p.hover;
        let buttons = [
            Button::new("b-std").label("Standard").into_any_element(),
            Button::new("b-acc")
                .primary()
                .label("Accent")
                .icon(IconName::Check)
                .into_any_element(),
            Button::new("b-ghost")
                .ghost()
                .label("Subtle")
                .into_any_element(),
            Button::new("b-pill")
                .label("Pill")
                .rounded(px(16.))
                .when(self.pill, |button| button.primary())
                .selected(self.pill)
                .toggled(self.pill)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.pill = !this.pill;
                    cx.notify();
                }))
                .into_any_element(),
            Button::new("b-toggle")
                .label("Toggle")
                .when(self.toggle, |button| button.primary())
                .selected(self.toggle)
                .toggled(self.toggle)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle = !this.toggle;
                    cx.notify();
                }))
                .into_any_element(),
            Button::new("b-link")
                .link()
                .label("Hyperlink")
                .on_click(|_, _, cx| cx.open_url("https://github.com"))
                .into_any_element(),
            Button::new("b-dd")
                .label("Drop-down")
                .dropdown_caret(true)
                .dropdown_menu(Self::basic_copy_paste_menu)
                .into_any_element(),
            DropdownButton::new("b-split")
                .button(
                    Button::new("b-split-main")
                        .label("Split")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.status = "Split action".into();
                            cx.notify();
                        })),
                )
                .dropdown_menu(Self::basic_copy_paste_menu)
                .into_any_element(),
            Button::new("b-icon")
                .ghost()
                .icon(LucideIcon::Settings)
                .tooltip("Settings")
                .into_any_element(),
            Button::new("b-tool")
                .ghost()
                .label("Tool")
                .icon(LucideIcon::Wrench)
                .into_any_element(),
            Clipboard::new("b-copy")
                .label("Copy")
                .value("copied text")
                .with_size(gpui_kit::component::Size::Medium)
                .into_any_element(),
            Popover::new("b-emoji")
                .open(self.emoji_open)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.emoji_open = *open;
                    cx.notify();
                }))
                .trigger(Button::new("b-emoji-btn").label(self.emoji.clone()))
                .content(move |_, _, _| Self::render_basic_emoji_grid(view.clone(), hover))
                .into_any_element(),
        ];
        h_flex()
            .gap_3()
            .flex_wrap()
            .children(buttons)
            .into_any_element()
    }

    fn render_basic_toggles(&self, cx: &mut Context<Self>) -> AnyElement {
        h_flex()
            .gap_3()
            .items_center()
            .children([
                Switch::new("b-sw")
                    .checked(self.basic_on)
                    .label(if self.basic_on { "On" } else { "Off" })
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.basic_on = *checked;
                        cx.notify();
                    }))
                    .into_any_element(),
                Checkbox::new("b-cb")
                    .label("Check box")
                    .checked(self.basic_check)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.basic_check = *checked;
                        cx.notify();
                    }))
                    .into_any_element(),
                Radio::new("b-radio")
                    .label("Radio")
                    .checked(self.radio)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.radio = true;
                        cx.notify();
                    }))
                    .into_any_element(),
            ])
            .into_any_element()
    }

    fn render_basic_rating_slider(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        h_flex()
            .gap_4()
            .items_center()
            .children([
                Rating::new("b-rating")
                    .value(self.rating)
                    .color(p.accent)
                    .on_click(cx.listener(|this, value: &usize, _, cx| {
                        // gpui-kit decrements when a filled star is clicked; Python
                        // `FluentRatingControl` clears when the current star is clicked.
                        this.rating = if *value < this.rating {
                            let star = *value + 1;
                            if star == this.rating {
                                0
                            } else {
                                star
                            }
                        } else {
                            *value
                        };
                        cx.notify();
                    }))
                    .into_any_element(),
                div()
                    .w(px(160.))
                    .child(Slider::new(&self.slider))
                    .into_any_element(),
            ])
            .into_any_element()
    }

    fn render_basic_page(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .w_full()
            .gap_4()
            .children([
                Self::section_title("Buttons", p).into_any_element(),
                self.render_basic_buttons(p, cx),
                Self::section_title("Toggles", p).into_any_element(),
                self.render_basic_toggles(cx),
                Self::section_title("Rating and slider", p).into_any_element(),
                self.render_basic_rating_slider(p, cx),
            ])
            .into_any_element()
    }

    fn text_flow(children: impl IntoIterator<Item = AnyElement>) -> AnyElement {
        h_flex()
            .gap_3()
            .flex_wrap()
            .items_center()
            .children(children)
            .into_any_element()
    }

    fn sized_control(width: f32, child: impl IntoElement) -> AnyElement {
        div()
            .w(px(width))
            .h(px(32.))
            .flex_none()
            .child(child)
            .into_any_element()
    }

    fn render_text_page(&self, window: &Window, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .w_full()
            .gap_4()
            .children([
                Self::section_title("Text boxes", p).into_any_element(),
                self.render_text_boxes(window, cx),
                Self::section_title("Numbers", p).into_any_element(),
                self.render_text_numbers(p, cx),
                Self::section_title("Choices", p).into_any_element(),
                self.render_text_choices(cx),
                Self::section_title("Code input", p).into_any_element(),
                h_flex()
                    .child(OtpInput::new(&self.text_otp).groups(1))
                    .into_any_element(),
                Self::section_title("Multi-line", p).into_any_element(),
                self.render_text_multiline(cx),
                Self::section_title("Transfer", p).into_any_element(),
                self.render_text_transfer(window, p, cx),
            ])
            .into_any_element()
    }

    fn render_text_boxes(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        Self::text_flow([
            crate::field_chrome::wrap(
                &self.text_line,
                window,
                cx,
                Input::new(&self.text_line).w(px(TEXT_FIELD_W)),
            )
            .into_any_element(),
            crate::field_chrome::wrap(
                &self.text_search,
                window,
                cx,
                Input::new(&self.text_search)
                    .w(px(TEXT_FIELD_W))
                    .prefix(crate::field_chrome::search_prefix(cx)),
            )
            .into_any_element(),
            crate::field_chrome::wrap_plain(
                &self.text_password,
                window,
                cx,
                Input::new(&self.text_password)
                    .w(px(TEXT_FIELD_W))
                    .content_type(InputContentType::Password)
                    .mask_toggle(),
            )
            .into_any_element(),
            Self::sized_control(
                TEXT_FIELD_W,
                Combobox::new(&self.text_suggest)
                    .bg(crate::field_chrome::field_fill(cx))
                    .placeholder("Search"),
            ),
            Self::sized_control(
                TEXT_FIELD_W,
                Combobox::new(&self.text_auto)
                    .bg(crate::field_chrome::field_fill(cx))
                    .placeholder(""),
            ),
        ])
    }

    fn render_text_numbers(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let minus_enabled = self.text_number > 0.;
        let plus_enabled = self.text_number < 100.;
        Self::text_flow([
            Self::sized_control(
                160.,
                NumberInput::new(&self.text_spin).bg(crate::field_chrome::field_fill(cx)),
            ),
            Self::sized_control(
                160.,
                NumberInput::new(&self.text_dspin).bg(crate::field_chrome::field_fill(cx)),
            ),
            h_flex()
                .gap_1()
                .items_center()
                .child(
                    Button::new("t-num-minus")
                        .ghost()
                        .icon(LucideIcon::Minus)
                        .tooltip("Decrease")
                        .disabled(!minus_enabled)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.text_number = (this.text_number - 1.).clamp(0., 100.);
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .w(px(72.))
                        .h(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_md()
                        .border_1()
                        .border_color(p.border)
                        .child(format!("{:.0}", self.text_number)),
                )
                .child(
                    Button::new("t-num-plus")
                        .ghost()
                        .icon(LucideIcon::Plus)
                        .tooltip("Increase")
                        .disabled(!plus_enabled)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.text_number = (this.text_number + 1.).clamp(0., 100.);
                            cx.notify();
                        })),
                )
                .into_any_element(),
        ])
    }

    fn render_text_choices(&self, cx: &mut Context<Self>) -> AnyElement {
        let tree_state = self.text_tree.clone();
        let filter = self.text_tree_filter.clone();
        let key_label = if self.text_key_recording {
            "Press a key…".to_string()
        } else if self.text_key.is_empty() {
            "Click to bind".to_string()
        } else {
            self.text_key.to_string()
        };
        Self::text_flow([
            Self::sized_control(
                TEXT_FIELD_W,
                Select::new(&self.text_combo).bg(crate::field_chrome::field_fill(cx)),
            ),
            Self::sized_control(
                TEXT_FIELD_W,
                Combobox::new(&self.text_edit_combo).bg(crate::field_chrome::field_fill(cx)),
            ),
            Self::sized_control(
                TEXT_FIELD_W,
                Combobox::new(&self.text_multi)
                    .bg(crate::field_chrome::field_fill(cx))
                    .placeholder("Select"),
            ),
            Popover::new("t-tree")
                .open(self.text_tree_open)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.text_tree_open = *open;
                    cx.notify();
                }))
                .trigger(
                    Button::new("t-tree-btn")
                        .label(self.text_tree_label.clone())
                        .icon(LucideIcon::ListTree),
                )
                .content(move |_, _, cx| {
                    v_flex()
                        .w(px(240.))
                        .gap_2()
                        .child(crate::field_chrome::with_clear(
                            &filter,
                            cx,
                            Input::new(&filter)
                                .bg(crate::field_chrome::field_fill(cx))
                                .prefix(crate::field_chrome::search_prefix(cx)),
                        ))
                        .child(div().h(px(220.)).child(tree_view(
                            &tree_state,
                            |ix, entry, selected, _, _| {
                                ListItem::new(("t-tree-row", ix))
                                    .selected(selected)
                                    .pl(px(entry.depth() as f32 * 12. + 4.))
                                    .child(entry.item().label.clone())
                            },
                        )))
                        .into_any_element()
                })
                .into_any_element(),
            div()
                .id("t-key")
                .track_focus(&self.text_key_focus)
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                    if !this.text_key_recording {
                        return;
                    }
                    let key = event.keystroke.key.as_str();
                    if matches!(key, "control" | "shift" | "alt" | "platform" | "function") {
                        return;
                    }
                    this.text_key_recording = false;
                    if key == "escape" {
                        cx.notify();
                        return;
                    }
                    if key == "backspace" {
                        this.text_key = SharedString::default();
                        cx.notify();
                        return;
                    }
                    this.text_key = format_key_binding(&event.keystroke).into();
                    cx.notify();
                }))
                .child(
                    Button::new("t-key-btn")
                        .label(key_label)
                        .icon(LucideIcon::Keyboard)
                        .when(self.text_key_recording, |button| button.primary())
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.text_key_recording = true;
                            window.focus(&this.text_key_focus, cx);
                            cx.notify();
                        })),
                )
                .into_any_element(),
            div()
                .w(px(220.))
                .flex_none()
                .child(
                    TabBar::new("t-selector")
                        .underline()
                        .selected_index(self.text_selector)
                        .children([
                            Tab::new().label("Day"),
                            Tab::new().label("Week"),
                            Tab::new().label("Month"),
                        ])
                        .on_click(cx.listener(|this, index: &usize, _, cx| {
                            this.text_selector = *index;
                            cx.notify();
                        })),
                )
                .into_any_element(),
        ])
    }

    fn render_text_multiline(&self, cx: &App) -> AnyElement {
        h_flex()
            .w_full()
            .gap_3()
            .flex_wrap()
            .children([
                Textarea::new(&self.text_plain)
                    .bg(crate::field_chrome::field_fill(cx))
                    .w(px(360.))
                    .h(px(88.))
                    .into_any_element(),
                Textarea::new(&self.text_rich)
                    .bg(crate::field_chrome::field_fill(cx))
                    .w(px(360.))
                    .h(px(88.))
                    .into_any_element(),
            ])
            .into_any_element()
    }

    fn render_text_transfer(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        h_flex()
            .w_full()
            .gap_3()
            .items_center()
            .child(self.render_transfer_column(true, window, p, cx))
            .child(
                v_flex()
                    .gap_2()
                    .child(
                        Button::new("t-move-right")
                            .ghost()
                            .icon(LucideIcon::ChevronRight)
                            .tooltip("Move to selected")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.move_transfer(true);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("t-move-left")
                            .ghost()
                            .icon(LucideIcon::ChevronLeft)
                            .tooltip("Move to available")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.move_transfer(false);
                                cx.notify();
                            })),
                    ),
            )
            .child(self.render_transfer_column(false, window, p, cx))
            .into_any_element()
    }

    fn render_transfer_column(
        &self,
        left: bool,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (title, items, selected, filter) = if left {
            (
                "Available",
                &self.transfer_left,
                &self.transfer_left_sel,
                &self.transfer_left_filter,
            )
        } else {
            (
                "Selected",
                &self.transfer_right,
                &self.transfer_right_sel,
                &self.transfer_right_filter,
            )
        };
        let needle = filter.read(cx).value().to_lowercase();
        let mut rows = Vec::new();
        for (index, item) in items.iter().enumerate() {
            if !needle.is_empty() && !item.to_lowercase().contains(&needle) {
                continue;
            }
            let is_selected = selected.contains(&index);
            rows.push(
                div()
                    .id(("t-xfer", left as usize * 100 + index))
                    .w_full()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(if is_selected { p.selection } else { p.tile_bg })
                    .hover(|el| el.bg(p.hover))
                    .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                        if event.click_count() >= 2 {
                            this.toggle_transfer_sel(left, index, false);
                            this.move_transfer(left);
                        } else {
                            let additive = event.modifiers().control || event.modifiers().shift;
                            this.toggle_transfer_sel(left, index, additive);
                        }
                        cx.notify();
                    }))
                    .child(item.clone())
                    .into_any_element(),
            );
        }
        v_flex()
            .flex_1()
            .min_w(px(180.))
            .gap_1()
            .child(div().text_sm().child(title))
            .child(crate::field_chrome::wrap(
                filter,
                window,
                cx,
                Input::new(filter).prefix(crate::field_chrome::search_prefix(cx)),
            ))
            .child(
                div()
                    .w_full()
                    .h(px(140.))
                    .p_1()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .overflow_hidden()
                    .child(v_flex().gap_1().children(rows)),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(format!("{} items", items.len())),
            )
            .into_any_element()
    }

    fn toggle_transfer_sel(&mut self, left: bool, index: usize, additive: bool) {
        let selected = if left {
            &mut self.transfer_left_sel
        } else {
            &mut self.transfer_right_sel
        };
        if additive {
            if let Some(pos) = selected.iter().position(|ix| *ix == index) {
                selected.remove(pos);
            } else {
                selected.push(index);
            }
        } else {
            selected.clear();
            selected.push(index);
        }
    }

    fn move_transfer(&mut self, to_right: bool) {
        let (from, to, selected) = if to_right {
            (
                &mut self.transfer_left,
                &mut self.transfer_right,
                &mut self.transfer_left_sel,
            )
        } else {
            (
                &mut self.transfer_right,
                &mut self.transfer_left,
                &mut self.transfer_right_sel,
            )
        };
        selected.sort_unstable();
        selected.dedup();
        let mut moved = Vec::new();
        for ix in selected.iter().rev() {
            if *ix < from.len() {
                moved.push(from.remove(*ix));
            }
        }
        moved.reverse();
        to.extend(moved);
        selected.clear();
        if to_right {
            self.transfer_right_sel.clear();
        } else {
            self.transfer_left_sel.clear();
        }
    }

    fn info_badge_count(value: &'static str) -> AnyElement {
        div()
            .h(px(16.))
            .min_w(px(16.))
            .px_1()
            .rounded_full()
            .bg(hexa(STATUS_CRITICAL, 1.0))
            .text_color(gpui_kit::white())
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .flex()
            .items_center()
            .justify_center()
            .child(value)
            .into_any_element()
    }

    fn info_badge_dot() -> AnyElement {
        div()
            .size(px(6.))
            .rounded_full()
            .bg(hexa(STATUS_CRITICAL, 1.0))
            .into_any_element()
    }

    fn info_badge_check() -> AnyElement {
        div()
            .size(px(16.))
            .rounded_full()
            .bg(hexa(STATUS_SUCCESS, 1.0))
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::new(LucideIcon::Check)
                    .with_size(px(10.))
                    .text_color(gpui_kit::white()),
            )
            .into_any_element()
    }

    fn countdown_tile(value: &'static str, caption: &'static str, p: &Palette) -> AnyElement {
        v_flex()
            .w(px(72.))
            .px_3()
            .py_2()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .items_center()
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(value),
            )
            .child(div().text_xs().text_color(p.text_secondary).child(caption))
            .into_any_element()
    }

    fn stat_card(
        title: &'static str,
        value: &'static str,
        trend: &'static str,
        trend_up: bool,
        description: &'static str,
        icon: Option<LucideIcon>,
        p: &Palette,
    ) -> AnyElement {
        let mut header = h_flex()
            .w_full()
            .items_center()
            .child(div().text_xs().text_color(p.text_secondary).child(title))
            .child(div().flex_1());
        if let Some(icon) = icon {
            header = header.child(
                Icon::new(icon)
                    .with_size(px(18.))
                    .text_color(p.text_secondary),
            );
        }
        let mut body = v_flex()
            .w(px(180.))
            .p_3()
            .gap_1()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(header)
            .child(
                h_flex()
                    .gap_2()
                    .items_end()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(value),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(hexa(
                                if trend_up {
                                    STATUS_SUCCESS
                                } else {
                                    STATUS_CRITICAL
                                },
                                1.0,
                            ))
                            .child(trend),
                    ),
            );
        if !description.is_empty() {
            body = body.child(
                div()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(description),
            );
        }
        body.into_any_element()
    }

    fn timeline_entry(
        time: &'static str,
        title: &'static str,
        content: &'static str,
        success: bool,
        p: &Palette,
    ) -> AnyElement {
        h_flex()
            .gap_3()
            .items_start()
            .child(
                div()
                    .mt_1()
                    .size(px(10.))
                    .rounded_full()
                    .border_2()
                    .border_color(p.tile_bg)
                    .bg(if success {
                        hexa(STATUS_SUCCESS, 1.0)
                    } else {
                        p.accent
                    }),
            )
            .child(
                v_flex()
                    .gap_0p5()
                    .child(div().text_xs().text_color(p.text_secondary).child(time))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .when(!content.is_empty(), |el| {
                        el.child(div().text_sm().text_color(p.text_secondary).child(content))
                    }),
            )
            .into_any_element()
    }

    fn render_qr_code(p: &Palette) -> AnyElement {
        const CELL: f32 = 5.;
        const QUIET: usize = 4;
        let n = QR_HARRIX.len();
        let mut rows = Vec::new();
        for y in 0..(n + QUIET * 2) {
            let mut cols = Vec::new();
            for x in 0..(n + QUIET * 2) {
                let dark = y >= QUIET
                    && y < QUIET + n
                    && x >= QUIET
                    && x < QUIET + n
                    && QR_HARRIX[y - QUIET][x - QUIET];
                cols.push(
                    div()
                        .w(px(CELL))
                        .h(px(CELL))
                        .bg(if dark {
                            gpui_kit::black()
                        } else {
                            gpui_kit::white()
                        })
                        .into_any_element(),
                );
            }
            rows.push(h_flex().children(cols).into_any_element());
        }
        v_flex()
            .p_1()
            .rounded_md()
            .border_1()
            .border_color(p.border)
            .bg(gpui_kit::white())
            .children(rows)
            .into_any_element()
    }

    fn render_display_page(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let mut badges = vec![
            Self::info_badge_count("5"),
            Self::info_badge_dot(),
            Self::info_badge_check(),
            Tag::new().child("Neutral").into_any_element(),
        ];
        if !self.display_tag_closed {
            badges.push(
                h_flex()
                    .id("d-tag-close")
                    .gap_1()
                    .items_center()
                    .px_2()
                    .h(px(24.))
                    .rounded_full()
                    .bg(p.selection)
                    .text_sm()
                    .text_color(p.accent)
                    .cursor_pointer()
                    .child("Closable")
                    .child(
                        Icon::new(LucideIcon::X)
                            .with_size(px(12.))
                            .text_color(p.accent),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.display_tag_closed = true;
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        badges.push(
            div()
                .id("d-tag-check")
                .px_2()
                .h(px(24.))
                .rounded_full()
                .border_1()
                .border_color(p.border)
                .bg(if self.display_tag_checked {
                    p.accent
                } else {
                    p.tile_bg
                })
                .text_sm()
                .text_color(if self.display_tag_checked {
                    gpui_kit::white()
                } else {
                    p.text
                })
                .flex()
                .items_center()
                .cursor_pointer()
                .child("Checkable")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.display_tag_checked = !this.display_tag_checked;
                    cx.notify();
                }))
                .into_any_element(),
        );
        badges.push(Avatar::new().name("Anton Sergienko").into_any_element());
        badges.push(Avatar::new().into_any_element());

        v_flex()
            .w_full()
            .gap_4()
            .child(Self::section_title("Badges and tags", p))
            .child(Self::text_flow(badges))
            .child(Self::section_title("Progress", p))
            .child(Self::text_flow([
                div()
                    .w(px(240.))
                    .child(Progress::new("d-bar").value(40.).color(p.accent))
                    .into_any_element(),
                ProgressCircle::new("d-ring")
                    .value(64.)
                    .color(p.accent)
                    .size(px(48.))
                    .child(div().text_xs().child("64%"))
                    .into_any_element(),
                ProgressCircle::new("d-busy")
                    .loading(true)
                    .color(p.accent)
                    .size(px(40.))
                    .into_any_element(),
                Skeleton::new()
                    .size(px(40.))
                    .rounded_full()
                    .into_any_element(),
            ]))
            .child(Self::section_title("Stats", p))
            .child(Self::text_flow([
                Self::stat_card(
                    "Visitors",
                    "12 480",
                    "▲ 12%",
                    true,
                    "",
                    Some(LucideIcon::Users),
                    p,
                ),
                Self::stat_card("Errors", "3", "▼ 2", false, "Last 24 hours", None, p),
                v_flex()
                    .items_center()
                    .gap_1()
                    .child(
                        ProgressCircle::new("d-gauge")
                            .value(0.)
                            .color(p.accent)
                            .size(px(120.))
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("0%"),
                            ),
                    )
                    .child(div().text_xs().text_color(p.text_secondary).child("CPU"))
                    .into_any_element(),
            ]))
            .child(Self::section_title("Steps", p))
            .child(
                div().w_full().child(
                    Stepper::new("d-steps")
                        .selected_index(self.display_step)
                        .item(StepperItem::new().child("Account"))
                        .item(StepperItem::new().child("Profile"))
                        .item(StepperItem::new().child("Done"))
                        .on_click(cx.listener(|this, index: &usize, _, cx| {
                            this.display_step = *index;
                            cx.notify();
                        })),
                ),
            )
            .child(Self::section_title("Timeline", p))
            .child(
                v_flex()
                    .gap_4()
                    .pl_1()
                    .border_l_2()
                    .border_color(p.border)
                    .ml_1()
                    .child(Self::timeline_entry(
                        "09:00",
                        "Started",
                        "Project created",
                        false,
                        p,
                    ))
                    .child(Self::timeline_entry("12:30", "Reviewed", "", true, p)),
            )
            .child(Self::section_title("Numbers and codes", p))
            .child(Self::text_flow([
                div()
                    .h(px(48.))
                    .min_w(px(120.))
                    .px_3()
                    .rounded_md()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.accent)
                    .child("2026")
                    .into_any_element(),
                h_flex()
                    .gap_2()
                    .child(Self::countdown_tile("00", "Days", p))
                    .child(Self::countdown_tile("03", "Hours", p))
                    .child(Self::countdown_tile("02", "Minutes", p))
                    .child(Self::countdown_tile("05", "Seconds", p))
                    .into_any_element(),
                Self::render_qr_code(p),
            ]))
            .child(Self::section_title("Dividers", p))
            .child(
                v_flex()
                    .w_full()
                    .gap_3()
                    .child(Separator::horizontal())
                    .child(Separator::horizontal().label("Section")),
            )
            .child(Self::section_title("Hyperlink label", p))
            .child(
                Link::new("d-github")
                    .href("https://github.com/Harrix")
                    .child("Open GitHub"),
            )
            .child(Self::section_title("Watermark sample", p))
            .child(
                div()
                    .relative()
                    .w_full()
                    .min_h(px(100.))
                    .child(div().child("Content under a watermark"))
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text.opacity(0.12))
                            .child("CONFIDENTIAL"),
                    ),
            )
            .into_any_element()
    }

    fn command_card(index: usize, p: &Palette) -> AnyElement {
        h_flex()
            .id(("c-cmd", index))
            .w(px(320.))
            .h(px(88.))
            .px_4()
            .gap_3()
            .items_center()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .hover(|el| el.bg(p.hover))
            .cursor_pointer()
            .child(
                Icon::new(LucideIcon::Terminal)
                    .with_size(px(20.))
                    .text_color(p.text),
            )
            .child(
                v_flex()
                    .gap_0p5()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("Command {index}")),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child("Short description of what it does"),
                    ),
            )
            .into_any_element()
    }

    fn setting_nav_card(
        id: &'static str,
        icon: LucideIcon,
        title: &'static str,
        content: &'static str,
        trailing: LucideIcon,
        p: &Palette,
    ) -> AnyElement {
        h_flex()
            .id(id)
            .w_full()
            .h(px(64.))
            .px_4()
            .gap_3()
            .items_center()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .hover(|el| el.bg(p.hover))
            .cursor_pointer()
            .child(Icon::new(icon).with_size(px(20.)).text_color(p.text))
            .child(
                v_flex()
                    .flex_1()
                    .gap_0p5()
                    .child(div().text_sm().child(title))
                    .child(div().text_xs().text_color(p.text_secondary).child(content)),
            )
            .child(
                Icon::new(trailing)
                    .with_size(px(16.))
                    .text_color(p.text_secondary),
            )
            .into_any_element()
    }

    fn render_cards_page(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let mut commands = Vec::with_capacity(6);
        for index in 1..=6 {
            commands.push(Self::command_card(index, p));
        }

        let setting_group = v_flex()
            .w_full()
            .gap_1()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("System"),
            )
            .child(Self::setting_nav_card(
                "c-display",
                LucideIcon::Monitor,
                "Display",
                "Monitors, brightness, night light, display profile",
                LucideIcon::ChevronRight,
                p,
            ))
            .child(Self::setting_nav_card(
                "c-sound",
                LucideIcon::Volume2,
                "Sound",
                "Volume levels, output, input, sound devices",
                LucideIcon::ChevronRight,
                p,
            ))
            .child(Self::setting_nav_card(
                "c-notify",
                LucideIcon::Bell,
                "Notifications",
                "Alerts from apps and system",
                LucideIcon::ChevronRight,
                p,
            ))
            .child(
                div()
                    .id("c-docs")
                    .w_full()
                    .cursor_pointer()
                    .on_click(|_, _, cx| {
                        cx.open_url("https://github.com/Harrix/harrix-swiss-knife");
                    })
                    .child(Self::setting_nav_card(
                        "c-docs-row",
                        LucideIcon::BookOpen,
                        "Documentation",
                        "Open project docs on GitHub",
                        LucideIcon::ExternalLink,
                        p,
                    )),
            )
            .child(
                h_flex()
                    .w_full()
                    .h(px(64.))
                    .px_4()
                    .gap_3()
                    .items_center()
                    .rounded_lg()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .child(
                        Icon::new(LucideIcon::Palette)
                            .with_size(px(20.))
                            .text_color(p.text),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .gap_0p5()
                            .child(div().text_sm().child("Theme"))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child("Choose light or dark"),
                            ),
                    )
                    .child(Switch::new("c-theme").checked(self.card_theme_on).on_click(
                        cx.listener(|this, checked: &bool, _, cx| {
                            this.card_theme_on = *checked;
                            cx.notify();
                        }),
                    )),
            );

        let popular = {
            let hovered = self.card_popular_hover;
            div()
                .id("c-popular")
                .w(px(200.))
                .h(px(160.))
                .p_4()
                .rounded_lg()
                .border_1()
                .border_color(p.border)
                .bg(p.tile_bg)
                .hover(|el| el.bg(p.hover))
                .cursor_pointer()
                .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                    this.card_popular_hover = *hovered;
                    cx.notify();
                }))
                .child(if hovered {
                    div()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child("Details shown on hover")
                        .into_any_element()
                } else {
                    v_flex()
                        .gap_2()
                        .child(
                            Icon::new(LucideIcon::Star)
                                .with_size(px(20.))
                                .text_color(p.text),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Popular"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(p.text_secondary)
                                .child("Hover for details"),
                        )
                        .into_any_element()
                })
                .into_any_element()
        };

        let image_card = v_flex()
            .w(px(240.))
            .h(px(200.))
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .overflow_hidden()
            .child(
                div()
                    .w_full()
                    .h(px(120.))
                    .bg(p.hover)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(LucideIcon::Image)
                            .with_size(px(28.))
                            .text_color(p.text_secondary),
                    ),
            )
            .child(
                v_flex()
                    .px_3()
                    .py_2()
                    .gap_0p5()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Image card"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child("Caption"),
                    ),
            )
            .into_any_element();

        let url_card = v_flex()
            .id("c-url")
            .w(px(198.))
            .h(px(220.))
            .p_4()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.accent.opacity(0.10))
            .cursor_pointer()
            .on_click(|_, _, cx| cx.open_url("https://github.com/Harrix"))
            .child(
                Icon::new(LucideIcon::Globe)
                    .with_size(px(40.))
                    .text_color(p.accent),
            )
            .child(
                div()
                    .mt_3()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Harrix"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child("https://github.com/Harrix"),
            )
            .child(div().flex_1())
            .child(
                h_flex().w_full().justify_end().child(
                    Icon::new(LucideIcon::ExternalLink)
                        .with_size(px(16.))
                        .text_color(p.text_secondary),
                ),
            )
            .into_any_element();

        let promotion = v_flex()
            .w_full()
            .min_h(px(180.))
            .p_5()
            .gap_2()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.accent.opacity(0.12))
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Harrix Swiss Knife"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child("Fluent widgets"),
            )
            .child(div().flex_1())
            .child(h_flex().child(Button::new("c-promo").primary().label("Open")))
            .into_any_element();

        let reminder = if self.card_reminder_dismissed {
            div().into_any_element()
        } else {
            h_flex()
                .w_full()
                .px_4()
                .py_3()
                .gap_3()
                .items_start()
                .rounded_lg()
                .border_1()
                .border_color(p.border)
                .bg(p.tile_bg)
                .child(
                    Icon::new(LucideIcon::Bell)
                        .with_size(px(18.))
                        .text_color(p.text),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .gap_0p5()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Standup"),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(p.text_secondary)
                                .child("Daily sync"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(p.text_secondary)
                                .child("Today 10:00"),
                        ),
                )
                .child(
                    Button::new("c-remind-x")
                        .ghost()
                        .icon(LucideIcon::X)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.card_reminder_dismissed = true;
                            cx.notify();
                        })),
                )
                .into_any_element()
        };

        let expander = v_flex()
            .w_full()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(
                h_flex()
                    .w_full()
                    .px_4()
                    .py_3()
                    .gap_3()
                    .items_center()
                    .child(
                        h_flex()
                            .id("c-exp-head")
                            .flex_1()
                            .gap_3()
                            .items_center()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.card_expander_open = !this.card_expander_open;
                                cx.notify();
                            }))
                            .child(
                                Icon::new(LucideIcon::SlidersHorizontal)
                                    .with_size(px(18.))
                                    .text_color(p.text),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("Advanced"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(p.text_secondary)
                                            .child("More options"),
                                    ),
                            )
                            .child(
                                Icon::new(if self.card_expander_open {
                                    LucideIcon::ChevronDown
                                } else {
                                    LucideIcon::ChevronRight
                                })
                                .with_size(px(16.))
                                .text_color(p.text_secondary),
                            ),
                    )
                    .child(
                        Switch::new("c-exp-trail")
                            .checked(self.card_expander_on)
                            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                this.card_expander_on = *checked;
                                cx.notify();
                            })),
                    ),
            )
            .when(self.card_expander_open, |el| {
                el.child(
                    div()
                        .w_full()
                        .px_4()
                        .py_3()
                        .border_t_1()
                        .border_color(p.border)
                        .child(
                            Switch::new("c-exp-body")
                                .checked(self.card_expander_content_on)
                                .label(if self.card_expander_content_on {
                                    "On"
                                } else {
                                    "Off"
                                })
                                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                    this.card_expander_content_on = *checked;
                                    cx.notify();
                                })),
                        ),
                )
            })
            .into_any_element();

        v_flex()
            .w_full()
            .gap_4()
            .child(Self::section_title("Command cards", p))
            .child(Self::text_flow(commands))
            .child(Self::section_title("Setting cards", p))
            .child(setting_group)
            .child(Self::section_title("Other cards", p))
            .child(
                h_flex()
                    .gap_3()
                    .flex_wrap()
                    .items_start()
                    .children([popular, image_card, url_card]),
            )
            .child(Self::section_title("Promotion", p))
            .child(promotion)
            .child(Self::section_title("Reminder", p))
            .child(reminder)
            .child(Self::section_title("Expander", p))
            .child(expander)
            .into_any_element()
    }

    fn nav_side_item(
        id: &'static str,
        icon: LucideIcon,
        label: &'static str,
        selected: bool,
        p: &Palette,
    ) -> AnyElement {
        h_flex()
            .id(id)
            .w_full()
            .h(px(36.))
            .px_2()
            .gap_2()
            .items_center()
            .rounded_md()
            .cursor_pointer()
            .bg(if selected { p.selection } else { p.tile_bg })
            .when(!selected, |el| el.hover(|el| el.bg(p.hover)))
            .child(Icon::new(icon).with_size(px(16.)).text_color(p.text))
            .child(div().text_sm().child(label))
            .into_any_element()
    }

    fn ribbon_button(icon: LucideIcon, label: &'static str, p: &Palette) -> AnyElement {
        v_flex()
            .w(px(56.))
            .h(px(64.))
            .items_center()
            .justify_center()
            .gap_1()
            .rounded_md()
            .hover(|el| el.bg(p.hover))
            .child(Icon::new(icon).with_size(px(20.)).text_color(p.text))
            .child(div().text_xs().child(label))
            .into_any_element()
    }

    fn render_navigation_page(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let crumbs = ["Home", "Documents", "Notes"];
        let crumb_count = self.nav_crumb.clamp(1, crumbs.len());
        let mut breadcrumb = Breadcrumb::new().id("n-crumb");
        for (index, label) in crumbs.iter().take(crumb_count).enumerate() {
            let last = index + 1 == crumb_count;
            breadcrumb = breadcrumb.child(if last {
                BreadcrumbItem::new(*label)
            } else {
                BreadcrumbItem::new(*label).on_click(cx.listener(move |this, _, _, cx| {
                    this.nav_crumb = index + 1;
                    cx.notify();
                }))
            });
        }

        let nav_bar = v_flex()
            .w(px(240.))
            .h(px(140.))
            .p_1()
            .gap_1()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(
                div()
                    .px_2()
                    .pt_1()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child("Section"),
            )
            .child(
                div()
                    .id("n-home")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.nav_item = 0;
                        cx.notify();
                    }))
                    .child(Self::nav_side_item(
                        "n-home-row",
                        LucideIcon::House,
                        "Home",
                        self.nav_item == 0,
                        p,
                    )),
            )
            .child(
                div()
                    .id("n-docs")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.nav_item = 1;
                        cx.notify();
                    }))
                    .child(Self::nav_side_item(
                        "n-docs-row",
                        LucideIcon::FileText,
                        "Documents",
                        self.nav_item == 1,
                        p,
                    )),
            );

        let tab_widget = v_flex()
            .w_full()
            .min_h(px(140.))
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(
                TabBar::new("n-doc-tabs")
                    .underline()
                    .selected_index(self.nav_doc_tab)
                    .children([Tab::new().label("First"), Tab::new().label("Second")])
                    .on_click(cx.listener(|this, index: &usize, _, cx| {
                        this.nav_doc_tab = *index;
                        cx.notify();
                    })),
            )
            .child(div().p_3().text_sm().child(if self.nav_doc_tab == 0 {
                "First page"
            } else {
                "Second page"
            }));

        let command_bar = h_flex()
            .w_full()
            .px_2()
            .py_1()
            .gap_1()
            .items_center()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(
                Button::new("n-new")
                    .ghost()
                    .icon(LucideIcon::Plus)
                    .label("New"),
            )
            .child(
                Button::new("n-edit")
                    .ghost()
                    .icon(LucideIcon::Pencil)
                    .label("Edit"),
            )
            .child(
                Button::new("n-share")
                    .ghost()
                    .icon(LucideIcon::Share2)
                    .label("Share"),
            )
            .child(
                Button::new("n-del")
                    .ghost()
                    .icon(LucideIcon::Trash)
                    .label("Delete"),
            )
            .child(div().flex_1())
            .child(
                Button::new("n-more")
                    .ghost()
                    .icon(LucideIcon::Ellipsis)
                    .dropdown_menu(|menu, _, cx| {
                        crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                        menu.item(
                            PopupMenuItem::new("More commands")
                                .icon(crate::app_menu::menu_icon(LucideIcon::Ellipsis)),
                        )
                    }),
            );

        let menu_and_tool = v_flex()
            .w_full()
            .gap_2()
            .child(
                h_flex().child(Button::new("n-file").ghost().label("File").dropdown_menu(
                    |menu, _, cx| {
                        crate::app_menu::set_menu_dark(Theme::global(cx).is_dark());
                        menu.item(
                            PopupMenuItem::new("Open")
                                .icon(crate::app_menu::menu_icon(LucideIcon::FolderOpen)),
                        )
                    },
                )),
            )
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        Button::new("n-bold")
                            .ghost()
                            .icon(LucideIcon::Bold)
                            .label("Bold"),
                    )
                    .child(
                        Button::new("n-italic")
                            .ghost()
                            .icon(LucideIcon::Italic)
                            .label("Italic"),
                    ),
            );

        let ribbon_body = if self.nav_ribbon == 0 {
            h_flex()
                .gap_2()
                .child(Self::ribbon_button(LucideIcon::Clipboard, "Paste", p))
                .child(Self::ribbon_button(LucideIcon::Copy, "Copy", p))
                .into_any_element()
        } else {
            div()
                .text_xs()
                .text_color(p.text_secondary)
                .child("Insert")
                .into_any_element()
        };

        let ribbon = v_flex()
            .w_full()
            .gap_1()
            .child(
                TabBar::new("n-ribbon")
                    .underline()
                    .selected_index(self.nav_ribbon)
                    .children([Tab::new().label("Home"), Tab::new().label("Insert")])
                    .on_click(cx.listener(|this, index: &usize, _, cx| {
                        this.nav_ribbon = *index;
                        cx.notify();
                    })),
            )
            .child(
                v_flex()
                    .w_full()
                    .h(px(96.))
                    .px_2()
                    .py_1()
                    .rounded_lg()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .child(ribbon_body)
                    .child(div().text_xs().text_color(p.text_secondary).child(
                        if self.nav_ribbon == 0 {
                            "Clipboard"
                        } else {
                            ""
                        },
                    )),
            );

        let splitter = h_flex()
            .w_full()
            .h(px(80.))
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(div().flex_1().h_full().p_3().text_sm().child("Left pane"))
            .child(div().w(px(1.)).h_full().bg(p.border))
            .child(div().flex_1().h_full().p_3().text_sm().child("Right pane"));

        v_flex()
            .w_full()
            .gap_4()
            .child(Self::section_title("Breadcrumb", p))
            .child(breadcrumb)
            .child(Self::section_title("Tabs", p))
            .child(
                TabBar::new("n-pivot")
                    .underline()
                    .selected_index(self.nav_pivot)
                    .children([
                        Tab::new().label("All"),
                        Tab::new().label("Unread"),
                        Tab::new().label("Flagged"),
                    ])
                    .on_click(cx.listener(|this, index: &usize, _, cx| {
                        this.nav_pivot = *index;
                        cx.notify();
                    })),
            )
            .child(Self::section_title("Pagination", p))
            .child(
                Pagination::new("n-pages")
                    .current_page(self.nav_page)
                    .total_pages(12)
                    .on_click(cx.listener(|this, page: &usize, _, cx| {
                        this.nav_page = *page;
                        cx.notify();
                    })),
            )
            .child(Self::section_title("Navigation bar", p))
            .child(nav_bar)
            .child(Self::section_title("Tab widget", p))
            .child(tab_widget)
            .child(Self::section_title("Command bar", p))
            .child(command_bar)
            .child(Self::section_title("Menu bar and tool bar", p))
            .child(menu_and_tool)
            .child(Self::section_title("Ribbon", p))
            .child(ribbon)
            .child(Self::section_title("Splitter", p))
            .child(splitter)
            .child(Self::section_title("Status bar", p))
            .child(StatusBar::new())
            .into_any_element()
    }

    fn collection_row(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        selected: bool,
        p: &Palette,
    ) -> AnyElement {
        div()
            .id(id)
            .w_full()
            .px_3()
            .py_2()
            .rounded_md()
            .cursor_pointer()
            .bg(if selected { p.selection } else { p.tile_bg })
            .when(!selected, |el| el.hover(|el| el.bg(p.hover)))
            .text_sm()
            .child(label.into())
            .into_any_element()
    }

    fn render_collections_page(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let mut list_rows = Vec::new();
        for index in 0..7 {
            list_rows.push(
                div()
                    .id(("coll-list", index))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.coll_list = index;
                        cx.notify();
                    }))
                    .child(Self::collection_row(
                        ("coll-list-row", index),
                        format!("Item {}", index + 1),
                        self.coll_list == index,
                        p,
                    ))
                    .into_any_element(),
            );
        }

        let mut view_rows = Vec::new();
        for index in 0..5 {
            view_rows.push(
                div()
                    .id(("coll-view", index))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.coll_view = index;
                        cx.notify();
                    }))
                    .child(Self::collection_row(
                        ("coll-view-row", index),
                        format!("View item {}", index + 1),
                        self.coll_view == index,
                        p,
                    ))
                    .into_any_element(),
            );
        }

        let mut table_rows = Vec::new();
        for row in 0..4 {
            table_rows.push(
                TableRow::new()
                    .child(TableCell::new().child(format!("File {row}")))
                    .child(TableCell::new().child(format!("{} KB", row * 10)))
                    .child(TableCell::new().child("md")),
            );
        }

        let mut virtual_rows = Vec::new();
        for index in 0..80 {
            virtual_rows.push(
                div()
                    .w_full()
                    .px_3()
                    .py_1()
                    .text_sm()
                    .child(format!("Row {}", index + 1))
                    .into_any_element(),
            );
        }

        let slides = ["Slide 1", "Slide 2", "Slide 3"];
        let mut dots = Vec::new();
        for index in 0..slides.len() {
            dots.push(
                div()
                    .id(("coll-dot", index))
                    .size(px(8.))
                    .rounded_full()
                    .cursor_pointer()
                    .bg(if self.coll_carousel == index {
                        p.accent
                    } else {
                        p.border
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.coll_carousel = index;
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }

        v_flex()
            .w_full()
            .gap_4()
            .child(Self::section_title("List", p))
            .child(
                v_flex()
                    .id("coll-list-box")
                    .w_full()
                    .h(px(180.))
                    .overflow_y_scrollbar()
                    .gap_1()
                    .p_1()
                    .rounded_lg()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .children(list_rows),
            )
            .child(Self::section_title("List view", p))
            .child(
                v_flex()
                    .id("coll-view-box")
                    .w_full()
                    .h(px(140.))
                    .overflow_y_scrollbar()
                    .gap_1()
                    .p_1()
                    .rounded_lg()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .children(view_rows),
            )
            .child(Self::section_title("Table", p))
            .child(
                div()
                    .w_full()
                    .h(px(200.))
                    .rounded_lg()
                    .border_1()
                    .border_color(p.border)
                    .overflow_hidden()
                    .child(
                        Table::new()
                            .child(
                                TableHeader::new().child(
                                    TableRow::new()
                                        .child(TableHead::new().child("Name"))
                                        .child(TableHead::new().child("Size"))
                                        .child(TableHead::new().child("Type")),
                                ),
                            )
                            .child(TableBody::new().children(table_rows)),
                    ),
            )
            .child(Self::section_title("Tree", p))
            .child(
                v_flex()
                    .w_full()
                    .h(px(140.))
                    .rounded_lg()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .overflow_hidden()
                    .child(
                        div()
                            .w_full()
                            .px_3()
                            .py_2()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_secondary)
                            .border_b_1()
                            .border_color(p.border)
                            .child("Name"),
                    )
                    .child(
                        v_flex()
                            .p_2()
                            .gap_1()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        Icon::new(LucideIcon::ChevronDown)
                                            .with_size(px(14.))
                                            .text_color(p.text_secondary),
                                    )
                                    .child(div().text_sm().child("Folder")),
                            )
                            .child(div().pl_6().text_sm().child("File.txt")),
                    ),
            )
            .child(Self::section_title("Virtual list (100 000 rows)", p))
            .child(
                v_flex()
                    .id("coll-virtual")
                    .w_full()
                    .h(px(160.))
                    .overflow_y_scrollbar()
                    .rounded_lg()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .children(virtual_rows),
            )
            .child(Self::section_title("Graphics", p))
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(220.))
                    .rounded_lg()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.hover)
                    .overflow_hidden()
                    .child({
                        let line_color = p.text_secondary;
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                let mut builder = PathBuilder::stroke(px(1.5));
                                builder.move_to(point(
                                    bounds.origin.x + px(86.),
                                    bounds.origin.y + px(44.),
                                ));
                                builder.line_to(point(
                                    bounds.origin.x + px(306.),
                                    bounds.origin.y + px(134.),
                                ));
                                if let Ok(path) = builder.build() {
                                    window.paint_path(path, line_color);
                                }
                            },
                        )
                        .absolute()
                        .inset_0()
                    })
                    .child(
                        div()
                            .absolute()
                            .left(px(16.))
                            .top(px(16.))
                            .w(px(140.))
                            .h(px(56.))
                            .px_3()
                            .rounded_lg()
                            .border_1()
                            .border_color(p.accent)
                            .bg(p.tile_bg)
                            .flex()
                            .items_center()
                            .child(div().text_sm().child("Start")),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(236.))
                            .top(px(106.))
                            .w(px(140.))
                            .h(px(56.))
                            .px_3()
                            .rounded_lg()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .flex()
                            .items_center()
                            .child(div().text_sm().child("Finish")),
                    ),
            )
            .child(Self::section_title("Carousel", p))
            .child(
                v_flex()
                    .w_full()
                    .gap_2()
                    .child(
                        div()
                            .w_full()
                            .h(px(160.))
                            .rounded_lg()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.accent.opacity(0.12))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(slides[self.coll_carousel.min(slides.len() - 1)]),
                    )
                    .child(h_flex().gap_2().justify_center().children(dots)),
            )
            .child(Self::section_title("Upload area", p))
            .child(
                v_flex()
                    .w_full()
                    .h(px(100.))
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .rounded_lg()
                    .border_1()
                    .border_dashed()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .child(
                        Icon::new(LucideIcon::Upload)
                            .with_size(px(20.))
                            .text_color(p.text_secondary),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Drop files here"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child("or click to browse"),
                    ),
            )
            .into_any_element()
    }

    fn render_dialogs_page(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let input = self.dialog_input.clone();
        let color = self.dialog_color.clone();

        let dialog_buttons = h_flex()
            .gap_2()
            .flex_wrap()
            .child(
                Button::new("dlg-content")
                    .label("Content dialog")
                    .on_click(|_, window, cx| {
                        window.open_dialog(cx, |dialog, _, _| {
                            dialog
                                .title("Delete file?")
                                .child(div().text_sm().child("This cannot be undone."))
                                .footer(
                                    DialogFooter::new()
                                        .child(
                                            Button::new("dlg-content-cancel")
                                                .icon(LucideIcon::X)
                                                .label("Cancel")
                                                .on_click(|_, window, cx| {
                                                    window.close_dialog(cx);
                                                }),
                                        )
                                        .child(
                                            Button::new("dlg-content-ok")
                                                .primary()
                                                .icon(LucideIcon::CircleCheck)
                                                .label("OK")
                                                .on_click(|_, window, cx| {
                                                    window.close_dialog(cx);
                                                }),
                                        ),
                                )
                        });
                    }),
            )
            .child(
                Button::new("dlg-message")
                    .label("Message")
                    .on_click(|_, window, cx| {
                        window.open_dialog(cx, |dialog, _, _| {
                            dialog
                                .title("Info")
                                .child(div().text_sm().child("Saved"))
                                .footer(
                                    DialogFooter::new().child(
                                        Button::new("dlg-msg-ok")
                                            .primary()
                                            .icon(LucideIcon::CircleCheck)
                                            .label("OK")
                                            .on_click(|_, window, cx| {
                                                window.close_dialog(cx);
                                            }),
                                    ),
                                )
                        });
                    }),
            )
            .child({
                let input = input.clone();
                Button::new("dlg-input")
                    .label("Input")
                    .on_click(move |_, window, cx| {
                        let input = input.clone();
                        window.open_dialog(cx, move |dialog, _, cx| {
                            dialog
                                .title("Rename")
                                .child(crate::field_chrome::with_clear(
                                    &input,
                                    cx,
                                    Input::new(&input),
                                ))
                                .footer(
                                    DialogFooter::new()
                                        .child(
                                            Button::new("dlg-in-cancel")
                                                .icon(LucideIcon::X)
                                                .label("Cancel")
                                                .on_click(|_, window, cx| {
                                                    window.close_dialog(cx);
                                                }),
                                        )
                                        .child(
                                            Button::new("dlg-in-ok")
                                                .primary()
                                                .icon(LucideIcon::CircleCheck)
                                                .label("OK")
                                                .on_click(|_, window, cx| {
                                                    window.close_dialog(cx);
                                                }),
                                        ),
                                )
                        });
                    })
            })
            .child({
                let color = color.clone();
                Button::new("dlg-color")
                    .label("Color")
                    .on_click(move |_, window, cx| {
                        let color = color.clone();
                        window.open_dialog(cx, move |dialog, _, _| {
                            dialog
                                .title("Color")
                                .child(ColorPicker::new(&color))
                                .footer(
                                    DialogFooter::new()
                                        .child(
                                            Button::new("dlg-color-cancel")
                                                .icon(LucideIcon::X)
                                                .label("Cancel")
                                                .on_click(|_, window, cx| {
                                                    window.close_dialog(cx);
                                                }),
                                        )
                                        .child(
                                            Button::new("dlg-color-ok")
                                                .primary()
                                                .icon(LucideIcon::CircleCheck)
                                                .label("OK")
                                                .on_click(|_, window, cx| {
                                                    window.close_dialog(cx);
                                                }),
                                        ),
                                )
                        });
                    })
            })
            .child(
                Button::new("dlg-wizard")
                    .label("Wizard")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dialog_wizard = true;
                        this.dialog_wizard_step = 0;
                        cx.notify();
                    })),
            )
            .child(
                Popover::new("dlg-popconfirm")
                    .open(self.dialog_popconfirm)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.dialog_popconfirm = *open;
                        cx.notify();
                    }))
                    .trigger(Button::new("dlg-popconfirm-btn").label("Popconfirm"))
                    .content({
                        let view = view.clone();
                        move |_, _, _| {
                            let view = view.clone();
                            v_flex()
                                .gap_2()
                                .w(px(240.))
                                .child(div().text_sm().child("Delete this item?"))
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .justify_end()
                                        .child({
                                            let view = view.clone();
                                            Button::new("dlg-pop-no")
                                                .icon(LucideIcon::X)
                                                .label("No")
                                                .on_click(move |_, _, cx| {
                                                    view.update(cx, |this, cx| {
                                                        this.dialog_popconfirm = false;
                                                        cx.notify();
                                                    });
                                                })
                                        })
                                        .child({
                                            let view = view.clone();
                                            Button::new("dlg-pop-yes")
                                                .primary()
                                                .icon(LucideIcon::CircleCheck)
                                                .label("Yes")
                                                .on_click(move |_, _, cx| {
                                                    view.update(cx, |this, cx| {
                                                        this.dialog_popconfirm = false;
                                                        cx.notify();
                                                    });
                                                })
                                        }),
                                )
                                .into_any_element()
                        }
                    }),
            )
            .child(
                Popover::new("dlg-flyout")
                    .open(self.dialog_flyout)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.dialog_flyout = *open;
                        cx.notify();
                    }))
                    .trigger(Button::new("dlg-flyout-btn").label("Flyout"))
                    .content(|_, _, _| div().text_sm().child("Flyout content").into_any_element()),
            )
            .child({
                let view = view.clone();
                div()
                    .id("dlg-tip-anchor")
                    .on_prepaint(move |bounds, _, cx| {
                        view.update(cx, |this, _| this.dialog_tip_bounds = bounds);
                    })
                    .child(
                        Popover::new("dlg-tip")
                            .open(self.dialog_tip)
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.dialog_tip = *open;
                                cx.notify();
                            }))
                            .trigger(Button::new("dlg-tip-btn").label("Teaching tip"))
                            .content(|_, _, _| {
                                v_flex()
                                    .gap_1()
                                    .w(px(240.))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("Tip"),
                                    )
                                    .child(
                                        div().text_sm().child("Teaching tips point at a control."),
                                    )
                                    .into_any_element()
                            }),
                    )
            })
            .child(
                Button::new("dlg-tooltip")
                    .label("Fluent tooltip")
                    .tooltip("Fluent tooltip text"),
            );

        let mut notification_buttons = h_flex().gap_2().flex_wrap().child(
            Button::new("dlg-msg-bar")
                .label("Message bar")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.dialog_message_bar = true;
                    cx.notify();
                })),
        );
        notification_buttons =
            notification_buttons
                .child(Button::new("dlg-float").label("Floating message").on_click(
                    |_, window, cx| {
                        window.push_notification(
                            Notification::success("All changes saved").title("Saved"),
                            cx,
                        );
                    },
                ))
                .child(
                    Button::new("dlg-toast")
                        .label("Toast")
                        .on_click(|_, window, cx| {
                            window.push_notification(
                                Notification::new()
                                    .title("Toast")
                                    .message("Shown at the screen corner"),
                                cx,
                            );
                        }),
                )
                .child(
                    Button::new("dlg-snack")
                        .label("Snackbar")
                        .on_click(|_, window, cx| {
                            window.push_notification(
                                Notification::new()
                                    .message("Item archived")
                                    .action(|_, _, _| {
                                        Button::new("dlg-undo")
                                            .icon(LucideIcon::Undo2)
                                            .label("Undo")
                                    }),
                                cx,
                            );
                        }),
                )
                .child(
                    Button::new("dlg-drawer")
                        .label("Drawer")
                        .on_click(|_, window, cx| {
                            window.open_sheet_at(Placement::Right, cx, |sheet, _, _| {
                                sheet.title("Drawer").child(div().child("Drawer content"))
                            });
                        }),
                )
                .child(
                    Button::new("dlg-sheet")
                        .label("Sheet")
                        .on_click(|_, window, cx| {
                            window.open_sheet_at(Placement::Bottom, cx, |sheet, _, _| {
                                sheet
                                    .title("Bottom sheet")
                                    .size(px(220.))
                                    .child(div().child("Bottom sheet"))
                            });
                        }),
                )
                .child(
                    Button::new("dlg-splash")
                        .label("Splash")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.dialog_splash = true;
                            cx.notify();
                            cx.spawn(async move |this, cx| {
                                cx.background_executor()
                                    .timer(std::time::Duration::from_millis(1200))
                                    .await;
                                let _ = this.update(cx, |this, cx| {
                                    this.dialog_splash = false;
                                    cx.notify();
                                });
                            })
                            .detach();
                        })),
                )
                .child(
                    Button::new("dlg-spot")
                        .label("Spotlight")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.dialog_spotlight = true;
                            cx.notify();
                        })),
                );

        let mut info_bars = v_flex().w_full().gap_2();
        let info_specs = [
            ("Info", "Informational message"),
            ("Success", "Done"),
            ("Warning", "Check settings"),
            ("Error", "Something failed"),
        ];
        for (index, (title, message)) in info_specs.into_iter().enumerate() {
            if !self.dialog_info[index] {
                continue;
            }
            let alert = match index {
                1 => Alert::success(("dlg-info", index), message),
                2 => Alert::warning(("dlg-info", index), message),
                3 => Alert::error(("dlg-info", index), message),
                _ => Alert::info(("dlg-info", index), message),
            };
            info_bars = info_bars.child(alert.title(title).on_close(cx.listener(
                move |this, _, _, cx| {
                    this.dialog_info[index] = false;
                    cx.notify();
                },
            )));
        }

        let mut notes = v_flex()
            .w_full()
            .min_h(px(220.))
            .gap_2()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Notifications"),
                    )
                    .child(
                        Button::new("dlg-clear")
                            .icon(LucideIcon::Broom)
                            .label("Clear all")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.dialog_note_a = false;
                                this.dialog_note_b = false;
                                cx.notify();
                            })),
                    ),
            );
        if self.dialog_note_a {
            notes = notes.child(
                Alert::success("dlg-note-a", "Restart to finish installing")
                    .title("Update ready")
                    .on_close(cx.listener(|this, _, _, cx| {
                        this.dialog_note_a = false;
                        cx.notify();
                    })),
            );
        }
        if self.dialog_note_b {
            notes = notes.child(
                Alert::warning("dlg-note-b", "Check your network connection")
                    .title("Sync paused")
                    .on_close(cx.listener(|this, _, _, cx| {
                        this.dialog_note_b = false;
                        cx.notify();
                    })),
            );
        }
        if !self.dialog_note_a && !self.dialog_note_b {
            notes = notes.child(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child("No new notifications"),
            );
        }

        let mut page = v_flex()
            .w_full()
            .gap_4()
            .child(Self::section_title("Dialogs", p))
            .child(dialog_buttons)
            .child(Self::section_title("Notifications", p))
            .child(notification_buttons);
        if self.dialog_message_bar {
            page = page.child(
                Alert::success("dlg-msg-inline", "All changes saved")
                    .title("Saved")
                    .on_close(cx.listener(|this, _, _, cx| {
                        this.dialog_message_bar = false;
                        cx.notify();
                    })),
            );
        }
        page.child(Self::section_title("Info bars", p))
            .child(info_bars)
            .child(Self::section_title("Notification center", p))
            .child(notes)
            .into_any_element()
    }

    fn render_dialog_overlays(&self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut layers = Vec::new();
        if self.dialog_wizard {
            let step = self.dialog_wizard_step.min(2);
            let labels = ["Welcome", "Choose options", "All set"];
            let steps = ["Welcome", "Options", "Finish"];
            layers.push(
                div()
                    .id("dlg-wizard-overlay")
                    .absolute()
                    .inset_0()
                    .bg(gpui_kit::hsla(0., 0., 0., 0.35))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        v_flex()
                            .w(px(420.))
                            .gap_3()
                            .p_4()
                            .rounded_lg()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Setup"),
                            )
                            .child(h_flex().gap_2().children(steps.into_iter().enumerate().map(
                                |(index, label)| {
                                    div()
                                        .text_xs()
                                        .text_color(if index == step {
                                            p.accent
                                        } else {
                                            p.text_secondary
                                        })
                                        .child(label)
                                },
                            )))
                            .child(div().text_sm().child(labels[step]))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .justify_end()
                                    .child(
                                        Button::new("dlg-wiz-cancel")
                                            .icon(LucideIcon::X)
                                            .label("Cancel")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.dialog_wizard = false;
                                                cx.notify();
                                            })),
                                    )
                                    .when(step > 0, |el| {
                                        el.child(
                                            Button::new("dlg-wiz-back")
                                                .icon(LucideIcon::ChevronLeft)
                                                .label("Back")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.dialog_wizard_step =
                                                        this.dialog_wizard_step.saturating_sub(1);
                                                    cx.notify();
                                                })),
                                        )
                                    })
                                    .child(
                                        Button::new("dlg-wiz-next")
                                            .primary()
                                            .icon(if step == 2 {
                                                LucideIcon::CircleCheck
                                            } else {
                                                LucideIcon::ChevronRight
                                            })
                                            .label(if step == 2 { "Finish" } else { "Next" })
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                if this.dialog_wizard_step >= 2 {
                                                    this.dialog_wizard = false;
                                                } else {
                                                    this.dialog_wizard_step += 1;
                                                }
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
                    .into_any_element(),
            );
        }
        if self.dialog_splash {
            layers.push(
                div()
                    .id("dlg-splash-overlay")
                    .absolute()
                    .inset_0()
                    .bg(gpui_kit::hsla(0., 0., 0., 0.28))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        v_flex()
                            .w(px(320.))
                            .gap_2()
                            .p_4()
                            .items_center()
                            .rounded_lg()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Fluent gallery"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(p.text_secondary)
                                    .child("Loading sample…"),
                            )
                            .child(
                                ProgressCircle::new("dlg-splash-ring")
                                    .loading(true)
                                    .color(p.accent)
                                    .size(px(28.)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .child("Almost ready"),
                            ),
                    )
                    .into_any_element(),
            );
        }
        if self.dialog_spotlight {
            let hole = self.dialog_tip_bounds;
            let has_hole = hole.size.width > px(0.) && hole.size.height > px(0.);
            let pad = px(4.);
            let hole_left = hole.origin.x - pad;
            let hole_top = hole.origin.y - pad;
            let hole_w = hole.size.width + pad * 2.;
            let hole_h = hole.size.height + pad * 2.;
            let dim = gpui_kit::hsla(0., 0., 0., 0.45);
            let card = v_flex()
                .w(px(300.))
                .gap_2()
                .p_3()
                .rounded_lg()
                .border_1()
                .border_color(p.border)
                .bg(p.tile_bg)
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Teaching tip button"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .child("Spotlight highlights a control."),
                )
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_xs().text_color(p.text_secondary).child("1 / 1"))
                        .child(
                            h_flex()
                                .gap_2()
                                .child(
                                    Button::new("dlg-spot-skip")
                                        .icon(LucideIcon::SkipForward)
                                        .label("Skip")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.dialog_spotlight = false;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("dlg-spot-done")
                                        .primary()
                                        .icon(LucideIcon::CircleCheck)
                                        .label("Done")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.dialog_spotlight = false;
                                            cx.notify();
                                        })),
                                ),
                        ),
                );
            let mut overlay = div().id("dlg-spot-overlay").absolute().inset_0();
            if has_hole {
                overlay = overlay
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .w_full()
                            .h(hole_top)
                            .bg(dim),
                    )
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top(hole_top + hole_h)
                            .w_full()
                            .bottom_0()
                            .bg(dim),
                    )
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top(hole_top)
                            .w(hole_left)
                            .h(hole_h)
                            .bg(dim),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(hole_left + hole_w)
                            .top(hole_top)
                            .right_0()
                            .h(hole_h)
                            .bg(dim),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(hole_left)
                            .top(hole_top)
                            .w(hole_w)
                            .h(hole_h)
                            .rounded_md()
                            .border_1()
                            .border_color(p.accent),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(hole.origin.x)
                            .top(hole.origin.y + hole.size.height + px(8.))
                            .child(card),
                    );
            } else {
                overlay = overlay
                    .bg(dim)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(card);
            }
            layers.push(overlay.into_any_element());
        }
        layers
    }

    fn render_page(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let title = self.page.title();
        let mut body = v_flex()
            .id("gallery-page-body")
            .w_full()
            .flex_none()
            .gap_4()
            .p_4()
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(title),
            );

        match self.page {
            Page::Apps => {
                body = body
                    .child(Self::section_title("Note", &p))
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child(
                                "Soft-blue tracker chrome (ui_chrome) as used by finance / food / habits / fitness.",
                            ),
                    )
                    .child(Self::section_title("Tracker buttons", &p))
                    .child(Self::card(
                        &p,
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .child(Button::new("g-add").primary().label("Add").icon(IconName::Plus))
                            .child(Button::new("g-primary").primary().label("Primary"))
                            .child(Button::new("g-secondary").secondary().label("Secondary"))
                            .child(Button::new("g-idle").label("Idle / Cancel"))
                            .child(Button::new("g-ok").success().icon(LucideIcon::Check).label("Success"))
                            .child(Button::new("g-del").danger().icon(LucideIcon::Trash).label("Danger")),
                    ))
                    .child(Self::section_title("Date field (SoftCalendar popup)", &p))
                    .child(Self::card(
                        &p,
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                crate::field_chrome::wrap(
                                    &self.name_input,
                                    window,
                                    cx,
                                    Input::new(&self.name_input).w(px(220.)),
                                ),
                            )
                            .child(self.render_date_field(&p, window, cx)),
                    ))
                    .child(Self::section_title("SoftCalendar (inline)", &p))
                    .child(self.render_soft_calendar(CalTarget::Inline, &p, cx))
                    .child(Self::section_title("Form chrome", &p))
                    .child(Self::card(
                        &p,
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child(
                                Checkbox::new("g-check")
                                    .label("Include archived")
                                    .checked(self.check)
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.check = *checked;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Switch::new("g-switch")
                                    .label("This month")
                                    .checked(self.switch_on)
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.switch_on = *checked;
                                        cx.notify();
                                    })),
                            ),
                    ))
                    .child(Self::section_title("Drop zone", &p))
                    .child(
                        div()
                            .w_full()
                            .h(px(88.))
                            .rounded_lg()
                            .border_1()
                            .border_color(p.accent)
                            .items_center()
                            .justify_center()
                            .text_sm()
                            .text_color(p.text_secondary)
                            .child("Drop files here"),
                    );
            }
            Page::Basic => {
                body = body.child(self.render_basic_page(&p, cx));
            }
            Page::Text => {
                body = body.child(self.render_text_page(window, &p, cx));
            }
            Page::Display => {
                body = body.child(self.render_display_page(&p, cx));
            }
            Page::Cards => {
                body = body.child(self.render_cards_page(&p, cx));
            }
            Page::Navigation => {
                body = body.child(self.render_navigation_page(&p, cx));
            }
            Page::Collections => {
                body = body.child(self.render_collections_page(&p, cx));
            }
            Page::Dialogs => {
                body = body.child(self.render_dialogs_page(&p, cx));
            }
            Page::Pickers => {
                body = body.child(self.render_pickers_page(window, &p, cx));
            }
            Page::Editors => {
                body = body.child(self.render_editors_page(window, &p, cx));
            }
            Page::System => {
                body = body.child(self.render_system_page(&p, cx));
            }
        }

        div()
            .id("gallery-page")
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .child(
                div()
                    .id("gallery-page-scroll")
                    .size_full()
                    .flex()
                    .flex_col()
                    .overflow_y_scroll()
                    .track_scroll(&self.page_scroll)
                    .child(body),
            )
            .child(div().absolute().inset_0().child(crate::scroll_pane::styled(
                Scrollbar::vertical(&self.page_scroll),
            )))
            .into_any_element()
    }

    fn cal_model(&self, target: CalTarget) -> SoftCalendarModel {
        match target {
            CalTarget::Popup => self.date_popup_cal,
            CalTarget::Inline => self.inline_cal,
            CalTarget::Fluent => self.fluent_cal,
            CalTarget::FluentPicker => self.fluent_picker_cal,
        }
    }

    fn cal_model_mut(&mut self, target: CalTarget) -> &mut SoftCalendarModel {
        match target {
            CalTarget::Popup => &mut self.date_popup_cal,
            CalTarget::Inline => &mut self.inline_cal,
            CalTarget::Fluent => &mut self.fluent_cal,
            CalTarget::FluentPicker => &mut self.fluent_picker_cal,
        }
    }

    fn run_terminal_command(&mut self, cx: &mut Context<Self>) {
        if self.terminal_running {
            return;
        }
        let command = self.terminal_input.read(cx).value().trim().to_string();
        if command.is_empty() {
            return;
        }
        self.terminal_clear = true;
        self.terminal_lines.push(format!("> {command}").into());
        self.terminal_running = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let command_for_shell = command.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move { run_shell_command(&command_for_shell) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if !outcome.0.is_empty() {
                    for line in outcome.0.lines() {
                        this.terminal_lines.push(line.to_string().into());
                    }
                }
                this.terminal_lines
                    .push(format!("[exit {}]", outcome.1).into());
                this.terminal_running = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn render_editors_page(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let log_row = self
            .log_level
            .read(cx)
            .selected_index(cx)
            .map(|path| path.row)
            .unwrap_or(1);
        let min_level = LOG_LEVELS
            .get(log_row)
            .map(|(_, level)| *level)
            .unwrap_or(20);
        let log_color = |level: i32| {
            if level >= 40 {
                hexa(STATUS_CRITICAL, 1.)
            } else if level >= 30 {
                hexa(0x009A_6700, 1.)
            } else if level <= 10 {
                p.text_secondary
            } else {
                p.text
            }
        };
        let terminal_bg = if self.dark {
            hexa(0x1E_1E_1E, 1.)
        } else {
            hexa(0xFB_FB_FB, 1.)
        };

        v_flex()
            .w_full()
            .gap_4()
            .child(Self::section_title("Code editor", p))
            .child(Editor::new(&self.code_editor).h(px(160.)).w_full())
            .child(Self::section_title("Markdown", p))
            .child(
                div()
                    .id("gallery-markdown")
                    .w_full()
                    .h(px(160.))
                    .overflow_y_scrollbar()
                    .child(TextView::markdown("gallery-markdown-view", MARKDOWN_SAMPLE)),
            )
            .child(Self::section_title("Chat", p))
            .child(
                v_flex()
                    .w_full()
                    .gap_1()
                    .child(Self::chat_bubble(
                        "Hi! How are you?",
                        Some("Anna"),
                        "10:01",
                        false,
                        p,
                    ))
                    .child(Self::chat_bubble("Great, thanks!", None, "10:02", true, p)),
            )
            .child(Self::section_title("Terminal", p))
            .child(
                v_flex()
                    .w_full()
                    .gap_1()
                    .child(
                        div()
                            .id("gallery-terminal-out")
                            .w_full()
                            .h(px(140.))
                            .overflow_y_scrollbar()
                            .p_2()
                            .rounded_md()
                            .border_1()
                            .border_color(p.border)
                            .bg(terminal_bg)
                            .font_family("Consolas")
                            .text_sm()
                            .children(self.terminal_lines.iter().enumerate().map(|(ix, line)| {
                                div().id(("gallery-terminal-line", ix)).child(line.clone())
                            })),
                    )
                    .child(crate::field_chrome::wrap(
                        &self.terminal_input,
                        window,
                        cx,
                        Input::new(&self.terminal_input).w_full(),
                    )),
            )
            .child(Self::section_title("Log", p))
            .child(
                v_flex()
                    .w_full()
                    .gap_1()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(div().text_xs().text_color(p.text_secondary).child("Level"))
                            .child(
                                Select::new(&self.log_level)
                                    .bg(crate::field_chrome::field_fill(cx))
                                    .w(px(140.)),
                            ),
                    )
                    .child(
                        div()
                            .id("gallery-log")
                            .w_full()
                            .h(px(100.))
                            .overflow_y_scrollbar()
                            .p_2()
                            .rounded_md()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.tile_bg)
                            .font_family("Consolas")
                            .text_sm()
                            .children(LOG_RECORDS.iter().enumerate().filter_map(
                                |(ix, (level, text))| {
                                    (*level >= min_level).then(|| {
                                        div()
                                            .id(("gallery-log-line", ix))
                                            .text_color(log_color(*level))
                                            .child(*text)
                                    })
                                },
                            )),
                    ),
            )
            .into_any_element()
    }

    fn chat_bubble(
        text: &'static str,
        sender: Option<&'static str>,
        time: &'static str,
        outgoing: bool,
        p: &Palette,
    ) -> impl IntoElement {
        let bubble = div()
            .px_3()
            .py_2()
            .rounded_lg()
            .max_w(px(420.))
            .text_sm()
            .when(outgoing, |el| {
                el.bg(p.accent).text_color(hexa(0xFF_FF_FF, 1.))
            })
            .when(!outgoing, |el| {
                el.bg(p.tile_bg)
                    .border_1()
                    .border_color(p.border)
                    .text_color(p.text)
            })
            .child(text);
        let mut column = v_flex().gap_1().when(outgoing, |el| el.items_end());
        if let Some(sender) = sender {
            column = column.child(div().text_xs().text_color(p.text_secondary).child(sender));
        }
        column = column
            .child(bubble)
            .child(div().text_xs().text_color(p.text_secondary).child(time));
        h_flex()
            .w_full()
            .when(outgoing, |el| el.justify_end())
            .child(column)
    }

    fn system_blur_radius(&self, cx: &App) -> i32 {
        self.system_blur.read(cx).value().end().round() as i32
    }

    fn capture_system_screen(&mut self, cx: &mut Context<Self>) {
        if self.system_busy {
            return;
        }
        let index = self
            .system_screen
            .read(cx)
            .selected_index(cx)
            .map(|path| path.row)
            .unwrap_or(0);
        self.system_busy = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let captured = cx
                .background_executor()
                .spawn(async move { hsk_win::capture_screen(index) })
                .await;
            let _ = this.update(cx, |this, cx| match captured {
                Some(image) => {
                    this.system_source = Some(image);
                    this.system_preview_message = SharedString::default();
                    this.rebuild_system_preview(cx);
                }
                None => {
                    this.system_source = None;
                    this.system_preview = None;
                    this.system_preview_message = "Capture failed.".into();
                    this.system_busy = false;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn rebuild_system_preview(&mut self, cx: &mut Context<Self>) {
        let Some(source) = self.system_source.clone() else {
            cx.notify();
            return;
        };
        let radius = self.system_blur_radius(cx);
        self.system_preview_gen = self.system_preview_gen.wrapping_add(1);
        let preview_gen = self.system_preview_gen;
        self.system_busy = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let blurred = cx
                .background_executor()
                .spawn(async move {
                    let rgba = crate::system_blur::exponential_blur(
                        source.width,
                        source.height,
                        &source.rgba,
                        radius,
                    );
                    rgba_to_render_image(source.width, source.height, rgba)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.system_preview_gen != preview_gen {
                    return;
                }
                this.system_preview = blurred;
                this.system_busy = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn render_system_page(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let radius = self.system_blur_radius(cx);
        let preview = if let Some(image) = &self.system_preview {
            img(image.clone())
                .size_full()
                .object_fit(ObjectFit::Contain)
                .into_any_element()
        } else {
            div()
                .text_sm()
                .text_color(p.text_secondary)
                .child(self.system_preview_message.clone())
                .into_any_element()
        };
        v_flex()
            .w_full()
            .gap_4()
            .child(Self::section_title("Note", p))
            .child(
                div().text_sm().text_color(p.text_secondary).child(
                    "Helpers from fluent.system: ScreenCaptureManager (QScreen.grabWindow) and exponential_blur (IIR).",
                ),
            )
            .child(Self::section_title("Capture", p))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(Select::new(&self.system_screen).bg(crate::field_chrome::field_fill(cx)).w(px(240.)))
                    .child(
                        Button::new("sys-capture")
                            .primary()
                            .icon(LucideIcon::Camera)
                            .label("Capture screen")
                            .disabled(self.system_busy)
                            .on_click(cx.listener(|this, _, _, cx| this.capture_system_screen(cx))),
                    ),
            )
            .child(Self::section_title("Blur", p))
            .child(
                v_flex()
                    .w_full()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(format!("Blur radius: {radius}")),
                    )
                    .child(Slider::new(&self.system_blur).w_full()),
            )
            .child(Self::section_title("Preview", p))
            .child(
                div()
                    .id("gallery-system-preview")
                    .w_full()
                    .h(px(280.))
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .child(preview),
            )
            .into_any_element()
    }

    fn close_picker_popups(&mut self) {
        self.date_popup_open = false;
        self.fluent_picker_open = false;
        self.roller_date_open = false;
        self.roller_time_open = false;
        self.roller_pair_open = false;
    }

    fn apply_calendar_date(
        &mut self,
        target: CalTarget,
        date: CivilDate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match target {
            CalTarget::Popup => self.apply_popup_date(date, window, cx),
            CalTarget::FluentPicker => self.apply_fluent_picker_date(date, cx),
            CalTarget::Inline | CalTarget::Fluent => {
                self.cal_model_mut(target).select(date);
                cx.notify();
            }
        }
    }

    fn apply_calendar_preset(
        &mut self,
        target: CalTarget,
        date: CivilDate,
        window: &mut Window,
        cx: &mut Context<Self>,
        inline: impl FnOnce(&mut SoftCalendarModel),
    ) {
        match target {
            CalTarget::Popup => self.apply_popup_date(date, window, cx),
            CalTarget::FluentPicker => self.apply_fluent_picker_date(date, cx),
            CalTarget::Inline | CalTarget::Fluent => {
                inline(self.cal_model_mut(target));
                cx.notify();
            }
        }
    }

    fn toggle_date_popup(&mut self, cx: &mut Context<Self>) {
        if self.date_popup_open {
            self.date_popup_open = false;
        } else {
            self.close_picker_popups();
            if let Some(date) = CivilDate::parse(&self.apps_date_input.read(cx).value()) {
                self.date_field_date = date;
            }
            self.date_popup_cal = SoftCalendarModel::from_date(self.date_field_date);
            self.date_popup_open = true;
        }
        cx.notify();
    }

    fn apply_popup_date(&mut self, date: CivilDate, window: &mut Window, cx: &mut Context<Self>) {
        self.date_field_date = date;
        self.date_popup_cal.select(date);
        self.apps_date_input.update(cx, |state, cx| {
            state.set_value(date.format(), window, cx);
        });
        self.date_popup_open = false;
        cx.notify();
    }

    fn render_date_field(
        &self,
        p: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity();
        let calendar_icon = div()
            .id("apps-date-cal-icon")
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| this.toggle_date_popup(cx)))
            .child(
                Icon::new(LucideIcon::Calendar)
                    .with_size(px(14.))
                    .text_color(p.accent),
            );
        let chevron = div()
            .id("apps-date-chevron")
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| this.toggle_date_popup(cx)))
            .child(
                Icon::new(LucideIcon::ChevronDown)
                    .with_size(px(12.))
                    .text_color(p.text_secondary),
            );
        div()
            .id("apps-date-field")
            .relative()
            .flex_shrink_0()
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, _| this.date_field_bounds = bounds);
            })
            .child(crate::field_chrome::wrap_plain(
                &self.apps_date_input,
                window,
                cx,
                Input::new(&self.apps_date_input)
                    .w(px(176.))
                    .prefix(calendar_icon)
                    .suffix(chevron),
            ))
    }

    fn render_date_popup(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let position = point(
            self.date_field_bounds.origin.x,
            self.date_field_bounds.bottom() + px(4.),
        );
        deferred(
            anchored()
                .position(position)
                .snap_to_window_with_margin(px(8.))
                .child(
                    div()
                        .id("apps-date-popup")
                        .occlude()
                        .on_mouse_down_out(cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                            if !this.date_field_bounds.contains(&ev.position) {
                                this.date_popup_open = false;
                                cx.notify();
                            }
                        }))
                        .child(self.render_soft_calendar(CalTarget::Popup, p, cx)),
                ),
        )
        .with_priority(gpui_kit::base::POPUP_PRIORITY)
    }

    fn apply_fluent_picker_date(&mut self, date: CivilDate, cx: &mut Context<Self>) {
        self.fluent_picker_date = date;
        self.fluent_picker_cal.select(date);
        self.fluent_picker_open = false;
        cx.notify();
    }

    fn render_pickers_page(
        &self,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let entity = cx.entity();
        let pair_label = match self.roller_pair {
            Some((left, right)) => format!(
                "{} {}",
                ["A", "B", "C"][left.min(2)],
                ["1", "2", "3"][right.min(2)]
            ),
            None => "Pick pair".into(),
        };
        v_flex()
            .w_full()
            .gap_4()
            .child(Self::section_title(
                "Apps date field (SoftCalendar popup)",
                p,
            ))
            .child(self.render_date_field(p, window, cx))
            .child(Self::section_title("Apps SoftCalendar (inline)", p))
            .child(self.render_soft_calendar(CalTarget::Inline, p, cx))
            .child(Self::section_title(
                "Fluent calendar picker (also SoftCalendar)",
                p,
            ))
            .child(
                h_flex()
                    .gap_3()
                    .items_start()
                    .flex_wrap()
                    .child(
                        div()
                            .id("fluent-cal-picker-btn")
                            .on_prepaint({
                                let entity = entity.clone();
                                move |bounds, _, cx| {
                                    entity.update(cx, |this, _| this.fluent_picker_bounds = bounds);
                                }
                            })
                            .child(
                                Button::new("fluent-cal-picker")
                                    .icon(LucideIcon::Calendar)
                                    .label(self.fluent_picker_date.format())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if this.fluent_picker_open {
                                            this.fluent_picker_open = false;
                                        } else {
                                            this.close_picker_popups();
                                            this.fluent_picker_cal = SoftCalendarModel::from_date(
                                                this.fluent_picker_date,
                                            );
                                            this.fluent_picker_open = true;
                                        }
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(self.render_soft_calendar(CalTarget::Fluent, p, cx)),
            )
            .child(Self::section_title("Fluent rollers (catalog only)", p))
            .child(
                h_flex()
                    .gap_3()
                    .items_start()
                    .flex_wrap()
                    .child(self.render_roller_trigger(
                        "roller-date-btn",
                        self.roller_date.format(),
                        p,
                        cx,
                        |this| this.roller_date_bounds,
                        |this, bounds| this.roller_date_bounds = bounds,
                        |this| {
                            if this.roller_date_open {
                                this.roller_date_open = false;
                            } else {
                                this.close_picker_popups();
                                this.roller_date_draft = this.date_draft_from(this.roller_date);
                                this.roller_date_open = true;
                            }
                        },
                    ))
                    .child(self.render_roller_trigger(
                        "roller-time-btn",
                        format!("{:02}:{:02}", self.roller_hour, self.roller_minute),
                        p,
                        cx,
                        |this| this.roller_time_bounds,
                        |this, bounds| this.roller_time_bounds = bounds,
                        |this| {
                            if this.roller_time_open {
                                this.roller_time_open = false;
                            } else {
                                this.close_picker_popups();
                                this.roller_time_draft = [this.roller_hour, this.roller_minute];
                                this.roller_time_open = true;
                            }
                        },
                    ))
                    .child(self.render_roller(RollerId::Standalone, ROLLER_W, true, p, cx))
                    .child(self.render_roller_trigger(
                        "roller-pair-btn",
                        pair_label,
                        p,
                        cx,
                        |this| this.roller_pair_bounds,
                        |this, bounds| this.roller_pair_bounds = bounds,
                        |this| {
                            if this.roller_pair_open {
                                this.roller_pair_open = false;
                            } else {
                                this.close_picker_popups();
                                let (left, right) = this.roller_pair.unwrap_or((0, 0));
                                this.roller_pair_draft = [left, right];
                                this.roller_pair_open = true;
                            }
                        },
                    )),
            )
            .into_any_element()
    }

    fn date_draft_from(&self, date: CivilDate) -> [usize; 3] {
        let year_start = CivilDate::today().year - 100;
        let year_index = (date.year - year_start).clamp(0, 110) as usize;
        [
            date.day.saturating_sub(1) as usize,
            date.month.saturating_sub(1) as usize,
            year_index,
        ]
    }

    fn render_roller_trigger(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        _p: &Palette,
        cx: &mut Context<Self>,
        _bounds: impl Fn(&Self) -> Bounds<Pixels> + 'static,
        set_bounds: impl Fn(&mut Self, Bounds<Pixels>) + 'static,
        toggle: impl Fn(&mut Self) + 'static,
    ) -> impl IntoElement {
        let entity = cx.entity();
        div()
            .id(format!("{id}-wrap"))
            .on_prepaint(move |bounds, _, cx| {
                entity.update(cx, |this, _| set_bounds(this, bounds));
            })
            .child(
                Button::new(id)
                    .label(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        toggle(this);
                        cx.notify();
                    })),
            )
    }

    fn roller_items(&self, id: RollerId) -> Vec<String> {
        match id {
            RollerId::Standalone => (1..=30).map(|day| day.to_string()).collect(),
            RollerId::DateDay => (1..=31).map(|day| format!("{day:02}")).collect(),
            RollerId::DateMonth => MONTH_NAMES.iter().map(|name| (*name).to_string()).collect(),
            RollerId::DateYear => {
                let start = CivilDate::today().year - 100;
                (0..111)
                    .map(|offset| (start + offset).to_string())
                    .collect()
            }
            RollerId::TimeHour => (0..24).map(|hour| format!("{hour:02}")).collect(),
            RollerId::TimeMinute => (0..60).map(|minute| format!("{minute:02}")).collect(),
            RollerId::PairLeft => ["A", "B", "C"].into_iter().map(str::to_string).collect(),
            RollerId::PairRight => ["1", "2", "3"].into_iter().map(str::to_string).collect(),
        }
    }

    fn roller_index(&self, id: RollerId) -> usize {
        match id {
            RollerId::Standalone => self.roller_day,
            RollerId::DateDay => self.roller_date_draft[0],
            RollerId::DateMonth => self.roller_date_draft[1],
            RollerId::DateYear => self.roller_date_draft[2],
            RollerId::TimeHour => self.roller_time_draft[0],
            RollerId::TimeMinute => self.roller_time_draft[1],
            RollerId::PairLeft => self.roller_pair_draft[0],
            RollerId::PairRight => self.roller_pair_draft[1],
        }
    }

    fn set_roller_index(&mut self, id: RollerId, index: usize) {
        match id {
            RollerId::Standalone => self.roller_day = index,
            RollerId::DateDay => self.roller_date_draft[0] = index,
            RollerId::DateMonth => self.roller_date_draft[1] = index,
            RollerId::DateYear => self.roller_date_draft[2] = index,
            RollerId::TimeHour => self.roller_time_draft[0] = index,
            RollerId::TimeMinute => self.roller_time_draft[1] = index,
            RollerId::PairLeft => self.roller_pair_draft[0] = index,
            RollerId::PairRight => self.roller_pair_draft[1] = index,
        }
    }

    fn step_roller(&mut self, id: RollerId, delta: i32, looping: bool) {
        let len = self.roller_items(id).len();
        if len == 0 {
            return;
        }
        let current = self.roller_index(id) as i32;
        let next = if looping {
            (current + delta).rem_euclid(len as i32) as usize
        } else {
            (current + delta).clamp(0, len as i32 - 1) as usize
        };
        self.set_roller_index(id, next);
    }

    fn render_roller(
        &self,
        id: RollerId,
        width: f32,
        looping: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let items = self.roller_items(id);
        let current = self.roller_index(id);
        let len = items.len().max(1);
        let half = ROLLER_VISIBLE / 2;
        let mut col = v_flex()
            .id(match id {
                RollerId::Standalone => "roller-standalone",
                RollerId::DateDay => "roller-date-day",
                RollerId::DateMonth => "roller-date-month",
                RollerId::DateYear => "roller-date-year",
                RollerId::TimeHour => "roller-time-hour",
                RollerId::TimeMinute => "roller-time-minute",
                RollerId::PairLeft => "roller-pair-left",
                RollerId::PairRight => "roller-pair-right",
            })
            .w(px(width))
            .h(px(ROLLER_ROW_H * ROLLER_VISIBLE as f32))
            .overflow_hidden()
            .rounded_md()
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .on_scroll(cx.listener(move |this, ev: &ScrollEvent, _, cx| {
                let dy = match ev.delta {
                    ScrollDelta::Lines(point) => point.y,
                    ScrollDelta::Pixels(point) => px_f32(point.y),
                };
                if dy > 0. {
                    this.step_roller(id, -1, looping);
                } else if dy < 0. {
                    this.step_roller(id, 1, looping);
                }
                cx.stop_propagation();
                cx.notify();
            }));
        for row in -half..=half {
            let raw = current as i32 + row;
            let index = if looping {
                raw.rem_euclid(len as i32) as usize
            } else if (0..len as i32).contains(&raw) {
                raw as usize
            } else {
                usize::MAX
            };
            let label = items.get(index).cloned().unwrap_or_default();
            let selected = row == 0;
            col = col.child(
                div()
                    .id((
                        match id {
                            RollerId::Standalone => "rs",
                            RollerId::DateDay => "rd",
                            RollerId::DateMonth => "rm",
                            RollerId::DateYear => "ry",
                            RollerId::TimeHour => "rh",
                            RollerId::TimeMinute => "rn",
                            RollerId::PairLeft => "pl",
                            RollerId::PairRight => "pr",
                        },
                        (row + half) as usize,
                    ))
                    .h(px(ROLLER_ROW_H))
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_sm()
                    .text_color(if selected {
                        hexa(0xFF_FF_FF, 1.0)
                    } else {
                        p.text
                    })
                    .when(selected, |el| el.bg(p.accent).rounded_sm())
                    .when(!selected, |el| el.hover(|el| el.bg(p.hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if index != usize::MAX {
                            this.set_roller_index(id, index);
                            cx.notify();
                        }
                    }))
                    .child(label),
            );
        }
        col
    }

    fn roller_popup_shell(
        &self,
        id: &'static str,
        bounds: Bounds<Pixels>,
        p: &Palette,
        cx: &mut Context<Self>,
        body: impl IntoElement,
        accept: impl Fn(&mut Self) + Clone + 'static,
        cancel: impl Fn(&mut Self) + Clone + 'static,
    ) -> impl IntoElement {
        let position = point(bounds.origin.x, bounds.bottom() + px(4.));
        let cancel_out = cancel.clone();
        deferred(
            anchored()
                .position(position)
                .snap_to_window_with_margin(px(8.))
                .child(
                    v_flex()
                        .id(id)
                        .occlude()
                        .gap_2()
                        .p_2()
                        .rounded_lg()
                        .border_1()
                        .border_color(p.border)
                        .bg(p.tile_bg)
                        .on_mouse_down_out(cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                            if !bounds.contains(&ev.position) {
                                cancel_out(this);
                                cx.notify();
                            }
                        }))
                        .child(body)
                        .child(
                            h_flex()
                                .gap_2()
                                .child(
                                    Button::new(format!("{id}-cancel"))
                                        .icon(LucideIcon::X)
                                        .label("Cancel")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cancel(this);
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new(format!("{id}-ok"))
                                        .primary()
                                        .icon(LucideIcon::CircleCheck)
                                        .label("OK")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            accept(this);
                                            cx.notify();
                                        })),
                                ),
                        ),
                ),
        )
        .with_priority(gpui_kit::base::POPUP_PRIORITY)
    }

    fn render_fluent_picker_popup(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let position = point(
            self.fluent_picker_bounds.origin.x,
            self.fluent_picker_bounds.bottom() + px(4.),
        );
        deferred(
            anchored()
                .position(position)
                .snap_to_window_with_margin(px(8.))
                .child(
                    div()
                        .id("fluent-cal-picker-popup")
                        .occlude()
                        .on_mouse_down_out(cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                            if !this.fluent_picker_bounds.contains(&ev.position) {
                                this.fluent_picker_open = false;
                                cx.notify();
                            }
                        }))
                        .child(self.render_soft_calendar(CalTarget::FluentPicker, p, cx)),
                ),
        )
        .with_priority(gpui_kit::base::POPUP_PRIORITY)
    }

    fn render_roller_date_popup(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let body = h_flex()
            .gap_0()
            .child(self.render_roller(RollerId::DateDay, ROLLER_W, true, p, cx))
            .child(self.render_roller(RollerId::DateMonth, ROLLER_W * 2., true, p, cx))
            .child(self.render_roller(RollerId::DateYear, ROLLER_W, true, p, cx));
        self.roller_popup_shell(
            "roller-date-popup",
            self.roller_date_bounds,
            p,
            cx,
            body,
            |this| {
                let year = CivilDate::today().year - 100 + this.roller_date_draft[2] as i32;
                let month = this.roller_date_draft[1] as u32 + 1;
                let day = (this.roller_date_draft[0] as u32 + 1).min(days_in_month(year, month));
                this.roller_date = CivilDate::new(year, month, day);
                this.roller_date_open = false;
            },
            |this| this.roller_date_open = false,
        )
    }

    fn render_roller_time_popup(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let body = h_flex()
            .gap_0()
            .child(self.render_roller(RollerId::TimeHour, ROLLER_W, true, p, cx))
            .child(self.render_roller(RollerId::TimeMinute, ROLLER_W, true, p, cx));
        self.roller_popup_shell(
            "roller-time-popup",
            self.roller_time_bounds,
            p,
            cx,
            body,
            |this| {
                this.roller_hour = this.roller_time_draft[0];
                this.roller_minute = this.roller_time_draft[1];
                this.roller_time_open = false;
            },
            |this| this.roller_time_open = false,
        )
    }

    fn render_roller_pair_popup(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let body = h_flex()
            .gap_0()
            .child(self.render_roller(RollerId::PairLeft, ROLLER_W, true, p, cx))
            .child(self.render_roller(RollerId::PairRight, ROLLER_W, true, p, cx));
        self.roller_popup_shell(
            "roller-pair-popup",
            self.roller_pair_bounds,
            p,
            cx,
            body,
            |this| {
                this.roller_pair = Some((this.roller_pair_draft[0], this.roller_pair_draft[1]));
                this.roller_pair_open = false;
            },
            |this| this.roller_pair_open = false,
        )
    }

    fn render_soft_calendar(
        &self,
        target: CalTarget,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let model = self.cal_model(target);
        let today = CivilDate::today();
        let surface = if self.dark {
            hexa(0x2A_2A_2A, 1.0)
        } else {
            hexa(0xFF_FF_FF, 1.0)
        };
        let outside = if self.dark {
            hexa(0x7A_7A_7A, 1.0)
        } else {
            hexa(0xBF_BF_BF, 1.0)
        };
        let panel_border = if self.dark {
            hexa(0xFF_FF_FF, 0.12)
        } else {
            hexa(0xE8_E8_E8, 1.0)
        };
        let hairline = if self.dark {
            hexa(0xFF_FF_FF, 0.08)
        } else {
            hexa(0xF0_F0_F0, 1.0)
        };
        let weekday = p.text_secondary;
        let selected_fill = surface;
        let kind = match target {
            CalTarget::Popup => "popup",
            CalTarget::Inline => "inline",
            CalTarget::Fluent => "fluent",
            CalTarget::FluentPicker => "fluent-picker",
        };

        let mut header = h_flex()
            .w_full()
            .h(px(44.))
            .px_2()
            .gap_0p5()
            .items_center()
            .child(Self::cal_nav_button(
                format!("{kind}-prev-year"),
                LucideIcon::ChevronsLeft,
                p,
                cx.listener(move |this, _, _, cx| {
                    this.cal_model_mut(target).prev_jump();
                    cx.notify();
                }),
            ));
        if model.panel == SoftCalPanel::Day {
            header = header.child(Self::cal_nav_button(
                format!("{kind}-prev-month"),
                LucideIcon::ChevronLeft,
                p,
                cx.listener(move |this, _, _, cx| {
                    this.cal_model_mut(target).shift_months(-1);
                    cx.notify();
                }),
            ));
        }
        header = header.child(
            h_flex()
                .flex_1()
                .min_w_0()
                .justify_center()
                .items_center()
                .gap_0()
                .when(model.panel == SoftCalPanel::Day, |el| {
                    el.child(Self::cal_title_chip(
                        format!("{kind}-title-month"),
                        model.title_month(),
                        p,
                        cx.listener(move |this, _, _, cx| {
                            this.cal_model_mut(target).open_month_pick();
                            cx.notify();
                        }),
                    ))
                })
                .child(Self::cal_title_chip(
                    format!("{kind}-title-year"),
                    model.title_year(),
                    p,
                    cx.listener(move |this, _, _, cx| {
                        this.cal_model_mut(target).open_year_pick();
                        cx.notify();
                    }),
                )),
        );
        if model.panel == SoftCalPanel::Day {
            header = header.child(Self::cal_nav_button(
                format!("{kind}-next-month"),
                LucideIcon::ChevronRight,
                p,
                cx.listener(move |this, _, _, cx| {
                    this.cal_model_mut(target).shift_months(1);
                    cx.notify();
                }),
            ));
        }
        header = header.child(Self::cal_nav_button(
            format!("{kind}-next-year"),
            LucideIcon::ChevronsRight,
            p,
            cx.listener(move |this, _, _, cx| {
                this.cal_model_mut(target).next_jump();
                cx.notify();
            }),
        ));

        let body = match model.panel {
            SoftCalPanel::Day => {
                let weeks = model.weeks();
                let mut grid =
                    v_flex()
                        .w_full()
                        .child(h_flex().w_full().h(px(28.)).items_center().children(
                            WEEKDAYS.iter().map(|label| {
                                div()
                                    .flex_1()
                                    .text_xs()
                                    .text_color(weekday)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(*label)
                            }),
                        ));
                for (week_i, week) in weeks.iter().enumerate() {
                    let mut row = h_flex().w_full().h(px(36.));
                    for (day_i, date) in week.iter().copied().enumerate() {
                        let in_month =
                            date.month == model.view_month && date.year == model.view_year;
                        let selected = date == model.selected;
                        let is_today = date == today;
                        let text_color = if selected {
                            p.text
                        } else if is_today {
                            p.accent
                        } else if in_month {
                            p.text
                        } else {
                            outside
                        };
                        row = row.child(
                            div()
                                .id((kind, week_i * 7 + day_i))
                                .flex_1()
                                .h_full()
                                .p(px(3.))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.apply_calendar_date(target, date, window, cx);
                                }))
                                .child(
                                    div()
                                        .size_full()
                                        .rounded(px(4.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_sm()
                                        .text_color(text_color)
                                        .when(selected, |el| {
                                            el.border_1().border_color(p.accent).bg(selected_fill)
                                        })
                                        .when(!selected && is_today, |el| el.bg(p.selection))
                                        .when(!selected && !is_today, |el| {
                                            el.hover(|el| el.bg(p.hover))
                                        })
                                        .child(date.day.to_string()),
                                ),
                        );
                    }
                    grid = grid.child(row);
                }
                grid.into_any_element()
            }
            SoftCalPanel::Month => {
                let mut grid = v_flex().w_full().px_2().py_3().gap_3();
                for row_i in 0..4 {
                    let mut row = h_flex().w_full().gap_2();
                    for col_i in 0..3 {
                        let month = (row_i * 3 + col_i + 1) as u32;
                        let label = month_labels()[(month - 1) as usize];
                        let selected =
                            month == model.view_month && model.month_pick_year == model.view_year;
                        let is_current =
                            month == today.month && model.month_pick_year == today.year;
                        row = row.child(
                            div()
                                .id((kind, 100 + month as usize))
                                .flex_1()
                                .h(px(40.))
                                .rounded(px(4.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_sm()
                                .text_color(if selected {
                                    p.text
                                } else if is_current {
                                    p.accent
                                } else {
                                    p.text
                                })
                                .when(selected, |el| {
                                    el.border_1().border_color(p.accent).bg(selected_fill)
                                })
                                .when(!selected && is_current, |el| el.bg(p.selection))
                                .when(!selected && !is_current, |el| el.hover(|el| el.bg(p.hover)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.cal_model_mut(target).pick_month(month);
                                    cx.notify();
                                }))
                                .child(label),
                        );
                    }
                    grid = grid.child(row);
                }
                grid.into_any_element()
            }
            SoftCalPanel::Year => {
                let years = model.year_panel_years();
                let mut grid = v_flex().w_full().px_2().py_3().gap_3();
                for row_i in 0..4 {
                    let mut row = h_flex().w_full().gap_2();
                    for col_i in 0..3 {
                        let year = years[row_i * 3 + col_i];
                        let muted = year < model.decade_start || year >= model.decade_start + 10;
                        let selected = year == model.view_year;
                        let is_current = year == today.year;
                        row = row.child(
                            div()
                                .id((kind, 200 + (year - model.decade_start + 1) as usize))
                                .flex_1()
                                .h(px(40.))
                                .rounded(px(4.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_sm()
                                .text_color(if selected {
                                    p.text
                                } else if is_current {
                                    p.accent
                                } else if muted {
                                    outside
                                } else {
                                    p.text
                                })
                                .when(selected, |el| {
                                    el.border_1().border_color(p.accent).bg(selected_fill)
                                })
                                .when(!selected && is_current, |el| el.bg(p.selection))
                                .when(!selected && !is_current, |el| el.hover(|el| el.bg(p.hover)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.cal_model_mut(target).pick_year(year);
                                    cx.notify();
                                }))
                                .child(year.to_string()),
                        );
                    }
                    grid = grid.child(row);
                }
                grid.into_any_element()
            }
        };

        v_flex()
            .id(format!("soft-calendar-{kind}"))
            .w(px(POPUP_WIDTH))
            .flex_shrink_0()
            .rounded(px(8.))
            .border_1()
            .border_color(panel_border)
            .bg(surface)
            .overflow_hidden()
            .child(header)
            .child(div().w_full().h(px(1.)).bg(hairline))
            .child(body)
            .child(div().w_full().h(px(1.)).bg(hairline))
            .child(
                h_flex()
                    .w_full()
                    .h(px(36.))
                    .px_1()
                    .items_center()
                    .child(Self::cal_footer_button(
                        format!("{kind}-yesterday"),
                        "Yesterday",
                        p,
                        cx.listener(move |this, _, window, cx| {
                            let date = CivilDate::today().add_days(-1);
                            this.apply_calendar_preset(target, date, window, cx, |model| {
                                model.select_yesterday();
                            });
                        }),
                    ))
                    .child(Self::cal_footer_button(
                        format!("{kind}-today"),
                        "Today",
                        p,
                        cx.listener(move |this, _, window, cx| {
                            let date = CivilDate::today();
                            this.apply_calendar_preset(target, date, window, cx, |model| {
                                model.select_today();
                            });
                        }),
                    ))
                    .child(Self::cal_footer_button(
                        format!("{kind}-plus"),
                        "+1 day",
                        p,
                        cx.listener(move |this, _, window, cx| {
                            let date = this.cal_model(target).selected.add_days(1);
                            this.apply_calendar_preset(target, date, window, cx, |model| {
                                model.shift_selected(1);
                            });
                        }),
                    ))
                    .child(Self::cal_footer_button(
                        format!("{kind}-minus"),
                        "-1 day",
                        p,
                        cx.listener(move |this, _, window, cx| {
                            let date = this.cal_model(target).selected.add_days(-1);
                            this.apply_calendar_preset(target, date, window, cx, |model| {
                                model.shift_selected(-1);
                            });
                        }),
                    )),
            )
    }

    fn cal_nav_button(
        id: impl Into<ElementId>,
        icon: LucideIcon,
        p: &Palette,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .w(px(28.))
            .h(px(28.))
            .rounded(px(4.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|el| el.bg(p.hover))
            .on_click(on_click)
            .child(
                Icon::new(icon)
                    .with_size(px(16.))
                    .text_color(p.text_secondary),
            )
    }

    fn cal_title_chip(
        id: impl Into<ElementId>,
        label: String,
        p: &Palette,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .px_1p5()
            .py_0p5()
            .rounded(px(4.))
            .cursor_pointer()
            .font_weight(FontWeight::BOLD)
            .text_sm()
            .text_color(p.text)
            .hover(|el| el.bg(p.hover))
            .on_click(on_click)
            .child(label)
    }

    fn cal_footer_button(
        id: impl Into<ElementId>,
        label: &'static str,
        p: &Palette,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .flex_1()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.accent)
            .hover(|el| el.bg(p.hover).text_color(p.text))
            .on_click(on_click)
            .child(label)
    }
}

impl Render for GalleryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.render_identity_content(window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

impl GalleryView {
    fn render_identity_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if self.terminal_clear {
            self.terminal_input.update(cx, |state, cx| {
                state.set_value("", window, cx);
            });
            self.terminal_clear = false;
        }
        let was_dark = self.dark;
        crate::caption_chrome::sync_cached_theme(&mut self.dark, cx);
        if was_dark != self.dark {
            apply_theme(self.dark, cx);
        }
        let p = self.palette();
        let status = self.status.clone();
        v_flex()
            .id("gallery-root")
            .relative()
            .size_full()
            .bg(crate::caption_chrome::window_fill(self.dark, p.window_bg))
            .text_color(p.text)
            .child(self.render_titlebar(window, cx))
            .child(
                h_flex()
                    .id("gallery-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(self.render_sidebar(cx))
                    .child(self.render_page(window, cx)),
            )
            .child(
                h_flex()
                    .flex_shrink_0()
                    .px_4()
                    .py_2()
                    .border_t_1()
                    .border_color(p.border)
                    .bg(p.titlebar_bg)
                    .child(div().text_xs().text_color(p.text_secondary).child(status)),
            )
            .when(
                self.date_popup_open && matches!(self.page, Page::Apps | Page::Pickers),
                |el| el.child(self.render_date_popup(&p, cx)),
            )
            .when(
                self.fluent_picker_open && self.page == Page::Pickers,
                |el| el.child(self.render_fluent_picker_popup(&p, cx)),
            )
            .when(self.roller_date_open && self.page == Page::Pickers, |el| {
                el.child(self.render_roller_date_popup(&p, cx))
            })
            .when(self.roller_time_open && self.page == Page::Pickers, |el| {
                el.child(self.render_roller_time_popup(&p, cx))
            })
            .when(self.roller_pair_open && self.page == Page::Pickers, |el| {
                el.child(self.render_roller_pair_popup(&p, cx))
            })
            .children(self.render_dialog_overlays(&p, cx))
    }
}

pub fn open_gallery_window(
    dark: bool,
    icon_path: PathBuf,
    cx: &mut App,
) -> Task<anyhow::Result<AnyWindowHandle>> {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(crate::window_placement::app_window_bounds(cx));
    options.window_background = WindowBackgroundAppearance::MicaBackdrop;
    options.window_min_size = Some(size(px(900.), px(600.)));
    if let Some(titlebar) = options.titlebar.as_mut() {
        titlebar.title = Some(WINDOW_TITLE.into());
    }
    let open = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
        if icon_path.is_file() {
            let _ = hsk_win::apply_window_icons(Some(icon_path.as_path()));
        }
        let caption_icon = crate::caption_chrome::caption_icon_path(&icon_path);
        cx.new(|cx| GalleryView::new(caption_icon, dark, window, cx))
    });
    cx.spawn(async move |_| {
        let (handle, _view) = open.await.map_err(|err| anyhow::anyhow!("{err:#}"))?;
        Ok(handle)
    })
}
