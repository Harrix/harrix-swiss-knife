---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `transfer_private_data.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `OnTransferPrivateData`](#%EF%B8%8F-class-ontransferprivatedata)
  - [⚙️ Method `execute`](#%EF%B8%8F-method-execute)
  - [⚙️ Method `in_thread`](#%EF%B8%8F-method-in_thread)
  - [⚙️ Method `thread_after`](#%EF%B8%8F-method-thread_after)

</details>

## 🏛️ Class `OnTransferPrivateData`

```python
class OnTransferPrivateData(ActionBase)
```

Export or import personal private data for another machine.

Choose **Export** or **Import**, then one dialog: data types (API keys,
`config.json`, spellcheck dictionary, action usage stats, exercise catalog
plus `fitness_img`, finance catalog, food catalog) and which
`api-keys/*.txt` files. History tables are never included. Import overlays
images next to existing files, upserts catalogs by name, merges spellcheck
words, and merges action usage counters. Pack and install run in a
background thread with a progress toast.

<details>
<summary>Code:</summary>

```python
class OnTransferPrivateData(ActionBase):

    icon = "📦"
    icon_svg = "object__box.svg"
    title = "Transfer private data"
    cli_available = True
    cli_hint = "dev private-data export|import"

    CHOICE_EXPORT = "Export"
    CHOICE_IMPORT = "Import"
    PART_API_KEYS = "API keys"
    PART_CONFIG = "config.json"
    PART_SPELLCHECK = "Spellcheck dictionary"
    PART_ACTION_USAGE = "Action usage stats"
    PART_FITNESS = "Exercise catalog and images"
    PART_FINANCE = "Finance catalog"
    PART_FOOD = "Food catalog"
    _DATA_PARTS = (
        PART_API_KEYS,
        PART_CONFIG,
        PART_SPELLCHECK,
        PART_ACTION_USAGE,
        PART_FITNESS,
        PART_FINANCE,
        PART_FOOD,
    )

    _export_job: _TransferExportJob | None = None
    _import_job: _TransferImportJob | None = None
    _pack_result: PackPrivateDataResult | None = None
    _install_result: InstallPrivateDataResult | None = None

    @ActionBase.handle_exceptions("transfer private data")
    def execute(self, *args: Any, **kwargs: Any) -> None:  # noqa: ARG002
        """Run export or import from tray dialogs or CLI flags."""
        noninteractive = bool(kwargs.get("noninteractive"))
        mode = str(kwargs.get("mode") or "").strip().lower()
        project_root = get_project_root()
        default_zip = default_private_data_zip_path(project_root)
        sqlite_fitness = str(self.config.get("sqlite_fitness") or "")
        sqlite_finance = str(self.config.get("sqlite_finance") or "")
        sqlite_food = str(self.config.get("sqlite_food") or "")
        recover_sql = project_root / "src" / "harrix_swiss_knife" / "apps" / "fitness" / "recover.sql"
        finance_recover_sql = project_root / "src" / "harrix_swiss_knife" / "apps" / "finance" / "recover.sql"
        food_recover_sql = project_root / "src" / "harrix_swiss_knife" / "apps" / "food" / "recover.sql"

        if not mode:
            if noninteractive:
                self.add_line("❌ CLI requires `export` or `import`.")
                return
            chosen = self.get_choice_from_list_with_descriptions(
                self.title,
                "Choose export (pack a ZIP) or import (install a ZIP).",
                [
                    (self.CHOICE_EXPORT, "Pack selected data into a personal ZIP."),
                    (self.CHOICE_IMPORT, "Install selected data from a personal ZIP."),
                ],
            )
            if chosen is None:
                self.add_line("Cancelled.")
                self.show_result()
                return
            mode = "export" if chosen == self.CHOICE_EXPORT else "import"

        if mode == "export":
            self._run_export(
                project_root=project_root,
                default_zip=default_zip,
                sqlite_fitness=sqlite_fitness,
                sqlite_finance=sqlite_finance,
                sqlite_food=sqlite_food,
                noninteractive=noninteractive,
                zip_arg=kwargs.get("zip_path"),
                include_api_keys=bool(kwargs.get("include_api_keys")),
                include_fitness=bool(kwargs.get("include_fitness")),
                include_finance=bool(kwargs.get("include_finance")),
                include_food=bool(kwargs.get("include_food")),
                include_config=bool(kwargs.get("include_config")),
                include_spellcheck_dict=bool(kwargs.get("include_spellcheck_dict")),
                include_action_usage=bool(kwargs.get("include_action_usage")),
                parts_specified=bool(kwargs.get("parts_specified")),
                api_key_files=_kwargs_api_key_files(kwargs),
            )
            return
        if mode == "import":
            self._run_import(
                project_root=project_root,
                default_zip=default_zip,
                sqlite_fitness=sqlite_fitness,
                sqlite_finance=sqlite_finance,
                sqlite_food=sqlite_food,
                recover_sql=recover_sql,
                finance_recover_sql=finance_recover_sql,
                food_recover_sql=food_recover_sql,
                noninteractive=noninteractive,
                zip_arg=kwargs.get("zip_path"),
                include_api_keys=bool(kwargs.get("include_api_keys")),
                include_fitness=bool(kwargs.get("include_fitness")),
                include_finance=bool(kwargs.get("include_finance")),
                include_food=bool(kwargs.get("include_food")),
                include_config=bool(kwargs.get("include_config")),
                include_spellcheck_dict=bool(kwargs.get("include_spellcheck_dict")),
                include_action_usage=bool(kwargs.get("include_action_usage")),
                parts_specified=bool(kwargs.get("parts_specified")),
                api_key_files=_kwargs_api_key_files(kwargs),
            )
            return

        self.add_line(f"❌ Unknown mode: {mode}")
        if not noninteractive:
            self.show_result()

    @ActionBase.handle_exceptions("transfer private data thread")
    def in_thread(self) -> str | None:
        """Pack or install private data in a worker thread."""
        self._perform_transfer()
        return None

    @ActionBase.handle_exceptions("transfer private data thread completion")
    def thread_after(self, result: Any) -> None:  # noqa: ARG002
        """Show toast and result dialog after export or import finishes."""
        self._finish_transfer()

    def _append_export_lines(self, result: PackPrivateDataResult, selection: PrivateDataSelection) -> None:
        """Write export summary lines from a completed pack."""
        size_mb = result.zip_path.stat().st_size / (1024 * 1024)
        if selection.api_keys:
            names = ", ".join(result.api_key_files)
            self.add_line(f"Exported {result.api_keys_count} API key file(s): {names}")
        if selection.config and result.config_exported:
            self.add_line("Exported `config/config.json`.")
        if selection.spellcheck_dict and result.spellcheck_dict_exported:
            self.add_line(f"Exported spellcheck dictionary ({result.spellcheck_words_count} word(s)).")
        if selection.action_usage and result.action_usage_exported:
            self.add_line(f"Exported action usage stats ({result.action_usage_actions_count} action(s)).")
        if selection.fitness:
            self.add_line(f"Exported {result.fitness_img_count} fitness image file(s).")
            self.add_line(f"Exported catalog: {result.exercises_count} exercise(s), {result.types_count} type(s).")
            if result.missing_exercise_images:
                missing = ", ".join(result.missing_exercise_images)
                self.add_line(f"No AVIF for {len(result.missing_exercise_images)} exercise(s): {missing}")
        if selection.finance:
            self.add_line(
                "Exported finance catalog: "
                f"{result.finance_currencies_count} currency(ies), "
                f"{result.finance_categories_count} categor(ies), "
                f"{result.finance_standard_items_count} standard item(s)."
            )
        if selection.food:
            self.add_line(
                f"Exported food catalog: {result.food_items_count} food item(s), {result.food_recipes_count} recipe(s)."
            )
        self.add_line(f"ZIP: `{result.zip_path}` ({size_mb:.1f} MB)")
        self.add_line("History (workouts, transactions, food log) is not included.")

    def _append_import_lines(self, result: InstallPrivateDataResult, selection: PrivateDataSelection) -> None:
        """Write import summary lines from a completed install."""
        if result.created_database and result.fitness_db_path is not None:
            self.add_line(f"Created fitness database from recover.sql: `{result.fitness_db_path}`")
        if result.created_finance_database and result.finance_db_path is not None:
            self.add_line(f"Created finance database from recover.sql: `{result.finance_db_path}`")
        if result.created_food_database and result.food_db_path is not None:
            self.add_line(f"Created food database from recover.sql: `{result.food_db_path}`")
        if selection.api_keys:
            self.add_line(f"Imported {result.api_keys_count} API key file(s).")
        if selection.config and result.config_imported:
            self.add_line("Imported `config/config.json` (restart the app to reload settings).")
        if selection.spellcheck_dict and result.spellcheck_dict_imported:
            self.add_line(f"Imported spellcheck dictionary ({result.spellcheck_words_count} word(s) after merge).")
        if selection.action_usage and result.action_usage_imported:
            self.add_line(f"Imported action usage stats ({result.action_usage_actions_count} action(s) after merge).")
        if selection.fitness:
            img_dir = result.fitness_img_dir
            self.add_line(f"Imported {result.fitness_img_count} fitness image file(s) -> `{img_dir}`")
            stats = result.catalog_stats
            self.add_line(
                "Catalog upsert: "
                f"{stats.exercises_inserted} exercise(s) inserted, "
                f"{stats.exercises_updated} updated; "
                f"{stats.types_inserted} type(s) inserted, "
                f"{stats.types_updated} updated."
            )
            if result.missing_exercise_images:
                missing = ", ".join(result.missing_exercise_images)
                self.add_line(f"Still no AVIF for {len(result.missing_exercise_images)} exercise(s): {missing}")
            if result.fitness_db_path is not None:
                self.add_line(f"Fitness DB: `{result.fitness_db_path}`")
            self.add_line("Workout history (process/weight) was not modified.")
            self.add_line("If Fitness is open, restart that window to see catalog and image changes.")
        if selection.finance:
            finance_stats = result.finance_stats
            self.add_line(
                "Finance catalog upsert: "
                f"{finance_stats.currencies_inserted} currency(ies) inserted, "
                f"{finance_stats.currencies_updated} updated; "
                f"{finance_stats.categories_inserted} categor(ies) inserted, "
                f"{finance_stats.categories_updated} updated; "
                f"{finance_stats.standard_items_inserted} standard item(s) inserted, "
                f"{finance_stats.standard_items_updated} updated."
            )
            if result.finance_db_path is not None:
                self.add_line(f"Finance DB: `{result.finance_db_path}`")
            self.add_line("Transactions and accounts were not modified.")
            self.add_line("If Finance is open, restart that window to see catalog changes.")
        if selection.food:
            food_stats = result.food_stats
            self.add_line(
                "Food catalog upsert: "
                f"{food_stats.food_items_inserted} food item(s) inserted, "
                f"{food_stats.food_items_updated} updated; "
                f"{food_stats.recipes_inserted} recipe(s) inserted, "
                f"{food_stats.recipes_updated} updated."
            )
            if result.food_db_path is not None:
                self.add_line(f"Food DB: `{result.food_db_path}`")
            self.add_line("Food log was not modified.")
            self.add_line("If Food is open, restart that window to see catalog changes.")

    def _apply_cli_api_key_files(
        self,
        selection: PrivateDataSelection,
        *,
        available_names: list[str],
        requested_names: tuple[str, ...],
    ) -> PrivateDataSelection | None:
        """Apply `--api-key` filenames, or keep every key when the list is empty.

        Args:

        - `selection` (`PrivateDataSelection`): Parts chosen for transfer.
        - `available_names` (`list[str]`): Filenames that exist for this operation.
        - `requested_names` (`tuple[str, ...]`): Filenames from `--api-key`.

        Returns:

        - `PrivateDataSelection | None`: Selection with filenames, or `None` on error.

        """
        if not selection.api_keys or not requested_names:
            return selection
        unknown = sorted(set(requested_names) - set(available_names))
        if unknown:
            self.add_line(f"❌ Unknown API key file(s): {', '.join(unknown)}")
            self.show_result()
            return None
        return replace(selection, api_key_files=requested_names)

    def _default_selected_api_key_names(self, key_names: list[str]) -> list[str]:
        """Return API key filenames checked by default from `config.json`.

        Args:

        - `key_names` (`list[str]`): Secret filenames shown in the dialog.

        Returns:

        - `list[str]`: Filenames that match `transfer_private_data_default_api_keys`.

        """
        ai_cfg = self.config.get("ai")
        raw = ai_cfg.get("transfer_private_data_default_api_keys") if isinstance(ai_cfg, dict) else None
        if raw is None:
            raw = self.config.get("transfer_private_data_default_api_keys")
        tokens = raw if isinstance(raw, list) else []
        return default_selected_api_key_files(key_names, tokens)

    def _finish_transfer(self) -> None:
        """Write summary lines, toast, and the result dialog after a completed transfer."""
        export_job = self._export_job
        import_job = self._import_job
        if self._pack_result is not None and export_job is not None:
            self._append_export_lines(self._pack_result, export_job.selection)
        elif self._install_result is not None and import_job is not None:
            self._append_import_lines(self._install_result, import_job.selection)
            if import_job.selection.spellcheck_dict and self._install_result.spellcheck_dict_imported:
                self._reload_spellcheck_user_dictionary()
        else:
            return
        self.show_toast(f"{self.title} completed")
        self.show_result()

    def _interactive_parts_and_keys(
        self,
        *,
        parts_label: str,
        keys_label: str,
        part_defaults: list[str],
        part_disabled: list[str],
        key_names: list[str],
    ) -> PrivateDataSelection | None:
        """One dialog: data types and API key files (same layout as the VS Code installer).

        Args:

        - `parts_label` (`str`): Help text for the data-type section.
        - `keys_label` (`str`): Help text for the API key file section.
        - `part_defaults` (`list[str]`): Data types checked by default.
        - `part_disabled` (`list[str]`): Data types that cannot be selected.
        - `key_names` (`list[str]`): API key filenames to show.

        Returns:

        - `PrivateDataSelection | None`: Combined selection, or `None` on cancel.

        """
        selected = self.get_dual_checkbox_selection(
            self.title,
            section1_title="Data",
            section1_label=parts_label,
            section1_choices=list(self._DATA_PARTS),
            section1_default_selected=part_defaults,
            section1_disabled_choices=part_disabled,
            section2_title="API keys",
            section2_label=keys_label,
            section2_choices=key_names,
            section2_default_selected=self._default_selected_api_key_names(key_names),
            section2_disabled_choices=[],
        )
        if selected is None:
            self.add_line("Cancelled.")
            self.show_result()
            return None
        parts, keys = selected
        want_keys = self.PART_API_KEYS in parts or bool(keys)
        want_config = self.PART_CONFIG in parts
        want_spellcheck = self.PART_SPELLCHECK in parts
        want_action_usage = self.PART_ACTION_USAGE in parts
        want_fitness = self.PART_FITNESS in parts
        want_finance = self.PART_FINANCE in parts
        want_food = self.PART_FOOD in parts
        if not (
            want_keys
            or want_config
            or want_spellcheck
            or want_action_usage
            or want_fitness
            or want_finance
            or want_food
        ):
            self.add_line("❌ Select at least one data type or API key file.")
            self.show_result()
            return None
        if self.PART_API_KEYS in parts and key_names and not keys:
            self.add_line("❌ Select at least one API key file.")
            self.show_result()
            return None
        if want_keys and not key_names:
            self.add_line("❌ No API key files are available for this selection.")
            self.show_result()
            return None
        return PrivateDataSelection(
            api_keys=want_keys,
            fitness=want_fitness,
            finance=want_finance,
            food=want_food,
            config=want_config,
            spellcheck_dict=want_spellcheck,
            action_usage=want_action_usage,
            api_key_files=tuple(keys),
        )

    def _local_api_key_names(self, project_root: Path) -> list[str]:
        """Return secret filenames under the project's `api-keys` folder.

        Args:

        - `project_root` (`Path`): Application project root.

        Returns:

        - `list[str]`: Filenames, or an empty list when the folder is missing.

        """
        try:
            return [path.name for path in list_api_key_secret_files(project_root / ZIP_API_KEYS_DIR)]
        except FileNotFoundError:
            return []

    def _perform_transfer(self) -> None:
        """Pack or install the pending transfer job."""
        export_job = self._export_job
        import_job = self._import_job
        if export_job is not None:
            self._pack_result = pack_private_data(
                project_root=export_job.project_root,
                sqlite_fitness=export_job.sqlite_fitness,
                sqlite_finance=export_job.sqlite_finance,
                sqlite_food=export_job.sqlite_food,
                output_zip=export_job.output_zip,
                selection=export_job.selection,
            )
            return
        if import_job is None:
            return
        self._install_result = install_private_data(
            project_root=import_job.project_root,
            sqlite_fitness=import_job.sqlite_fitness,
            sqlite_finance=import_job.sqlite_finance,
            sqlite_food=import_job.sqlite_food,
            zip_path=import_job.zip_path,
            recover_sql_path=import_job.recover_sql,
            finance_recover_sql_path=import_job.finance_recover_sql,
            food_recover_sql_path=import_job.food_recover_sql,
            selection=import_job.selection,
        )

    def _reload_spellcheck_user_dictionary(self) -> None:
        """Reload in-memory personal spellcheck words after import."""
        from harrix_swiss_knife.spellcheck.engine import get_spell_engine  # noqa: PLC0415

        get_spell_engine().reload_user_dictionary()

    def _reset_transfer_state(self) -> None:
        """Clear pending export/import jobs and results."""
        self._export_job = None
        self._import_job = None
        self._pack_result = None
        self._install_result = None

    def _resolve_export_selection(
        self,
        *,
        project_root: Path,
        noninteractive: bool,
        include_api_keys: bool,
        include_fitness: bool,
        include_finance: bool,
        include_food: bool,
        include_config: bool,
        include_spellcheck_dict: bool,
        include_action_usage: bool,
        parts_specified: bool,
        requested_names: tuple[str, ...],
    ) -> PrivateDataSelection | None:
        key_names = self._local_api_key_names(project_root)
        has_config = (project_root / "config" / "config.json").is_file()
        has_spellcheck = (project_root / "config" / "spellcheck_user_dict.txt").is_file()
        has_action_usage = (project_root / "config" / "action_usage.json").is_file()
        if noninteractive or parts_specified:
            selection = selection_from_part_flags(
                api_keys=include_api_keys,
                fitness=include_fitness,
                finance=include_finance,
                food=include_food,
                config=include_config,
                spellcheck_dict=include_spellcheck_dict,
                action_usage=include_action_usage,
            )
            return self._apply_cli_api_key_files(
                selection,
                available_names=key_names,
                requested_names=requested_names,
            )
        part_disabled: list[str] = []
        if not key_names:
            part_disabled.append(self.PART_API_KEYS)
        if not has_config:
            part_disabled.append(self.PART_CONFIG)
        if not has_spellcheck:
            part_disabled.append(self.PART_SPELLCHECK)
        if not has_action_usage:
            part_disabled.append(self.PART_ACTION_USAGE)
        part_defaults = [self.PART_FITNESS, self.PART_FINANCE, self.PART_FOOD]
        if has_action_usage:
            part_defaults.insert(0, self.PART_ACTION_USAGE)
        if has_spellcheck:
            part_defaults.insert(0, self.PART_SPELLCHECK)
        if has_config:
            part_defaults.insert(0, self.PART_CONFIG)
        if key_names:
            part_defaults.insert(0, self.PART_API_KEYS)
        return self._interactive_parts_and_keys(
            parts_label="Choose which data to export.",
            keys_label="Choose which API key files to include.",
            part_defaults=part_defaults,
            part_disabled=part_disabled,
            key_names=key_names,
        )

    def _resolve_import_selection(
        self,
        *,
        zip_path: Path,
        present: PrivateDataSelection,
        noninteractive: bool,
        include_api_keys: bool,
        include_fitness: bool,
        include_finance: bool,
        include_food: bool,
        include_config: bool,
        include_spellcheck_dict: bool,
        include_action_usage: bool,
        parts_specified: bool,
        requested_names: tuple[str, ...],
    ) -> PrivateDataSelection | None:
        key_names = list_api_key_files_in_zip(zip_path) if present.api_keys else []
        if noninteractive or parts_specified:
            wanted = selection_from_part_flags(
                api_keys=include_api_keys,
                fitness=include_fitness,
                finance=include_finance,
                food=include_food,
                config=include_config,
                spellcheck_dict=include_spellcheck_dict,
                action_usage=include_action_usage,
            )
            if not parts_specified:
                wanted = PrivateDataSelection(
                    api_keys=wanted.api_keys and present.api_keys,
                    fitness=wanted.fitness and present.fitness,
                    finance=wanted.finance and present.finance,
                    food=wanted.food and present.food,
                    config=wanted.config and present.config,
                    spellcheck_dict=wanted.spellcheck_dict and present.spellcheck_dict,
                    action_usage=wanted.action_usage and present.action_usage,
                )
            return self._apply_cli_api_key_files(
                wanted,
                available_names=key_names,
                requested_names=requested_names,
            )
        part_disabled: list[str] = []
        part_defaults: list[str] = []
        present_by_part = {
            self.PART_API_KEYS: present.api_keys,
            self.PART_CONFIG: present.config,
            self.PART_SPELLCHECK: present.spellcheck_dict,
            self.PART_ACTION_USAGE: present.action_usage,
            self.PART_FITNESS: present.fitness,
            self.PART_FINANCE: present.finance,
            self.PART_FOOD: present.food,
        }
        for part in self._DATA_PARTS:
            if present_by_part[part]:
                part_defaults.append(part)
            else:
                part_disabled.append(part)
        return self._interactive_parts_and_keys(
            parts_label="Choose which data to import. Missing parts in this ZIP are disabled.",
            keys_label="Choose which API key files to import from this ZIP.",
            part_defaults=part_defaults,
            part_disabled=part_disabled,
            key_names=key_names,
        )

    def _resolve_zip_path(
        self,
        *,
        zip_arg: object,
        default_zip: Path,
        noninteractive: bool,
        save: bool,
        dialog_title: str,
    ) -> Path | None:
        if zip_arg is not None and str(zip_arg).strip():
            return Path(str(zip_arg)).expanduser()
        if noninteractive:
            return default_zip
        if save:
            chosen = self.get_save_filename(dialog_title, str(default_zip), "ZIP files (*.zip)")
        else:
            chosen = self.get_open_filename(dialog_title, str(default_zip), "ZIP files (*.zip)")
        if chosen is None:
            self.add_line("Cancelled.")
            self.show_result()
            return None
        return chosen

    def _run_export(
        self,
        *,
        project_root: Path,
        default_zip: Path,
        sqlite_fitness: str,
        sqlite_finance: str,
        sqlite_food: str,
        noninteractive: bool,
        zip_arg: object,
        include_api_keys: bool,
        include_fitness: bool,
        include_finance: bool,
        include_food: bool,
        include_config: bool,
        include_spellcheck_dict: bool,
        include_action_usage: bool,
        parts_specified: bool,
        api_key_files: tuple[str, ...],
    ) -> None:
        selection = self._resolve_export_selection(
            project_root=project_root,
            noninteractive=noninteractive,
            include_api_keys=include_api_keys,
            include_fitness=include_fitness,
            include_finance=include_finance,
            include_food=include_food,
            include_config=include_config,
            include_spellcheck_dict=include_spellcheck_dict,
            include_action_usage=include_action_usage,
            parts_specified=parts_specified,
            requested_names=api_key_files,
        )
        if selection is None:
            return
        output_zip = self._resolve_zip_path(
            zip_arg=zip_arg,
            default_zip=default_zip,
            noninteractive=noninteractive,
            save=True,
            dialog_title="Export private data",
        )
        if output_zip is None:
            return
        if output_zip.suffix.lower() != ".zip":
            output_zip = output_zip.with_suffix(".zip")

        self._reset_transfer_state()
        self._export_job = _TransferExportJob(
            project_root=project_root,
            sqlite_fitness=sqlite_fitness,
            sqlite_finance=sqlite_finance,
            sqlite_food=sqlite_food,
            output_zip=output_zip,
            selection=selection,
        )
        self._start_transfer(noninteractive=noninteractive, toast_message="Exporting private data…")

    def _run_import(
        self,
        *,
        project_root: Path,
        default_zip: Path,
        sqlite_fitness: str,
        sqlite_finance: str,
        sqlite_food: str,
        recover_sql: Path,
        finance_recover_sql: Path,
        food_recover_sql: Path,
        noninteractive: bool,
        zip_arg: object,
        include_api_keys: bool,
        include_fitness: bool,
        include_finance: bool,
        include_food: bool,
        include_config: bool,
        include_spellcheck_dict: bool,
        include_action_usage: bool,
        parts_specified: bool,
        api_key_files: tuple[str, ...],
    ) -> None:
        zip_path = self._resolve_zip_path(
            zip_arg=zip_arg,
            default_zip=default_zip,
            noninteractive=noninteractive,
            save=False,
            dialog_title="Import private data",
        )
        if zip_path is None:
            return

        present = inspect_private_data_zip(zip_path)
        selection = self._resolve_import_selection(
            zip_path=zip_path,
            present=present,
            noninteractive=noninteractive,
            include_api_keys=include_api_keys,
            include_fitness=include_fitness,
            include_finance=include_finance,
            include_food=include_food,
            include_config=include_config,
            include_spellcheck_dict=include_spellcheck_dict,
            include_action_usage=include_action_usage,
            parts_specified=parts_specified,
            requested_names=api_key_files,
        )
        if selection is None:
            return

        self._reset_transfer_state()
        self._import_job = _TransferImportJob(
            project_root=project_root,
            sqlite_fitness=sqlite_fitness,
            sqlite_finance=sqlite_finance,
            sqlite_food=sqlite_food,
            zip_path=zip_path,
            recover_sql=recover_sql,
            finance_recover_sql=finance_recover_sql,
            food_recover_sql=food_recover_sql,
            selection=selection,
        )
        self._start_transfer(noninteractive=noninteractive, toast_message="Importing private data…")

    def _start_transfer(self, *, noninteractive: bool, toast_message: str) -> None:
        """Run pack/install inline for CLI, or in a worker thread with a toast."""
        if noninteractive:
            self._perform_transfer()
            self._finish_transfer()
            return
        self.start_thread(self.in_thread, self.thread_after, toast_message)
```

</details>

### ⚙️ Method `execute`

```python
def execute(self, *args: Any, **kwargs: Any) -> None
```

Run export or import from tray dialogs or CLI flags.

<details>
<summary>Code:</summary>

```python
def execute(self, *args: Any, **kwargs: Any) -> None:  # noqa: ARG002
        noninteractive = bool(kwargs.get("noninteractive"))
        mode = str(kwargs.get("mode") or "").strip().lower()
        project_root = get_project_root()
        default_zip = default_private_data_zip_path(project_root)
        sqlite_fitness = str(self.config.get("sqlite_fitness") or "")
        sqlite_finance = str(self.config.get("sqlite_finance") or "")
        sqlite_food = str(self.config.get("sqlite_food") or "")
        recover_sql = project_root / "src" / "harrix_swiss_knife" / "apps" / "fitness" / "recover.sql"
        finance_recover_sql = project_root / "src" / "harrix_swiss_knife" / "apps" / "finance" / "recover.sql"
        food_recover_sql = project_root / "src" / "harrix_swiss_knife" / "apps" / "food" / "recover.sql"

        if not mode:
            if noninteractive:
                self.add_line("❌ CLI requires `export` or `import`.")
                return
            chosen = self.get_choice_from_list_with_descriptions(
                self.title,
                "Choose export (pack a ZIP) or import (install a ZIP).",
                [
                    (self.CHOICE_EXPORT, "Pack selected data into a personal ZIP."),
                    (self.CHOICE_IMPORT, "Install selected data from a personal ZIP."),
                ],
            )
            if chosen is None:
                self.add_line("Cancelled.")
                self.show_result()
                return
            mode = "export" if chosen == self.CHOICE_EXPORT else "import"

        if mode == "export":
            self._run_export(
                project_root=project_root,
                default_zip=default_zip,
                sqlite_fitness=sqlite_fitness,
                sqlite_finance=sqlite_finance,
                sqlite_food=sqlite_food,
                noninteractive=noninteractive,
                zip_arg=kwargs.get("zip_path"),
                include_api_keys=bool(kwargs.get("include_api_keys")),
                include_fitness=bool(kwargs.get("include_fitness")),
                include_finance=bool(kwargs.get("include_finance")),
                include_food=bool(kwargs.get("include_food")),
                include_config=bool(kwargs.get("include_config")),
                include_spellcheck_dict=bool(kwargs.get("include_spellcheck_dict")),
                include_action_usage=bool(kwargs.get("include_action_usage")),
                parts_specified=bool(kwargs.get("parts_specified")),
                api_key_files=_kwargs_api_key_files(kwargs),
            )
            return
        if mode == "import":
            self._run_import(
                project_root=project_root,
                default_zip=default_zip,
                sqlite_fitness=sqlite_fitness,
                sqlite_finance=sqlite_finance,
                sqlite_food=sqlite_food,
                recover_sql=recover_sql,
                finance_recover_sql=finance_recover_sql,
                food_recover_sql=food_recover_sql,
                noninteractive=noninteractive,
                zip_arg=kwargs.get("zip_path"),
                include_api_keys=bool(kwargs.get("include_api_keys")),
                include_fitness=bool(kwargs.get("include_fitness")),
                include_finance=bool(kwargs.get("include_finance")),
                include_food=bool(kwargs.get("include_food")),
                include_config=bool(kwargs.get("include_config")),
                include_spellcheck_dict=bool(kwargs.get("include_spellcheck_dict")),
                include_action_usage=bool(kwargs.get("include_action_usage")),
                parts_specified=bool(kwargs.get("parts_specified")),
                api_key_files=_kwargs_api_key_files(kwargs),
            )
            return

        self.add_line(f"❌ Unknown mode: {mode}")
        if not noninteractive:
            self.show_result()
```

</details>

### ⚙️ Method `in_thread`

```python
def in_thread(self) -> str | None
```

Pack or install private data in a worker thread.

<details>
<summary>Code:</summary>

```python
def in_thread(self) -> str | None:
        self._perform_transfer()
        return None
```

</details>

### ⚙️ Method `thread_after`

```python
def thread_after(self, result: Any) -> None
```

Show toast and result dialog after export or import finishes.

<details>
<summary>Code:</summary>

```python
def thread_after(self, result: Any) -> None:  # noqa: ARG002
        self._finish_transfer()
```

</details>
