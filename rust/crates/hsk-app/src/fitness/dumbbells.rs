//! Weights shared by the dumbbell exercises.

use gpui_kit::*;

use super::*;

impl FitnessView {
    pub(super) fn add_dumbbell_weights_to_selected(&mut self, cx: &mut Context<Self>) {
        const TITLE: &str = "Dumbbell Weight Types";
        let row = if self.page == Page::Exercises {
            self.catalog_exercise().cloned()
        } else {
            let name = self.selected_exercise.clone().unwrap_or_default();
            self.exercise(&name).cloned()
        };
        let Some(row) = row else {
            return self.message(TITLE, "Select an exercise first.", cx);
        };
        self.add_dumbbell_weights(row.id, &row.name, cx);
    }

    /// Give an exercise all weights of the template exercise.
    pub(super) fn add_dumbbell_weights(&mut self, id: i64, name: &str, cx: &mut Context<Self>) {
        const TITLE: &str = "Dumbbell Weight Types";
        let Some(db) = self.db.as_ref() else {
            return self.message(TITLE, "Database is not initialized", cx);
        };
        if db.template_exercise_id().ok().flatten() == Some(id) {
            let text = "The template exercise already defines the dumbbell weights.";
            return self.message(TITLE, text, cx);
        }
        let text = match db.add_dumbbell_types_for(id) {
            Ok(0) => {
                format!("'{name}' already has the template dumbbell weights. Type is now required.")
            }
            Ok(count) => {
                format!("Added {count} dumbbell weight type(s) to '{name}'. Type is now required.")
            }
            Err(err) => format!("Failed to add dumbbell weight types: {err:#}"),
        };
        self.message(TITLE, &text, cx);
        self.reload_catalog(cx);
    }

    pub(super) fn sync_dumbbells(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Dumbbell Weight Types",
                "Database is not initialized",
            );
            return;
        };
        match db.template_exercise_id() {
            Ok(None) => {
                crate::app_menu::show_text_dialog(
                    cx,
                    self.dark,
                    "Dumbbell Weight Types",
                    "Template exercise 'Dumbbell bicep curls standing' was not found.",
                );
                return;
            }
            Ok(Some(template_id)) => match db.types_for(template_id) {
                Ok(types) if types.is_empty() => {
                    crate::app_menu::show_text_dialog(
                        cx,
                        self.dark,
                        "Dumbbell Weight Types",
                        "Template exercise 'Dumbbell bicep curls standing' has no weight types.",
                    );
                    return;
                }
                Err(err) => {
                    crate::app_menu::show_text_dialog(
                        cx,
                        self.dark,
                        "Dumbbell Weight Types",
                        &err.to_string(),
                    );
                    return;
                }
                Ok(_) => {}
            },
            Err(err) => {
                crate::app_menu::show_text_dialog(
                    cx,
                    self.dark,
                    "Dumbbell Weight Types",
                    &err.to_string(),
                );
                return;
            }
        }
        match db.sync_dumbbell_types() {
            Ok(0) => crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Dumbbell Weight Types",
                "Matching exercises already have the template dumbbell weights.",
            ),
            Ok(count) => crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Dumbbell Weight Types",
                &format!("Added {count} dumbbell weight type(s)."),
            ),
            Err(err) => crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Dumbbell Weight Types",
                &format!("Failed to add dumbbell weight types: {err:#}"),
            ),
        }
        self.reload_all(window, cx);
    }

    pub(super) fn edit_dumbbell_weights(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Edit dumbbell weights",
                "Database is not initialized",
            );
            return;
        };
        let Some(template_id) = db.template_exercise_id().ok().flatten() else {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Edit dumbbell weights",
                "Template exercise 'Dumbbell bicep curls standing' was not found.",
            );
            return;
        };
        let specs = db.types_for(template_id).unwrap_or_default();
        let used = db.used_type_names().unwrap_or_default();
        let original_names: Vec<String> = specs.iter().map(|item| item.name.clone()).collect();
        let drafts: Vec<dumbbell_weights::WeightDraft> = specs
            .into_iter()
            .map(|item| dumbbell_weights::WeightDraft {
                original_name: Some(item.name.clone()),
                name: item.name,
                calories_modifier: item.calories_modifier,
                name_local: item.name_local,
            })
            .collect();
        let view = cx.entity();
        let dark = self.dark;
        dumbbell_weights::open_editor(cx, dark, drafts, used, move |cx, edited| {
            let Some(edited) = edited else {
                return;
            };
            let _ = view.update(cx, |this, cx| {
                this.apply_dumbbell_weight_edit(edited, &original_names, template_id, cx);
            });
        });
        let _ = window;
    }

    pub(super) fn apply_dumbbell_weight_edit(
        &mut self,
        drafts: Vec<dumbbell_weights::WeightDraft>,
        original_names: &[String],
        template_id: i64,
        cx: &mut Context<Self>,
    ) {
        let plan = match dumbbell_weights::build_weight_edit_plan(&drafts, original_names) {
            Ok(plan) => plan,
            Err(message) => {
                crate::app_menu::show_text_dialog(cx, self.dark, "Edit dumbbell weights", &message);
                return;
            }
        };
        let Some(db) = self.db.as_ref() else {
            return;
        };
        let used = db.used_type_names().unwrap_or_default();
        let blocked: Vec<String> = plan
            .to_delete
            .iter()
            .filter(|name| {
                used.iter()
                    .any(|used_name| used_name.trim().eq_ignore_ascii_case(name.trim()))
            })
            .cloned()
            .collect();
        if !blocked.is_empty() {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Edit dumbbell weights",
                &format!(
                    "These weights are used in sets and cannot be deleted: {}",
                    blocked.join(", ")
                ),
            );
            return;
        }
        for (old_name, new_name) in &plan.to_rename {
            if db.rename_types_by_name(old_name, new_name).is_err() {
                crate::app_menu::show_text_dialog(
                    cx,
                    self.dark,
                    "Edit dumbbell weights",
                    "Failed to save dumbbell weights.",
                );
                return;
            }
        }
        for name in &plan.to_delete {
            if db.count_process_for_type_name(name).unwrap_or(0) > 0
                || db.delete_types_by_name(name).is_err()
            {
                crate::app_menu::show_text_dialog(
                    cx,
                    self.dark,
                    "Edit dumbbell weights",
                    "Failed to save dumbbell weights.",
                );
                return;
            }
        }
        for draft in &plan.to_add {
            if db
                .add_type_spec(
                    template_id,
                    &draft.name,
                    draft.calories_modifier,
                    &draft.name_local,
                )
                .is_err()
            {
                crate::app_menu::show_text_dialog(
                    cx,
                    self.dark,
                    "Edit dumbbell weights",
                    "Failed to save dumbbell weights.",
                );
                return;
            }
        }
        let added = db.sync_dumbbell_types().unwrap_or(0);
        if added > 0 {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Edit dumbbell weights",
                &format!("Saved. Added {added} dumbbell weight type(s) to matching exercises."),
            );
        } else {
            crate::app_menu::show_text_dialog(
                cx,
                self.dark,
                "Edit dumbbell weights",
                "Dumbbell weights saved.",
            );
        }
        self.reload_catalog(cx);
    }
}
