---
author: Anton Sergienko
author-email: anton.b.sergienko@gmail.com
lang: en
---

# 📄 File `git_commit.py`

<details>
<summary>📖 Contents ⬇️</summary>

## Contents

- [🏛️ Class `DirtyRepo`](#%EF%B8%8F-class-dirtyrepo)
- [🏛️ Class `OnGitCommit`](#%EF%B8%8F-class-ongitcommit)
  - [⚙️ Method `execute`](#%EF%B8%8F-method-execute)
  - [⚙️ Method `in_thread`](#%EF%B8%8F-method-in_thread)
  - [⚙️ Method `thread_after`](#%EF%B8%8F-method-thread_after)

</details>

## 🏛️ Class `DirtyRepo`

```python
class DirtyRepo
```

One repository with uncommitted files or unpushed public commits.

<details>
<summary>Code:</summary>

```python
class DirtyRepo:

    path: Path
    changed_count: int
    sample_lines: tuple[str, ...]
    unpushed: int = 0
```

</details>

## 🏛️ Class `OnGitCommit`

```python
class OnGitCommit(ActionBase)
```

Git commit app: scan `paths_git_roots`, then commit and push in a Fluent window.

Opens the Git commit window to review diffs, pick files, commit, and push.
GitHub Desktop opens without blocking. Local repositories are not checked
for unpushed commits.

CLI modes:

- `status` — list repositories that need a commit or push
- `push-all-repositories` — push every cloud repo with unpushed commits

<details>
<summary>Code:</summary>

```python
class OnGitCommit(ActionBase):

    icon = "📌"
    title = "Git commit"
    description = "Git: commit dirty repos and push public repos under paths_git_roots."
    cli_available = True
    cli_hint = "git status | push-all-repositories"
    bold_title = False
    quick_launcher = True

    @ActionBase.handle_exceptions("opening git commit")
    def execute(
        self,
        *_args: Any,
        noninteractive: bool = False,
        cli_mode: GitCommitCliMode = "status",
        **_kwargs: Any,
    ) -> None:
        """Scan configured roots and open the Git commit window."""
        roots = self._configured_roots()
        if not roots:
            self.add_line("❌ `paths_git_roots` is missing or empty in config.json.")
            if not noninteractive:
                self.show_result()
            return

        if noninteractive:
            if cli_mode == "push-all-repositories":
                self._push_all_repositories(roots)
            else:
                dirty = self._scan_dirty_repos(roots)
                self._report_scan(roots, dirty)
            return

        self.start_thread(self.in_thread, self.thread_after, self.title)

    @ActionBase.handle_exceptions("opening git commit thread")
    def in_thread(self) -> list[DirtyRepoStatus]:
        """Scan roots on a worker thread (every repo, attention first)."""
        from harrix_swiss_knife.actions.common.git_dirty_ops import scan_all_repo_statuses  # noqa: PLC0415

        return scan_all_repo_statuses(self._configured_roots())

    @ActionBase.handle_exceptions("opening git commit thread completion")
    def thread_after(self, result: Any) -> None:
        """Open the Git commit window with every repository listed."""
        raw = result if isinstance(result, list) else []
        statuses = [item for item in raw if isinstance(item, DirtyRepoStatus)]
        dirty = self._statuses_to_dirty([item for item in statuses if item.needs_attention])
        roots = self._configured_roots()
        self._report_scan(roots, dirty)
        if dirty:
            self.show_toast(f"{len(dirty)} repo(s) need a commit or push")
        else:
            self.show_toast("All Git repos are committed and pushed")

        from harrix_swiss_knife.apps.git_commit.window import (  # noqa: PLC0415
            show_dirty_repos_commit_window,
        )

        quick_paste_db = self.config.get("sqlite_snippets")
        show_dirty_repos_commit_window(
            [status.path for status in statuses],
            initial_statuses=statuses,
            quick_paste_db=str(quick_paste_db) if quick_paste_db else None,
            on_line=self.add_line,
        )

    def _configured_roots(self) -> list[Path]:
        raw = self.config.get("paths_git_roots")
        if not isinstance(raw, list):
            return []
        roots: list[Path] = []
        seen: set[Path] = set()
        for item in raw:
            text = str(item or "").strip()
            if not text:
                continue
            path = Path(text).expanduser()
            try:
                resolved = path.resolve()
            except OSError:
                resolved = path
            if resolved in seen:
                continue
            seen.add(resolved)
            roots.append(resolved)
        return roots

    def _push_all_repositories(self, roots: list[Path]) -> None:
        statuses = self._scan_dirty_statuses(roots)
        pushable = statuses_needing_push(statuses)
        dirty = self._statuses_to_dirty(statuses)
        self._report_scan(roots, dirty)
        if not pushable:
            self.add_line("✅ No repositories with unpushed commits")
            return
        noun = "repository" if len(pushable) == 1 else "repositories"
        self.add_line(f"🔵 Pushing {len(pushable)} {noun}…")
        ok_count = 0
        for status in pushable:
            ok, detail = push_current_branch(status.path)
            if ok:
                ok_count += 1
                self.add_line(f"✅ {status.path.name}: pushed — {detail}")
            else:
                self.add_line(f"❌ {status.path.name}: {detail}")
        failed_count = len(pushable) - ok_count
        if failed_count == 0:
            self.add_line(f"✅ Pushed {ok_count} {noun}")
        elif ok_count == 0:
            self.add_line(f"❌ Push failed for {failed_count} {noun}")
        else:
            self.add_line(f"🔶 Pushed {ok_count}; failed {failed_count}")

    def _report_scan(self, roots: list[Path], dirty: list[DirtyRepo]) -> None:
        save_git_repos_all_clean(all_clean=not dirty)
        self.add_line(f"🔵 Scanned {len(roots)} root(s) from `paths_git_roots`")
        for root in roots:
            self.add_line(f"  • {root}")
        if not dirty:
            self.add_line("✅ No repositories need a commit or push")
            return
        commit_count = sum(1 for repo in dirty if repo.changed_count)
        push_count = sum(1 for repo in dirty if repo.unpushed)
        if commit_count and not push_count:
            self.add_line(f"🔶 {len(dirty)} repository(ies) need a commit:")
        elif push_count and not commit_count:
            self.add_line(f"🔶 {len(dirty)} public repository(ies) need a push:")
        else:
            self.add_line(f"🔶 {len(dirty)} repository(ies) need a commit or push:")
        for repo in dirty:
            parts: list[str] = []
            if repo.changed_count:
                parts.append(f"{repo.changed_count} change(s)")
            if repo.unpushed:
                parts.append(f"{repo.unpushed} unpushed")
            self.add_line(f"  • {repo.path} ({', '.join(parts)})")

    def _scan_dirty_repos(self, roots: list[Path]) -> list[DirtyRepo]:
        return self._statuses_to_dirty(self._scan_dirty_statuses(roots))

    def _scan_dirty_statuses(self, roots: list[Path]) -> list[DirtyRepoStatus]:
        for root in roots:
            if not root.is_dir():
                self.add_line(f"⚪ Skip missing root: {root}")
        return scan_dirty_repos(roots)

    def _statuses_to_dirty(self, statuses: list[DirtyRepoStatus]) -> list[DirtyRepo]:
        found: list[DirtyRepo] = []
        for status in statuses:
            if not isinstance(status, DirtyRepoStatus):
                continue
            samples = tuple(f"{item.status} {item.path}" for item in status.files[:5])
            found.append(
                DirtyRepo(
                    path=status.path,
                    changed_count=status.changed_count,
                    sample_lines=samples,
                    unpushed=status.unpushed,
                ),
            )
        return found
```

</details>

### ⚙️ Method `execute`

```python
def execute(self, *_args: Any, noninteractive: bool = False, cli_mode: GitCommitCliMode = 'status', **_kwargs: Any) -> None
```

Scan configured roots and open the Git commit window.

<details>
<summary>Code:</summary>

```python
def execute(
        self,
        *_args: Any,
        noninteractive: bool = False,
        cli_mode: GitCommitCliMode = "status",
        **_kwargs: Any,
    ) -> None:
        roots = self._configured_roots()
        if not roots:
            self.add_line("❌ `paths_git_roots` is missing or empty in config.json.")
            if not noninteractive:
                self.show_result()
            return

        if noninteractive:
            if cli_mode == "push-all-repositories":
                self._push_all_repositories(roots)
            else:
                dirty = self._scan_dirty_repos(roots)
                self._report_scan(roots, dirty)
            return

        self.start_thread(self.in_thread, self.thread_after, self.title)
```

</details>

### ⚙️ Method `in_thread`

```python
def in_thread(self) -> list[DirtyRepoStatus]
```

Scan roots on a worker thread (every repo, attention first).

<details>
<summary>Code:</summary>

```python
def in_thread(self) -> list[DirtyRepoStatus]:
        from harrix_swiss_knife.actions.common.git_dirty_ops import scan_all_repo_statuses  # noqa: PLC0415

        return scan_all_repo_statuses(self._configured_roots())
```

</details>

### ⚙️ Method `thread_after`

```python
def thread_after(self, result: Any) -> None
```

Open the Git commit window with every repository listed.

<details>
<summary>Code:</summary>

```python
def thread_after(self, result: Any) -> None:
        raw = result if isinstance(result, list) else []
        statuses = [item for item in raw if isinstance(item, DirtyRepoStatus)]
        dirty = self._statuses_to_dirty([item for item in statuses if item.needs_attention])
        roots = self._configured_roots()
        self._report_scan(roots, dirty)
        if dirty:
            self.show_toast(f"{len(dirty)} repo(s) need a commit or push")
        else:
            self.show_toast("All Git repos are committed and pushed")

        from harrix_swiss_knife.apps.git_commit.window import (  # noqa: PLC0415
            show_dirty_repos_commit_window,
        )

        quick_paste_db = self.config.get("sqlite_snippets")
        show_dirty_repos_commit_window(
            [status.path for status in statuses],
            initial_statuses=statuses,
            quick_paste_db=str(quick_paste_db) if quick_paste_db else None,
            on_line=self.add_line,
        )
```

</details>
