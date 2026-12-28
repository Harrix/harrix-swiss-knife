//! Exercises tab: tables of exercises and of their types.

use gpui_kit::assets::IconName as LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenu};

use super::db::ExerciseType;
use super::sets::plain_icon;
use super::*;
use crate::app_menu::view_item;
use crate::dialog_parts::{open_question, YES_NO};
use crate::finance::grid::{self, Col};

const ROW_H: f32 = 72.;
const ICON: f32 = 64.;
const EXERCISE_COLS: [Col; 6] = [
    grid::fixed("", 64.),
    grid::share_from("Exercise", 2., 110.),
    grid::fixed("Unit", 60.),
    grid::fixed("Type Required", 96.),
    grid::fixed("Calories per Unit", 106.),
    grid::share_from("Local", 1.6, 90.),
];
const TYPE_COLS: [Col; 5] = [
    grid::fixed("", 64.),
    grid::share_from("Exercise", 2., 110.),
    grid::share_from("Exercise Type", 1.4, 90.),
    grid::fixed("Calories Modifier", 110.),
    grid::share_from("Local", 1.4, 80.),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Table {
    Exercises,
    Types,
}

/// Rows of one table: numbers of catalog items in the order of the sort.
struct TableState {
    order: Vec<usize>,
    sort: Option<(usize, bool)>,
    selected: Option<i64>,
    list: ListState,
}

impl TableState {
    fn new() -> Self {
        Self {
            order: Vec::new(),
            sort: None,
            selected: None,
            list: ListState::new(0, ListAlignment::Top, px(480.))
                .with_uniform_item_height(px(ROW_H)),
        }
    }

    /// Put the rows in order; numbers are compared as numbers.
    fn fill(&mut self, cells: &[Vec<String>]) {
        self.order = (0..cells.len()).collect();
        if let Some((column, down)) = self.sort {
            let key = |index: usize| cells[index][column].to_lowercase();
            self.order.sort_by(|a, b| {
                let (a, b) = (key(*a), key(*b));
                let order = match (a.parse::<f64>(), b.parse::<f64>()) {
                    (Ok(a), Ok(b)) => a.total_cmp(&b),
                    _ => a.cmp(&b),
                };
                if down {
                    order.reverse()
                } else {
                    order
                }
            });
        }
        if self.list.item_count() != cells.len() {
            let top = self.list.logical_scroll_top();
            self.list.reset_with_uniform_height(cells.len(), px(ROW_H));
            if top.item_ix < cells.len() {
                self.list.scroll_to(top);
            }
        }
    }
}

pub(super) struct CatalogState {
    exercises: TableState,
    types: TableState,
    /// The table that was clicked last, for the menu and the clipboard.
    active: Option<Table>,
}

impl CatalogState {
    pub fn new() -> Self {
        Self {
            exercises: TableState::new(),
            types: TableState::new(),
            active: None,
        }
    }

    fn table(&self, table: Table) -> &TableState {
        match table {
            Table::Exercises => &self.exercises,
            Table::Types => &self.types,
        }
    }

    fn table_mut(&mut self, table: Table) -> &mut TableState {
        match table {
            Table::Exercises => &mut self.exercises,
            Table::Types => &mut self.types,
        }
    }
}

fn exercise_cells(row: &Exercise) -> Vec<String> {
    vec![
        row.id.to_string(),
        row.name.clone(),
        row.unit.clone(),
        if row.is_type_required { "Yes" } else { "No" }.into(),
        format!("{:.1}", row.calories_per_unit),
        row.name_local.clone(),
    ]
}

fn type_cells(row: &ExerciseType) -> Vec<String> {
    vec![
        row.id.to_string(),
        row.exercise_name.clone(),
        row.name.clone(),
        format!("{:.1}", row.calories_modifier),
        row.name_local.clone(),
    ]
}

impl FitnessView {
    fn table_cells(&self, table: Table) -> Vec<Vec<String>> {
        match table {
            Table::Exercises => self.catalog.exercises.iter().map(exercise_cells).collect(),
            Table::Types => self.catalog.types.iter().map(type_cells).collect(),
        }
    }

    pub(super) fn sync_catalog_rows(&mut self) {
        for table in [Table::Exercises, Table::Types] {
            let cells = self.table_cells(table);
            self.exercises_view.table_mut(table).fill(&cells);
        }
    }

    /// Names in the order of the table of exercises.
    pub(super) fn catalog_names(&self) -> Vec<String> {
        self.exercises_view
            .exercises
            .order
            .iter()
            .filter_map(|index| self.catalog.exercises.get(*index))
            .map(|row| row.name.clone())
            .collect()
    }

    pub(super) fn selected_catalog_text(&self) -> String {
        let Some(table) = self.exercises_view.active else {
            return String::new();
        };
        let selected = self.exercises_view.table(table).selected;
        self.table_cells(table)
            .into_iter()
            .find(|cells| cells[0].parse().ok() == selected)
            .map(|cells| cells[1..].join("\t"))
            .unwrap_or_default()
    }

    pub(super) fn catalog_exercise(&self) -> Option<&Exercise> {
        let id = self.exercises_view.exercises.selected?;
        self.catalog.exercises.iter().find(|row| row.id == id)
    }

    fn catalog_type(&self) -> Option<&ExerciseType> {
        let id = self.exercises_view.types.selected?;
        self.catalog.types.iter().find(|row| row.id == id)
    }

    /// Exercise of a row in either table.
    fn exercise_of_row(&self, table: Table, id: i64) -> Option<&Exercise> {
        let id = match table {
            Table::Exercises => id,
            Table::Types => {
                self.catalog
                    .types
                    .iter()
                    .find(|row| row.id == id)?
                    .exercise_id
            }
        };
        self.catalog.exercises.iter().find(|row| row.id == id)
    }

    fn sort_catalog(&mut self, table: Table, column: usize, cx: &mut Context<Self>) {
        if column == 0 {
            return;
        }
        let state = self.exercises_view.table_mut(table);
        state.sort = match state.sort {
            Some((current, false)) if current == column => Some((column, true)),
            Some((current, true)) if current == column => None,
            _ => Some((column, false)),
        };
        state.list.scroll_to(ListOffset::default());
        self.sync_catalog_rows();
        cx.notify();
    }

    fn pick_row(&mut self, table: Table, id: i64, cx: &mut Context<Self>) {
        self.exercises_view.active = Some(table);
        self.exercises_view.table_mut(table).selected = Some(id);
        cx.notify();
    }

    fn catalog_ids(&self, table: Table) -> Vec<i64> {
        let state = self.exercises_view.table(table);
        state
            .order
            .iter()
            .filter_map(|index| match table {
                Table::Exercises => self.catalog.exercises.get(*index).map(|row| row.id),
                Table::Types => self.catalog.types.get(*index).map(|row| row.id),
            })
            .collect()
    }

    pub(super) fn move_catalog_selection(&mut self, delta: i32, cx: &mut Context<Self>) {
        let table = self.exercises_view.active.unwrap_or(Table::Exercises);
        let ids = self.catalog_ids(table);
        let current = self
            .exercises_view
            .table(table)
            .selected
            .and_then(|id| ids.iter().position(|item| *item == id));
        let Some(next) = crate::keyboard_nav::list_step(current, delta, ids.len()) else {
            return;
        };
        self.pick_row(table, ids[next], cx);
        self.exercises_view
            .table(table)
            .list
            .scroll_to_reveal_item(next);
    }

    pub(super) fn open_catalog_selection(&mut self, cx: &mut Context<Self>) {
        let table = self.exercises_view.active.unwrap_or(Table::Exercises);
        if let Some(id) = self.exercises_view.table(table).selected {
            self.edit_catalog_row(table, id, cx);
        } else {
            self.move_catalog_selection(1, cx);
        }
    }

    fn show_exercise(&mut self, name: &str, cx: &mut Context<Self>) {
        let id = self.exercise(name).map(|row| row.id);
        let table = &mut self.exercises_view.exercises;
        table.selected = id;
        let place = table
            .order
            .iter()
            .position(|index| self.catalog.exercises.get(*index).map(|row| row.id) == id);
        if let Some(place) = place {
            table.list.scroll_to_reveal_item(place);
        }
        cx.notify();
    }

    // Exercises

    pub(super) fn add_exercise(&mut self, media: Option<PathBuf>, cx: &mut Context<Self>) {
        let view = cx.entity();
        let request = exercise_dialog::Request {
            existing: None,
            media,
            root: self.project_root.clone(),
            img_dir: self.img_dir.clone(),
            taken: self.taken_names(None),
        };
        exercise_dialog::open(cx, self.dark, request, move |cx, draft| {
            view.update(cx, |this, cx| {
                this.save_exercise(None, draft, cx);
            });
        });
    }

    fn taken_names(&self, except: Option<i64>) -> Vec<(String, String)> {
        self.catalog
            .exercises
            .iter()
            .filter(|row| Some(row.id) != except)
            .map(|row| (row.name.clone(), row.name_local.clone()))
            .collect()
    }

    fn edit_exercise(&mut self, id: i64, media: Option<PathBuf>, cx: &mut Context<Self>) {
        let row = self.catalog.exercises.iter().find(|row| row.id == id);
        let Some(row) = row.cloned() else {
            return;
        };
        let view = cx.entity();
        let request = exercise_dialog::Request {
            taken: self.taken_names(Some(id)),
            existing: Some(row.clone()),
            media,
            root: self.project_root.clone(),
            img_dir: self.img_dir.clone(),
        };
        exercise_dialog::open(cx, self.dark, request, move |cx, draft| {
            view.update(cx, |this, cx| {
                this.save_exercise(Some(row.clone()), draft, cx);
            });
        });
    }

    fn save_exercise(
        &mut self,
        old: Option<Exercise>,
        draft: exercise_dialog::ExerciseDraft,
        cx: &mut Context<Self>,
    ) {
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let name = draft.name.clone();
        let saved = match &old {
            Some(old) => db.update_exercise(
                old.id,
                &name,
                &draft.name_local,
                &draft.unit,
                draft.type_required,
                draft.calories_per_unit,
                old.is_favorite,
            ),
            None => db.in_transaction(|| {
                db.add_exercise_full(
                    &name,
                    &draft.name_local,
                    &draft.unit,
                    draft.type_required,
                    draft.calories_per_unit,
                    false,
                )?;
                if draft.dumbbells {
                    if let Some(id) = db.exercise_id_by_name(&name)? {
                        db.add_dumbbell_types_for(id)?;
                    }
                }
                Ok(())
            }),
        };
        if let Err(err) = saved {
            return self.database_error("Failed to save exercise", &err, cx);
        }
        if let Some(old) = old.filter(|old| old.name != name) {
            if let Err(err) = images::rename_media(&self.img_dir, &old.name, &name) {
                self.message("Error", &format!("Could not rename media: {err}"), cx);
            }
            self.forget_pictures(&old.name);
            self.forget_pictures(&name);
        }
        if let Some(media) = draft.media {
            self.save_media(media, name.clone(), cx);
        }
        self.status = format!("Saved exercise '{name}'");
        self.reload_catalog(cx);
        self.after_sets_change(cx);
        self.reload_workouts(cx);
        self.show_exercise(&name, cx);
    }

    /// Convert dropped media in the background.
    fn save_media(&mut self, media: PathBuf, name: String, cx: &mut Context<Self>) {
        let limit = |key: &str, default: u32| {
            app_setting(&self.project_root, key)
                .and_then(|value| value.as_u64())
                .map_or(default, |value| value as u32)
        };
        let sizes = images::MediaSizes {
            high: limit("fitness_image_high_max_size", 1920),
            small: limit("fitness_image_max_size", 330),
            icon: limit("fitness_image_min_max_size", 96),
            still: limit("fitness_image_static_max_size", 512),
        };
        let (cancel, toast) = crate::toast::begin_http(cx, "Saving exercise media…");
        let (folder, root) = (self.img_dir.clone(), self.project_root.clone());
        let saved_name = name.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { images::save_media(&media, &name, &folder, &root, sizes) })
                .await;
            let _ = this.update(cx, |this, cx| {
                crate::toast::finish_http(cx, toast, &cancel);
                if let Err(err) = result {
                    let text = format!("Could not save media for '{saved_name}':\n{err:#}");
                    this.message("Error", &text, cx);
                }
                this.forget_pictures(&saved_name);
                cx.notify();
            });
        })
        .detach();
    }

    fn delete_exercise(&mut self, id: i64, cx: &mut Context<Self>) {
        let row = self.catalog.exercises.iter().find(|row| row.id == id);
        let (Some(row), Some(db)) = (row, self.db.as_ref()) else {
            return;
        };
        let name = row.name.clone();
        let count = db.sets_of_exercise(id).unwrap_or(0);
        self.confirm_delete("exercise", &name.clone(), count, cx, move |this, cx| {
            let deleted = this.db.as_ref().map(|db| db.delete_exercise(id));
            if let Some(Err(err)) = deleted {
                return this.database_error("Failed to delete exercise", &err, cx);
            }
            images::delete_media(&this.img_dir, &name);
            this.forget_pictures(&name);
        });
    }

    fn delete_type(&mut self, id: i64, cx: &mut Context<Self>) {
        let row = self.catalog.types.iter().find(|row| row.id == id);
        let (Some(row), Some(db)) = (row, self.db.as_ref()) else {
            return;
        };
        let count = db.sets_of_type(id).unwrap_or(0);
        let name = row.name.clone();
        self.confirm_delete("exercise type", &name, count, cx, move |this, cx| {
            let deleted = this.db.as_ref().map(|db| db.delete_type(id));
            if let Some(Err(err)) = deleted {
                this.database_error("Failed to delete exercise type", &err, cx);
            }
        });
    }

    /// Sets that belong to the record are deleted too, so ask when there are any.
    fn confirm_delete(
        &mut self,
        subject: &str,
        name: &str,
        count: i64,
        cx: &mut Context<Self>,
        delete: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let delete = move |this: &mut Self, cx: &mut Context<Self>| {
            delete(this, cx);
            this.reload_catalog(cx);
            this.after_sets_change(cx);
            this.reload_workouts(cx);
        };
        if count == 0 {
            return delete(self, cx);
        }
        let text = format!(
            "\"{name}\" has {count} completed exercise record(s) in the process table.\n\nDelete this {subject} and the related record(s)?"
        );
        let view = cx.entity();
        open_question(
            cx,
            self.dark,
            "Confirm Deletion",
            &text,
            YES_NO,
            move |cx, yes| {
                if yes {
                    view.update(cx, delete);
                }
            },
        );
    }

    fn delete_catalog_row(&mut self, table: Table, cx: &mut Context<Self>) {
        match (table, self.exercises_view.table(table).selected) {
            (_, None) => self.message("Error", "Select a record to delete", cx),
            (Table::Exercises, Some(id)) => self.delete_exercise(id, cx),
            (Table::Types, Some(id)) => self.delete_type(id, cx),
        }
    }

    // Types

    pub(super) fn add_type(&mut self, cx: &mut Context<Self>) {
        let exercise = self
            .catalog_type()
            .filter(|_| self.exercises_view.active == Some(Table::Types))
            .map(|row| row.exercise_name.clone())
            .or_else(|| self.catalog_exercise().map(|row| row.name.clone()))
            .or_else(|| self.selected_exercise.clone());
        let view = cx.entity();
        forms::edit_type(
            cx,
            self.dark,
            self.project_root.clone(),
            &self.catalog,
            exercise.as_deref(),
            None,
            move |cx, draft| {
                view.update(cx, |this, cx| {
                    let id = this.exercise(&draft.exercise).map(|row| row.id);
                    let (Some(id), Some(db)) = (id, this.db.as_ref()) else {
                        return;
                    };
                    let saved = db.add_type_spec(id, &draft.name, draft.modifier, &draft.local);
                    if let Err(err) = saved {
                        return this.database_error("Failed to add exercise type", &err, cx);
                    }
                    this.status = format!("Added type '{}'", draft.name);
                    this.reload_catalog(cx);
                });
            },
        );
    }

    fn edit_type(&mut self, id: i64, cx: &mut Context<Self>) {
        let row = self.catalog.types.iter().find(|row| row.id == id);
        let Some(row) = row.cloned() else {
            return;
        };
        let view = cx.entity();
        forms::edit_type(
            cx,
            self.dark,
            self.project_root.clone(),
            &self.catalog,
            None,
            Some(&row),
            move |cx, draft| {
                view.update(cx, |this, cx| {
                    let Some(db) = this.db.as_ref() else {
                        return;
                    };
                    let saved = db.update_type(id, &draft.name, draft.modifier, &draft.local);
                    if let Err(err) = saved {
                        return this.database_error("Failed to save exercise type", &err, cx);
                    }
                    this.reload_catalog(cx);
                    this.after_sets_change(cx);
                });
            },
        );
    }

    fn edit_catalog_row(&mut self, table: Table, id: i64, cx: &mut Context<Self>) {
        match table {
            Table::Exercises => self.edit_exercise(id, None, cx),
            Table::Types => self.edit_type(id, cx),
        }
    }

    fn export_catalog(&mut self, table: Table, xlsx: bool, cx: &mut Context<Self>) {
        let (name, cols) = table_info(table);
        let mut headers: Vec<&str> = cols.iter().map(Col::title).collect();
        headers[0] = "ID";
        let cells = self.table_cells(table);
        let order = &self.exercises_view.table(table).order;
        let rows = order.iter().map(|index| cells[*index].clone()).collect();
        self.export_rows(name, &headers, rows, xlsx, cx);
    }

    // Rendering

    pub(super) fn render_exercises(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let exercises = self
            .render_catalog(Table::Exercises, "Exercises", p, cx)
            .into_any_element();
        let types = self
            .render_catalog(Table::Types, "Exercise types", p, cx)
            .into_any_element();
        self.panes(
            "fit-catalog-panes",
            Page::Exercises,
            exercises,
            types,
            p,
            cx,
        )
    }

    fn render_catalog(
        &self,
        table: Table,
        title: &'static str,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let state = self.exercises_view.table(table);
        let (entity, palette) = (cx.entity().downgrade(), *p);
        let body = list(state.list.clone(), move |index, _, cx| {
            entity
                .update(cx, |this, cx| this.catalog_row(table, index, &palette, cx))
                .unwrap_or_else(|_| div().into_any_element())
        })
        .size_full();
        let (id, cols) = table_info(table);
        let header = grid::line()
            .pr(px(20.))
            .flex_shrink_0()
            .rounded_none()
            .border_b_1()
            .border_color(p.border)
            .children(cols.iter().enumerate().map(|(column, col)| {
                let arrow = match state.sort {
                    Some((current, down)) if current == column => {
                        if down {
                            " ▼"
                        } else {
                            " ▲"
                        }
                    }
                    _ => "",
                };
                grid::text(col, format!("{}{arrow}", col.title()), p.text_secondary)
                    .id(SharedString::from(format!("fit-head-{id}-{column}")))
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.sort_catalog(table, column, cx);
                    }))
            }));
        let accent = p.accent;
        let add = match table {
            Table::Exercises => Button::new("fit-catalog-add-exercise")
                .primary()
                .icon(LucideIcon::Plus)
                .label("Add exercise")
                .on_click(cx.listener(|this, _, _, cx| this.add_exercise(None, cx))),
            Table::Types => Button::new("fit-catalog-add-type")
                .primary()
                .icon(LucideIcon::Plus)
                .label("Add type")
                .on_click(cx.listener(|this, _, _, cx| this.add_type(cx))),
        };
        let count = state.order.len();
        v_flex()
            .id(id)
            .size_full()
            .gap_2()
            .when(table == Table::Exercises, |el| {
                // Media dropped past the rows makes a new exercise.
                el.border_1()
                    .border_color(transparent_black())
                    .drag_over::<ExternalPaths>(move |style, _, _, _| style.border_color(accent))
                    .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                        this.add_exercise(paths.paths().first().cloned(), cx);
                    }))
            })
            .child(
                h_flex()
                    .w_full()
                    .flex_shrink_0()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(format!("{title} ({count})")),
                    )
                    .child(add),
            )
            .child(header)
            .child(crate::table_list::frame(
                match table {
                    Table::Exercises => "fit-catalog-exercises",
                    Table::Types => "fit-catalog-types",
                },
                &state.list,
                body,
            ))
    }

    fn catalog_row(
        &self,
        table: Table,
        place: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let state = self.exercises_view.table(table);
        let index = state.order.get(place).copied().unwrap_or(usize::MAX);
        let (_, cols) = table_info(table);
        let (id, name, mut cells) = match table {
            Table::Exercises => match self.catalog.exercises.get(index) {
                Some(row) => (row.id, row.name.clone(), exercise_cells(row)),
                None => return div().into_any_element(),
            },
            Table::Types => match self.catalog.types.get(index) {
                Some(row) => (row.id, row.exercise_name.clone(), type_cells(row)),
                None => return div().into_any_element(),
            },
        };
        cells[1] = self.marked_name(&name, table == Table::Exercises);
        let selected = state.selected == Some(id);
        let accent = p.accent;
        let lightbox_name = name.clone();
        let picture = div()
            .id(("fit-catalog-picture", place))
            .child(self.thumb(&name, false, ICON))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.click_count() == 2 {
                    cx.stop_propagation();
                    this.open_lightbox(&lightbox_name, window, cx);
                }
            }));
        let required = self.exercise(&name).is_some_and(|row| row.is_type_required);
        let texts = cols.iter().zip(cells).enumerate().skip(1);
        let texts = texts.map(|(column, (col, value))| {
            if table == Table::Exercises && column == 3 {
                let mark = required.then(|| plain_icon(LucideIcon::Check, 18., p.accent));
                return grid::cell(col).children(mark);
            }
            grid::text(col, value, p.text)
        });
        let view = cx.entity();
        let key = match table {
            Table::Exercises => "fit-catalog-exercise",
            Table::Types => "fit-catalog-type",
        };
        let row = grid::row(selected, p)
            .id((key, place))
            .h(px(ROW_H))
            .rounded_none()
            .when(!selected, |el| el.bg(grid::band(place % 2 == 1, self.dark)))
            .when(table == Table::Exercises, |el| {
                el.drag_over::<ExternalPaths>(move |style, _, _, _| style.border_color(accent))
                    .on_drop(cx.listener(move |this, paths: &ExternalPaths, _, cx| {
                        cx.stop_propagation();
                        this.edit_exercise(id, paths.paths().first().cloned(), cx);
                    }))
            })
            .child(grid::cell(&cols[0]).child(picture))
            .children(texts)
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                window.blur(cx);
                this.pick_row(table, id, cx);
                if event.click_count() == 2 {
                    this.edit_catalog_row(table, id, cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| this.pick_row(table, id, cx)),
            )
            .context_menu(move |menu, _, cx| row_menu(menu, table, id, &view, cx));
        div().w_full().pr(px(12.)).child(row).into_any_element()
    }
}

fn table_info(table: Table) -> (&'static str, &'static [Col]) {
    match table {
        Table::Exercises => ("exercises", &EXERCISE_COLS),
        Table::Types => ("types", &TYPE_COLS),
    }
}

fn row_menu(
    menu: PopupMenu,
    table: Table,
    id: i64,
    view: &Entity<FitnessView>,
    cx: &App,
) -> PopupMenu {
    let row = view.read(cx).exercise_of_row(table, id);
    let name = row.map(|row| row.name.clone()).unwrap_or_default();
    let menu = sets::exercise_menu(menu, &name, table == Table::Exercises, view, cx).separator();
    let exercises = table == Table::Exercises;
    let menu = menu
        .item(view_item(
            if exercises {
                "Add exercise"
            } else {
                "Add exercise type"
            },
            LucideIcon::Plus,
            view.clone(),
            move |this: &mut FitnessView, _, cx| {
                if exercises {
                    this.add_exercise(None, cx);
                } else {
                    this.add_type(cx);
                }
            },
        ))
        .item(view_item(
            "Edit",
            LucideIcon::Pencil,
            view.clone(),
            move |this: &mut FitnessView, _, cx| this.edit_catalog_row(table, id, cx),
        ))
        .item(view_item(
            "Refresh",
            LucideIcon::RefreshCw,
            view.clone(),
            |this: &mut FitnessView, _, cx| this.reload_catalog(cx),
        ));
    let export = |label: &'static str, icon, xlsx: bool| {
        view_item(
            label,
            icon,
            view.clone(),
            move |this: &mut FitnessView, _, cx| this.export_catalog(table, xlsx, cx),
        )
    };
    menu.item(export("Export to CSV", LucideIcon::Download, false))
        .item(export("Export to Excel", LucideIcon::FileSpreadsheet, true))
        .when(exercises, |menu| {
            menu.item(view_item(
                "Add dumbbell weight types",
                LucideIcon::Dumbbell,
                view.clone(),
                |this: &mut FitnessView, _, cx| this.add_dumbbell_weights_to_selected(cx),
            ))
        })
        .separator()
        .item(view_item(
            "Delete",
            LucideIcon::Trash,
            view.clone(),
            move |this: &mut FitnessView, _, cx| this.delete_catalog_row(table, cx),
        ))
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn rows_are_sorted_as_numbers() {
        let cells: Vec<Vec<String>> = ["10.0", "9.5", "100.0"]
            .iter()
            .map(|value| vec![String::new(), value.to_string()])
            .collect();
        let mut table = TableState::new();
        table.fill(&cells);
        assert_eq!(table.order, [0, 1, 2]);
        table.sort = Some((1, false));
        table.fill(&cells);
        assert_eq!(table.order, [1, 0, 2]);
        table.sort = Some((1, true));
        table.fill(&cells);
        assert_eq!(table.order, [2, 0, 1]);
    }
}
