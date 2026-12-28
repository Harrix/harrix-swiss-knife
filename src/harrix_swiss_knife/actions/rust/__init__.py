"""Actions for Cargo format, check, docs, and new crates."""

from harrix_swiss_knife.actions.rust.check_rust_project import OnCheckRustProject
from harrix_swiss_knife.actions.rust.check_rust_projects import OnCheckRustProjects
from harrix_swiss_knife.actions.rust.docs_rust import OnDocsRust
from harrix_swiss_knife.actions.rust.format_rust import OnFormatRustCode
from harrix_swiss_knife.actions.rust.new_cargo_library import OnNewCargoLibrary
from harrix_swiss_knife.actions.rust.new_cargo_project import OnNewCargoProject

__all__ = [
    "OnCheckRustProject",
    "OnCheckRustProjects",
    "OnDocsRust",
    "OnFormatRustCode",
    "OnNewCargoLibrary",
    "OnNewCargoProject",
]
