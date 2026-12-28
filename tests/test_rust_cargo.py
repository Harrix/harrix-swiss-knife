"""Tests for Cargo helpers used by the Rust tray section."""

from __future__ import annotations

import shutil
from pathlib import Path

import pytest

from harrix_swiss_knife.actions.common.rust_cargo import (
    build_rust_docs,
    check_rust_project,
    create_cargo_project,
    format_rust_project,
    is_rust_project,
    validate_cargo_package_name,
)


@pytest.mark.skipif(shutil.which("cargo") is None, reason="cargo is not on PATH")
def test_cargo_project_format_check_docs(tmp_path: Path) -> None:
    log = create_cargo_project("demo-lib", tmp_path, library=True, editor="")
    project = tmp_path / "demo-lib"
    assert "Created library crate" in log
    assert is_rust_project(project)
    assert (project / "src" / "lib.rs").read_text(encoding="utf-8").startswith("//! Library crate")

    ok, lines = format_rust_project(project)
    assert ok, "\n".join(lines)

    ok, lines = check_rust_project(project)
    assert ok, "\n".join(lines)

    ok, lines = build_rust_docs(project)
    assert ok, "\n".join(lines)
    assert (project / "target" / "doc" / "demo_lib" / "index.html").is_file()


def test_validate_cargo_package_name() -> None:
    assert validate_cargo_package_name("my-crate") is None
    assert validate_cargo_package_name("bad name") == "Name must not contain spaces."
    assert validate_cargo_package_name("") == "Name must not be empty."
    assert validate_cargo_package_name("bad!") is not None
