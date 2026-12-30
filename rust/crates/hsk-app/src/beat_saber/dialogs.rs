//! Dialogs of the tracker: import of places, missing covers and import results.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

use crate::dialog_parts::{finish, open_dialog_with, primary_ok_with};
use crate::identity_menu::{div, h_flex, v_flex, IdentityDiv};
use crate::picture_list::{PictureList, ZoneSize};
use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::select::{SearchableVec, Select, SelectState};
use gpui_kit::component::theme::Theme;
use gpui_kit::component::IndexPath;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::covers::MissingCover;
use super::db::{format_observed_at, group_digits, BeatSaberDb, DIFFICULTY_NAMES};
use super::lightbox::{self, load_raster, Lightbox, Raster};
use super::parts::{fixed, grow, table, Cell, Column};
use super::places::{gallery_caption, parse_int_like, Catalog, ParsedPlace, ResultRow, Staged};
use super::{Palette, NEW_CLEAR_BADGE, RANK_CAUTION, RANK_DANGER};

const MODES: [&str; 5] = ["Standard", "OneSaber", "NoArrows", "90Degree", "360Degree"];
const TILE_WIDTH: f32 = 176.;
const THUMB_SIDE: f32 = 140.;
/// Share of the review row given to the screenshot. Kept for the next screenshot.
static REVIEW_PICTURE_SHARE: Mutex<f32> = Mutex::new(0.48);
const REVIEW_PICTURE_MIN: f32 = 280.;
const REVIEW_FORM_MIN: f32 = 500.;
const REVIEW_PAD: f32 = 12.;

/// Wait for a dialog. `None` means that it was closed without an answer.
pub async fn answer<T: Send + 'static>(cx: &AsyncApp, rx: Receiver<T>) -> Option<T> {
    cx.background_executor()
        .spawn(async move { rx.recv().ok() })
        .await
}

/// Caption bar, body and keyboard focus of a dialog with a fixed size. Esc closes it.
pub fn frame(
    title: &str,
    focus: &FocusHandle,
    body: impl IntoElement,
    window: &Window,
    cx: &App,
) -> IdentityDiv {
    v_flex()
        .relative()
        .size_full()
        .track_focus(focus)
        .on_key_down(|event: &KeyDownEvent, window, _| {
            if event.keystroke.key == "escape" {
                window.remove_window();
            }
        })
        .bg(crate::dialog_chrome::fill(cx))
        .child(crate::dialog_chrome::title_bar(
            format!("{title} - Harrix Swiss Knife"),
            window,
            cx,
        ))
        .child(body)
}

pub fn close_button(id: &'static str) -> Button {
    Button::new(id)
        .icon(LucideIcon::X)
        .label("Close")
        .on_click(|_, window, _| window.remove_window())
}

fn body() -> IdentityDiv {
    v_flex().flex_1().min_h_0().p_3().gap_3()
}

fn footer() -> IdentityDiv {
    h_flex().w_full().flex_shrink_0().justify_end().gap_2()
}

fn note(text: impl Into<SharedString>, p: &Palette) -> IdentityDiv {
    div()
        .flex_shrink_0()
        .text_sm()
        .text_color(p.text_secondary)
        .child(text.into())
}

// ----------------------------------------------------------- songs without covers

struct MissingCoversView {
    songs: Vec<MissingCover>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    tx: Sender<()>,
}

/// The answer means that the user wants to download the covers.
pub fn missing_covers(cx: &mut App, dark: bool, songs: Vec<MissingCover>) -> Receiver<()> {
    let (tx, rx) = channel();
    open_dialog_with(
        cx,
        dark,
        "Songs without covers",
        720.,
        480.,
        move |focus, _, _| MissingCoversView {
            songs,
            scroll: ScrollHandle::new(),
            focus,
            tx,
        },
    );
    rx
}

impl Render for MissingCoversView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        const COLUMNS: [Column; 3] = [
            grow("Song", 200.),
            grow("Pack", 160.),
            fixed("Status", 190.),
        ];
        let p = Palette::from_dark(Theme::global(cx).is_dark());
        let rows: Vec<Vec<Cell>> = self
            .songs
            .iter()
            .map(|song| {
                vec![
                    Cell::new(song.title.clone(), p.text),
                    Cell::new(song.pack.clone(), p.text),
                    Cell::new(song.status, p.text_secondary),
                ]
            })
            .collect();
        let content = body()
            .child(note(
                format!("{} song(s) without a cached cover.", self.songs.len()),
                &p,
            ))
            .child(table(
                "bs-missing",
                &COLUMNS,
                &rows,
                None,
                None,
                &self.scroll,
                &p,
                window,
            ))
            .child(
                footer().child(close_button("bs-missing-close")).child(
                    Button::new("bs-missing-download")
                        .icon(LucideIcon::ImageDown)
                        .label("Download missing…")
                        .on_click(cx.listener(|this, _, window, _| finish(&this.tx, (), window))),
                ),
            );
        let content = frame("Songs without covers", &self.focus, content, window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

// ----------------------------------------------------------------- PC screenshots

struct PcImportView {
    pictures: Entity<PictureList>,
    focus: FocusHandle,
    tx: Sender<Vec<PathBuf>>,
}

/// Pick or drop leaderboard screenshots from this computer.
pub fn pc_import(cx: &mut App, dark: bool) -> Receiver<Vec<PathBuf>> {
    let (tx, rx) = channel();
    open_dialog_with(
        cx,
        dark,
        "Import PC places",
        840.,
        560.,
        move |focus, _, cx| {
            let pictures = cx.new(|_| {
                PictureList::new(PathBuf::new(), false, ZoneSize::Fill)
                    .hint("Drag and drop leaderboard screenshots here, or paste (Ctrl+V)")
            });
            cx.observe(&pictures, |_, _, cx| cx.notify()).detach();
            PcImportView {
                pictures,
                focus,
                tx,
            }
        },
    );
    rx
}

impl PcImportView {
    fn accept(&self, window: &mut Window, cx: &App) {
        let mut paths = self.pictures.read(cx).paths();
        paths.retain(|path| {
            let extension = path.extension().unwrap_or_default().to_string_lossy();
            matches!(
                extension.to_lowercase().as_str(),
                "jpg" | "jpeg" | "png" | "webp" | "avif"
            )
        });
        finish(&self.tx, paths, window);
    }
}

impl Render for PcImportView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::from_dark(Theme::global(cx).is_dark());
        let (zone, [add, _, paste]) = self
            .pictures
            .update(cx, |list, cx| (list.zone(cx), list.buttons(cx)));
        let content = body()
            .child(note(
                "Add Beat Saber leaderboard screenshots from PC. These files will be parsed and stored as place history.",
                &p,
            ))
            .child(zone)
            .child(
                h_flex()
                    .w_full()
                    .flex_shrink_0()
                    .gap_2()
                    .child(add)
                    .child(paste)
                    .child(div().flex_1())
                    .child(
                        Button::new("bs-pc-cancel")
                            .icon(LucideIcon::X)
                            .label("Cancel")
                            .on_click(|_, window, _| window.remove_window()),
                    )
                    .child(primary_ok_with(
                        "Import",
                        cx.listener(|this, _, window, cx| this.accept(window, cx)),
                    )),
            );
        let content = frame("Import PC places", &self.focus, content, window, cx).on_key_down(
            cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                if key.key == "v" && key.modifiers.secondary(cx) {
                    this.pictures.update(cx, PictureList::paste);
                } else if key.key == "enter" && this.focus.is_focused(window) {
                    this.accept(window, cx);
                }
            }),
        );
        crate::identity_menu::attach(window, cx, content)
    }
}

// -------------------------------------------------------------- Quest screenshots

struct Tile {
    path: PathBuf,
    caption: String,
    checked: bool,
    thumb: Option<Raster>,
    failed: bool,
}

struct GalleryView {
    tiles: Vec<Tile>,
    scroll: ScrollHandle,
    lightbox: Option<Entity<Lightbox>>,
    focus: FocusHandle,
    tx: Sender<GalleryChoice>,
}

/// What the Quest gallery decided about the pulled screenshots.
pub struct GalleryChoice {
    /// One flag for each screenshot, in the same order as the gallery.
    pub checked: Vec<bool>,
    /// Unchecked screenshots are marked seen. Otherwise they stay for the next import.
    pub reject_unselected: bool,
}

/// Choose the pulled screenshots to parse. Unchecked shots may be skipped or rejected.
pub fn quest_gallery(cx: &mut App, dark: bool, staged: &[Staged]) -> Receiver<GalleryChoice> {
    let (tx, rx) = channel();
    let tiles: Vec<Tile> = staged
        .iter()
        .map(|item| Tile {
            path: item.path.clone(),
            caption: gallery_caption(&item.name()),
            checked: true,
            thumb: None,
            failed: false,
        })
        .collect();
    open_dialog_with(
        cx,
        dark,
        "Import Quest places",
        980.,
        720.,
        move |focus, _, cx| {
            let view = GalleryView {
                tiles,
                scroll: ScrollHandle::new(),
                lightbox: None,
                focus,
                tx,
            };
            view.load_thumbs(cx);
            view
        },
    );
    rx
}

impl GalleryView {
    fn load_thumbs(&self, cx: &mut Context<Self>) {
        let paths: Vec<PathBuf> = self.tiles.iter().map(|tile| tile.path.clone()).collect();
        cx.spawn(async move |this, cx| {
            // Decode every thumbnail in parallel so the gallery fills while files are read.
            let jobs: Vec<_> = paths
                .into_iter()
                .enumerate()
                .map(|(index, path)| {
                    let job = cx
                        .background_executor()
                        .spawn(async move { load_raster(&path, THUMB_SIDE as u32 * 2) });
                    (index, job)
                })
                .collect();
            for (index, job) in jobs {
                let thumb = job.await;
                let updated = this.update(cx, |this, cx| {
                    this.tiles[index].failed = thumb.is_none();
                    this.tiles[index].thumb = thumb;
                    cx.notify();
                });
                if updated.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    fn check_all(&mut self, checked: bool, cx: &mut Context<Self>) {
        for tile in &mut self.tiles {
            tile.checked = checked;
        }
        cx.notify();
    }

    fn gallery_footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut row = footer().flex_wrap().child(
            Button::new("bs-gallery-cancel")
                .icon(LucideIcon::X)
                .label("Cancel")
                .on_click(|_, window, _| window.remove_window()),
        );
        if self.has_unselected() {
            row = row
                .child(
                    Button::new("bs-gallery-skip")
                        .icon(LucideIcon::SkipForward)
                        .label("Parse selected and skip unselected")
                        .on_click(cx.listener(|this, _, window, _| this.accept(false, window))),
                )
                .child(primary_ok_with(
                    "Parse selected and reject unselected",
                    cx.listener(|this, _, window, _| this.accept(true, window)),
                ));
        } else {
            row = row.child(primary_ok_with(
                "Parse selected",
                cx.listener(|this, _, window, _| this.accept(true, window)),
            ));
        }
        row
    }

    fn has_unselected(&self) -> bool {
        self.tiles.iter().any(|tile| !tile.checked)
    }

    fn accept(&self, reject_unselected: bool, window: &mut Window) {
        let checked = self.tiles.iter().map(|tile| tile.checked).collect();
        finish(
            &self.tx,
            GalleryChoice {
                checked,
                reject_unselected,
            },
            window,
        );
    }

    fn render_tile(&self, index: usize, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let tile = &self.tiles[index];
        let picture = match &tile.thumb {
            Some(thumb) => {
                let (width, height) = thumb.fit(THUMB_SIDE, THUMB_SIDE);
                img(thumb.image.clone())
                    .w(px(width))
                    .h(px(height))
                    .into_any_element()
            }
            None => div()
                .text_color(p.text_secondary)
                .child(if tile.failed { "?" } else { "…" })
                .into_any_element(),
        };
        v_flex()
            .id(("bs-tile", index))
            .w(px(TILE_WIDTH))
            .flex_shrink_0()
            .p(px(8.))
            .gap(px(6.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.border)
            .bg(p.tile_bg)
            .cursor_pointer()
            .tooltip(crate::tooltip::hover(format!(
                "{}\nDouble-click to preview",
                super::ingest::file_name(&tile.path)
            )))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.click_count() == 2 {
                    let paths = this.tiles.iter().map(|tile| tile.path.clone()).collect();
                    lightbox::open(this, |view| &mut view.lightbox, paths, index, window, cx);
                }
            }))
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        Checkbox::new(("bs-tile-check", index))
                            .checked(tile.checked)
                            .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                                this.tiles[index].checked = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(tile.caption.clone()),
                    ),
            )
            .child(
                div()
                    .size(px(THUMB_SIDE))
                    .self_center()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(picture),
            )
    }
}

impl Render for GalleryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::from_dark(Theme::global(cx).is_dark());
        let mut tiles = h_flex().w_full().flex_wrap().items_start().gap_3();
        for index in 0..self.tiles.len() {
            tiles = tiles.child(self.render_tile(index, &p, cx));
        }
        let content = body()
            .child(note(
                "Newer screenshots are first. Leave a check on shots to parse. \
                 Uncheck a shot to skip it until the next import, or reject it permanently. \
                 Double-click a thumbnail to preview fullscreen. \
                 During review: Skip keeps the shot for the next import; Reject marks it seen forever.",
                &p,
            ))
            .child(
                h_flex()
                    .flex_shrink_0()
                    .gap_2()
                    .child(
                        Button::new("bs-gallery-all")
                            .icon(LucideIcon::ListChecks)
                            .label("Select all")
                            .on_click(cx.listener(|this, _, _, cx| this.check_all(true, cx))),
                    )
                    .child(
                        Button::new("bs-gallery-none")
                            .icon(LucideIcon::ListX)
                            .label("Select none")
                            .on_click(cx.listener(|this, _, _, cx| this.check_all(false, cx))),
                    ),
            )
            .child(crate::scroll_pane::vertical(
                "bs-gallery",
                &self.scroll,
                tiles,
            ))
            .child(self.gallery_footer(cx));
        let content = frame("Import Quest places", &self.focus, content, window, cx)
            .children(self.lightbox.clone());
        crate::identity_menu::attach(window, cx, content)
    }
}

// ------------------------------------------------------------------------- review

/// Answer of the review dialog. Closing the window cancels the whole batch.
pub enum Decision {
    Save(ParsedPlace),
    Skip,
    Reject,
}

type Choice = Entity<SelectState<SearchableVec<String>>>;

struct ReviewView {
    title: String,
    db: BeatSaberDb,
    catalog: Catalog,
    path: PathBuf,
    picture: Option<Raster>,
    lightbox: Option<Entity<Lightbox>>,
    loading: bool,
    /// Why the picture was not recognized.
    problem: String,
    warning: String,
    error: String,
    song: Choice,
    mode: Choice,
    difficulty: Choice,
    source: Choice,
    observed: Entity<InputState>,
    place: Entity<InputState>,
    score: Entity<InputState>,
    focus: FocusHandle,
    tx: Sender<Decision>,
    picture_share: f32,
    split_drag: Option<crate::splitter::Drag>,
}

/// Check or fill in by hand the data of one screenshot.
pub fn review(
    cx: &mut App,
    dark: bool,
    db: BeatSaberDb,
    staged: &Staged,
    parsed: Option<ParsedPlace>,
    problem: String,
    screenshot_index: usize,
    screenshot_total: usize,
) -> Receiver<Decision> {
    let (tx, rx) = channel();
    let path = staged.path.clone();
    let title = review_title(screenshot_index, screenshot_total);
    let window_title = title.clone();
    let observed_at = parsed
        .as_ref()
        .map(|parsed| parsed.observed_at.clone())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| staged.observed_at.clone());
    let staged_source = staged.source;
    open_dialog_with(
        cx,
        dark,
        &window_title,
        1080.,
        720.,
        move |focus, window, cx| {
            let catalog = db.official_catalog();
            let songs = catalog
                .iter()
                .map(|(_, title, pack)| format!("{title} — {pack}"))
                .collect();
            let row_of = |found: Option<usize>| found.unwrap_or(0);
            let parsed_song = parsed.as_ref().and_then(|parsed| {
                catalog
                    .iter()
                    .position(|(level_id, ..)| *level_id == parsed.level_id)
            });
            let mode = parsed
                .as_ref()
                .and_then(|parsed| MODES.iter().position(|mode| *mode == parsed.characteristic));
            let source =
                parsed
                    .as_ref()
                    .map_or(staged_source, |parsed| match parsed.source.as_str() {
                        "pc" => "pc",
                        _ => "quest",
                    });
            let names = |items: &[&str]| items.iter().map(ToString::to_string).collect::<Vec<_>>();
            let mut choice = |items: Vec<String>, row: usize, search: bool| -> Choice {
                let state = cx.new(|cx| {
                    let items = SearchableVec::new(items);
                    SelectState::new(items, Some(IndexPath::new(row)), window, cx)
                        .searchable(search)
                });
                cx.observe(&state, |this: &mut ReviewView, _, cx| {
                    this.check_duplicate(cx);
                })
                .detach();
                state
            };
            let song = choice(songs, row_of(parsed_song), true);
            let mode = choice(names(&MODES), row_of(mode), false);
            let difficulty = choice(
                names(&DIFFICULTY_NAMES),
                parsed
                    .as_ref()
                    .map_or(0, |parsed| parsed.difficulty.clamp(0, 4) as usize),
                false,
            );
            let source = choice(names(&["Quest", "PC"]), usize::from(source == "pc"), false);
            let mut field = |text: String| {
                let state = cx.new(|cx| InputState::new(window, cx).default_value(text));
                cx.subscribe(
                    &state,
                    |this: &mut ReviewView, _, event: &InputEvent, cx| {
                        if matches!(event, InputEvent::Change) {
                            this.error.clear();
                            this.check_duplicate(cx);
                        }
                    },
                )
                .detach();
                state
            };
            let observed = field(observed_text(&observed_at));
            let place = field(
                parsed
                    .as_ref()
                    .map_or(1, |parsed| parsed.place.max(1))
                    .to_string(),
            );
            let score = field(
                parsed
                    .as_ref()
                    .map_or(0, |parsed| parsed.score.max(0))
                    .to_string(),
            );
            let review_path = path.clone();
            cx.spawn(async move |this, cx| {
                let picture = cx
                    .background_executor()
                    .spawn(async move { load_raster(&path, 2560) })
                    .await;
                let _ = this.update(cx, |this: &mut ReviewView, cx| {
                    this.picture = picture;
                    this.loading = false;
                    cx.notify();
                });
            })
            .detach();
            let mut view = ReviewView {
                title: title.clone(),
                db,
                catalog,
                path: review_path,
                picture: None,
                lightbox: None,
                loading: true,
                problem,
                warning: String::new(),
                error: String::new(),
                song,
                mode,
                difficulty,
                source,
                observed,
                place,
                score,
                focus,
                tx,
                picture_share: review_picture_share(),
                split_drag: None,
            };
            view.check_duplicate(cx);
            view
        },
    );
    rx
}

fn review_picture_share() -> f32 {
    REVIEW_PICTURE_SHARE
        .lock()
        .map(|share| *share)
        .unwrap_or(0.48)
        .clamp(0.2, 0.8)
}

fn remember_review_picture_share(share: f32) {
    if let Ok(mut saved) = REVIEW_PICTURE_SHARE.lock() {
        *saved = share.clamp(0.2, 0.8);
    }
}

/// Width shared by the screenshot pane and the form, without padding or the handle.
fn review_split_width(window: &Window) -> f32 {
    (f32::from(window.viewport_size().width) - REVIEW_PAD * 2. - crate::splitter::HANDLE_PX).max(1.)
}

/// Fit the screenshot into the pane. A larger pane grows the picture with it.
fn fit_preview(picture: &Raster, max_width: f32, max_height: f32) -> (f32, f32) {
    if picture.width <= 0. || picture.height <= 0. || max_width <= 0. || max_height <= 0. {
        return (0., 0.);
    }
    let scale = (max_width / picture.width).min(max_height / picture.height);
    (picture.width * scale, picture.height * scale)
}

/// Review window title with the current screenshot position in the batch.
pub fn review_title(screenshot_index: usize, screenshot_total: usize) -> String {
    if screenshot_index == 0 || screenshot_total == 0 {
        "Review leaderboard screenshot".into()
    } else {
        format!("Review leaderboard screenshot {screenshot_index}/{screenshot_total}")
    }
}

/// Warning about a place that is already saved.
pub fn duplicate_warning(
    db: &BeatSaberDb,
    level_id: &str,
    characteristic: &str,
    difficulty: i32,
    place: i64,
    score: i64,
) -> String {
    db.find_duplicate_place(level_id, characteristic, difficulty, place, score)
        .map(|saved| {
            format!(
                "Duplicate warning: this chart already has place #{} with score {} (saved {}, source {}). Saving will add another history row.",
                group_digits(saved.place),
                group_digits(saved.score),
                format_observed_at(&saved.observed_at),
                saved.source
            )
        })
        .unwrap_or_default()
}

/// `2026-12-24T21:05:09+05:00` as `24.12.2026 21:05:09`.
fn observed_text(iso: &str) -> String {
    match (iso.get(..4), iso.get(5..7), iso.get(8..10), iso.get(11..19)) {
        (Some(year), Some(month), Some(day), Some(time)) => format!("{day}.{month}.{year} {time}"),
        _ => String::new(),
    }
}

/// The reverse of [`observed_text`], with the local UTC offset. Seconds may be left out.
fn observed_iso(text: &str) -> Option<String> {
    let parts: Vec<u16> = text
        .split(|ch: char| !ch.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .map(|part| part.parse().ok())
        .collect::<Option<_>>()?;
    let (day, month, year, hour, minute, second) = match parts[..] {
        [day, month, year, hour, minute] => (day, month, year, hour, minute, 0),
        [day, month, year, hour, minute, second] => (day, month, year, hour, minute, second),
        _ => return None,
    };
    let valid = (1..=12).contains(&month)
        && (1970..=9999).contains(&year)
        && day >= 1
        && u32::from(day) <= crate::soft_calendar::days_in_month(i32::from(year), u32::from(month))
        && hour < 24
        && minute < 60
        && second < 60;
    valid
        .then(|| crate::vscode_actions::editors::iso_text((year, month, day, hour, minute, second)))
}

impl ReviewView {
    fn row(choice: &Choice, cx: &App) -> usize {
        choice
            .read(cx)
            .selected_index(cx)
            .map_or(0, |index| index.row)
    }

    fn number(field: &Entity<InputState>, cx: &App) -> i64 {
        parse_int_like(field.read(cx).value().as_ref())
    }

    fn check_duplicate(&mut self, cx: &mut Context<Self>) {
        self.warning = match self.catalog.get(Self::row(&self.song, cx)) {
            Some((level_id, ..)) => duplicate_warning(
                &self.db,
                level_id,
                MODES[Self::row(&self.mode, cx).min(MODES.len() - 1)],
                Self::row(&self.difficulty, cx) as i32,
                Self::number(&self.place, cx),
                Self::number(&self.score, cx),
            ),
            None => String::new(),
        };
        cx.notify();
    }

    fn drag_split(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.split_drag else {
            return;
        };
        let Some(x) = crate::splitter::move_x(event) else {
            self.end_split(cx);
            return;
        };
        let available = review_split_width(window);
        let next = crate::splitter::clamp_size(
            drag.start_size + (x - drag.start),
            REVIEW_PICTURE_MIN,
            available - REVIEW_FORM_MIN,
        );
        self.picture_share = (next / available.max(1.)).clamp(0.2, 0.8);
        remember_review_picture_share(self.picture_share);
        cx.notify();
    }

    fn end_split(&mut self, cx: &mut Context<Self>) {
        if self.split_drag.take().is_some() {
            cx.notify();
        }
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let place = Self::number(&self.place, cx);
        let observed = observed_iso(self.observed.read(cx).value().as_ref());
        let song = self.catalog.get(Self::row(&self.song, cx)).cloned();
        let (Some((level_id, song_title, pack)), Some(observed_at), true) =
            (song, observed.clone(), place > 0)
        else {
            self.error = if place <= 0 {
                "Place must be 1 or more.".into()
            } else if observed.is_none() {
                "Observed must be a date and time like 24.12.2026 21:05:00.".into()
            } else {
                "Select a song.".into()
            };
            cx.notify();
            return;
        };
        let parsed = ParsedPlace {
            level_id,
            song_title,
            pack,
            characteristic: MODES[Self::row(&self.mode, cx).min(MODES.len() - 1)].into(),
            difficulty: Self::row(&self.difficulty, cx) as i32,
            source: if Self::row(&self.source, cx) == 1 {
                "pc".into()
            } else {
                "quest".into()
            },
            place,
            score: Self::number(&self.score, cx),
            observed_at,
            confident: true,
            parse_mode: "manual",
        };
        finish(&self.tx, Decision::Save(parsed), window);
    }
}

fn form_row(label: &'static str, field: impl IntoElement, p: &Palette) -> impl IntoElement {
    h_flex()
        .w_full()
        .gap_3()
        .child(
            div()
                .w(px(130.))
                .flex_shrink_0()
                .text_sm()
                .text_color(p.text)
                .child(label),
        )
        .child(div().flex_1().min_w_0().child(field))
}

impl Render for ReviewView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::from_dark(Theme::global(cx).is_dark());
        let fill = crate::field_chrome::field_fill(cx);
        let available = review_split_width(window);
        let picture_w = crate::splitter::clamp_size(
            self.picture_share * available,
            REVIEW_PICTURE_MIN,
            available - REVIEW_FORM_MIN,
        );
        let picture_h = (f32::from(window.viewport_size().height)
            - crate::caption_chrome::CAPTION_ROW_PX
            - REVIEW_PAD * 2.)
            .max(120.);
        let picture = match &self.picture {
            Some(picture) => {
                let (width, height) = fit_preview(picture, picture_w, picture_h);
                img(picture.image.clone())
                    .w(px(width))
                    .h(px(height))
                    .into_any_element()
            }
            None => note(
                if self.loading {
                    "Loading…"
                } else {
                    "Could not load screenshot."
                },
                &p,
            )
            .into_any_element(),
        };
        let can_preview = self.picture.is_some();
        let caution = |text: &str| {
            div()
                .flex_shrink_0()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(RANK_CAUTION))
                .child(text.to_string())
        };
        let select = |state: &Choice| Select::new(state).bg(fill).w_full();
        let form = v_flex()
            .flex_1()
            .min_w(px(REVIEW_FORM_MIN))
            .h_full()
            .gap_3()
            .child(note(
                "Confirm the song, mode, difficulty, leaderboard place, and the score shown on the screenshot.",
                &p,
            ))
            .when(!self.problem.is_empty(), |el| el.child(caution(&self.problem)))
            .when(!self.warning.is_empty(), |el| el.child(caution(&self.warning)))
            .child(form_row(
                "Song",
                select(&self.song)
                    .search_placeholder("Search song or pack…")
                    .menu_max_h(px(360.)),
                &p,
            ))
            .child(form_row("Mode", select(&self.mode), &p))
            .child(form_row("Difficulty", select(&self.difficulty), &p))
            .child(form_row("Source", select(&self.source), &p))
            .child(form_row("Observed", Input::new(&self.observed).bg(fill), &p))
            .child(form_row("Place", Input::new(&self.place).bg(fill), &p))
            .child(form_row(
                "Leaderboard score",
                Input::new(&self.score).bg(fill),
                &p,
            ))
            .when(!self.error.is_empty(), |el| {
                el.child(
                    div()
                        .text_sm()
                        .text_color(rgb(RANK_DANGER))
                        .child(self.error.clone()),
                )
            })
            .child(div().flex_1())
            .child(
                footer()
                    .child(
                        Button::new("bs-review-cancel")
                            .icon(LucideIcon::X)
                            .label("Cancel batch")
                            .on_click(|_, window, _| window.remove_window()),
                    )
                    .child(
                        Button::new("bs-review-skip")
                            .icon(LucideIcon::SkipForward)
                            .label("Skip screenshot")
                            .on_click(cx.listener(|this, _, window, _| {
                                finish(&this.tx, Decision::Skip, window);
                            })),
                    )
                    .child(
                        Button::new("bs-review-reject")
                            .danger()
                            .icon(LucideIcon::Ban)
                            .label("Reject screenshot")
                            .on_click(cx.listener(|this, _, window, _| {
                                finish(&this.tx, Decision::Reject, window);
                            })),
                    )
                    .child(
                        Button::new("bs-review-save")
                            .primary()
                            .icon(LucideIcon::Save)
                            .label("Save")
                            .on_click(cx.listener(|this, _, window, cx| this.save(window, cx))),
                    ),
            );
        let accent = p.accent;
        let picture_start = picture_w;
        let content = h_flex()
            .id("bs-review-panes")
            .flex_1()
            .min_h_0()
            .items_stretch()
            .p_3()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_split(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.end_split(cx);
                }),
            )
            .child(
                div()
                    .id("bs-review-picture")
                    .w(px(picture_w))
                    .flex_shrink_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(can_preview, |el| {
                        el.cursor_pointer()
                            .tooltip(crate::tooltip::hover("Double-click to preview"))
                            .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                                if event.click_count() == 2 {
                                    lightbox::open(
                                        this,
                                        |view| &mut view.lightbox,
                                        vec![this.path.clone()],
                                        0,
                                        window,
                                        cx,
                                    );
                                }
                            }))
                    })
                    .child(picture),
            )
            .child(crate::splitter::handle(
                "bs-review-split",
                accent,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    crate::splitter::begin(
                        &mut this.split_drag,
                        0,
                        0,
                        picture_start,
                        crate::splitter::down_x(event),
                    );
                    cx.notify();
                }),
            ))
            .child(form);
        let content =
            frame(&self.title, &self.focus, content, window, cx).children(self.lightbox.clone());
        crate::identity_menu::attach(window, cx, content)
    }
}

// ------------------------------------------------------------------------ results

struct ResultView {
    title: &'static str,
    rows: Vec<ResultRow>,
    scroll: ScrollHandle,
    focus: FocusHandle,
}

/// Table with the outcome of every screenshot.
pub fn place_results(cx: &mut App, dark: bool, title: &'static str, rows: Vec<ResultRow>) {
    open_dialog_with(cx, dark, title, 1100., 520., move |focus, _, _| {
        ResultView {
            title,
            rows,
            scroll: ScrollHandle::new(),
            focus,
        }
    });
}

impl Render for ResultView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        const COLUMNS: [Column; 10] = [
            fixed("Status", 84.),
            grow("Song", 150.),
            fixed("Pack", 140.),
            fixed("Chart", 90.),
            fixed("Place", 74.),
            fixed("Score", 84.),
            fixed("Source", 64.),
            fixed("Parse", 64.),
            fixed("Observed", 122.),
            grow("File", 150.),
        ];
        let p = Palette::from_dark(Theme::global(cx).is_dark());
        let rows: Vec<Vec<Cell>> = self
            .rows
            .iter()
            .map(|row| {
                let status: Hsla = match row.status {
                    "Imported" => rgb(NEW_CLEAR_BADGE).into(),
                    "Skipped" => rgb(RANK_CAUTION).into(),
                    "Rejected" | "Cancelled" => rgb(RANK_DANGER).into(),
                    _ => p.text_secondary,
                };
                let mut cells = vec![Cell::new(row.status, status)];
                cells.extend(row.cells.iter().enumerate().map(|(index, text)| {
                    let muted = matches!(index, 1 | 6 | 7 | 8);
                    let text = if index == 7 && !text.is_empty() {
                        format_observed_at(text)
                    } else {
                        text.clone()
                    };
                    Cell::new(text, if muted { p.text_secondary } else { p.text })
                }));
                cells
            })
            .collect();
        let content = body()
            .child(note(super::places::result_summary(&self.rows), &p))
            .child(table(
                "bs-results",
                &COLUMNS,
                &rows,
                None,
                None,
                &self.scroll,
                &p,
                window,
            ))
            .child(footer().child(close_button("bs-results-close")));
        let content = frame(self.title, &self.focus, content, window, cx);
        crate::identity_menu::attach(window, cx, content)
    }
}

#[cfg(test)]
mod tests {
    use super::{observed_iso, observed_text, review_title};

    #[test]
    fn review_title_shows_batch_position() {
        assert_eq!(review_title(3, 12), "Review leaderboard screenshot 3/12");
        assert_eq!(review_title(1, 1), "Review leaderboard screenshot 1/1");
        assert_eq!(review_title(0, 4), "Review leaderboard screenshot");
    }

    #[test]
    fn date_field_reads_its_own_text() {
        let iso = observed_iso("24.12.2026 21:05:09").unwrap();
        assert!(iso.starts_with("2026-12-24T21:05:09"));
        assert_eq!(observed_text(&iso), "24.12.2026 21:05:09");
        assert!(observed_iso("24.12.2026 21:05").is_some());
        for wrong in [
            "",
            "31.02.2026 10:00:00",
            "24.12.2026",
            "24.12.2026 25:00:00",
        ] {
            assert!(observed_iso(wrong).is_none(), "{wrong}");
        }
    }
}
