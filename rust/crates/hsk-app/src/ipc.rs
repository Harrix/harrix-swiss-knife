//! JSON-lines client for the Python rust_bridge worker.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::catalog::Catalog;

#[derive(Debug, Serialize)]
struct Request<'a> {
    id: u64,
    method: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct Response {
    id: u64,
    ok: bool,
    #[serde(default)]
    result: Value,
    #[serde(default)]
    error: String,
}

#[allow(dead_code)]
pub struct WorkerClient {
    stream: TcpStream,
    next_id: u64,
}

#[allow(dead_code)]
impl WorkerClient {
    pub fn connect(host: &str, port: u16) -> Result<Self> {
        let addr = format!("{host}:{port}");
        let stream = TcpStream::connect_timeout(
            &addr.parse().context("parse worker address")?,
            Duration::from_secs(5),
        )
        .with_context(|| format!("connect to worker at {addr}"))?;
        stream.set_read_timeout(Some(Duration::from_secs(120)))?;
        stream.set_write_timeout(Some(Duration::from_secs(10)))?;
        Ok(Self { stream, next_id: 1 })
    }

    pub fn try_connect_loop(host: &str, port: u16, attempts: u32) -> Result<Self> {
        let mut last = None;
        for i in 0..attempts {
            match Self::connect(host, port) {
                Ok(client) => return Ok(client),
                Err(err) => {
                    last = Some(err);
                    std::thread::sleep(Duration::from_millis(100 + u64::from(i) * 50));
                }
            }
        }
        Err(last.unwrap_or_else(|| anyhow::anyhow!("worker connect failed")))
    }

    fn call(&mut self, method: &str, params: Option<Value>) -> Result<Value> {
        let id = self.next_id;
        self.next_id += 1;
        let req = Request { id, method, params };
        let mut line = serde_json::to_string(&req)?;
        line.push('\n');
        self.stream
            .write_all(line.as_bytes())
            .context("write IPC request")?;
        self.stream.flush()?;

        let mut reader = BufReader::new(self.stream.try_clone()?);
        let mut response_line = String::new();
        reader
            .read_line(&mut response_line)
            .context("read IPC response")?;
        if response_line.trim().is_empty() {
            bail!("empty IPC response for {method}");
        }
        let resp: Response = serde_json::from_str(response_line.trim())
            .with_context(|| format!("parse IPC response: {response_line}"))?;
        if resp.id != id {
            bail!("IPC id mismatch: expected {id}, got {}", resp.id);
        }
        if !resp.ok {
            bail!("{method} failed: {}", resp.error);
        }
        Ok(resp.result)
    }

    pub fn ping(&mut self) -> Result<()> {
        let _ = self.call("ping", None)?;
        Ok(())
    }

    pub fn list_catalog(&mut self) -> Result<Catalog> {
        let value = self.call("list_catalog", None)?;
        serde_json::from_value(value).context("decode catalog")
    }

    pub fn run_action(&mut self, action_id: &str) -> Result<RunActionResult> {
        self.run_action_with(action_id, &[], None, false)
    }

    /// Run a Python action, optionally with screenshot `image_paths` / AI note.
    pub fn run_action_with(
        &mut self,
        action_id: &str,
        image_paths: &[String],
        note: Option<&str>,
        ask_note: bool,
    ) -> Result<RunActionResult> {
        let mut params = serde_json::json!({ "id": action_id });
        if !image_paths.is_empty() {
            params["image_paths"] = serde_json::json!(image_paths);
        }
        if let Some(note) = note {
            params["note"] = serde_json::json!(note);
        }
        if ask_note {
            params["ask_note"] = serde_json::json!(true);
        }
        let value = self.call("run_action", Some(params))?;
        Ok(
            serde_json::from_value(value).unwrap_or_else(|_| RunActionResult {
                id: action_id.to_string(),
                recent: Vec::new(),
            }),
        )
    }

    pub fn run_markdown_choice(&mut self, title: &str, ai_screenshot: bool) -> Result<()> {
        let params = serde_json::json!({ "title": title, "ai_screenshot": ai_screenshot });
        let _ = self.call("run_markdown_choice", Some(params))?;
        Ok(())
    }

    pub fn list_recent(&mut self, limit: usize) -> Result<Vec<String>> {
        let params = serde_json::json!({ "limit": limit });
        let value = self.call("list_recent", Some(params))?;
        let parsed: RecentResult = serde_json::from_value(value).context("decode list_recent")?;
        Ok(parsed.ids)
    }

    pub fn show_usage_stats(&mut self, action_id: &str) -> Result<()> {
        let params = serde_json::json!({ "id": action_id });
        let _ = self.call("show_usage_stats", Some(params))?;
        Ok(())
    }

    pub fn get_prefs(&mut self) -> Result<Prefs> {
        let value = self.call("get_prefs", None)?;
        serde_json::from_value(value).context("decode prefs")
    }

    pub fn set_show_on_startup(&mut self, enabled: bool) -> Result<Prefs> {
        let params = serde_json::json!({ "enabled": enabled });
        let value = self.call("set_show_on_startup", Some(params))?;
        serde_json::from_value(value).context("decode prefs")
    }

    pub fn set_ui_theme(&mut self, theme: &str) -> Result<Prefs> {
        let params = serde_json::json!({ "theme": theme });
        let value = self.call("set_ui_theme", Some(params))?;
        serde_json::from_value(value).context("decode prefs")
    }

    pub fn set_sort_mode(&mut self, mode: &str) -> Result<Prefs> {
        let params = serde_json::json!({ "mode": mode });
        let value = self.call("set_sort_mode", Some(params))?;
        serde_json::from_value(value).context("decode prefs")
    }

    pub fn shutdown(&mut self) -> Result<()> {
        let _ = self.call("shutdown", None)?;
        Ok(())
    }

    pub fn icons_bootstrap(&mut self) -> Result<crate::icons_model::IconsSnapshot> {
        let value = self.call("icons_bootstrap", None)?;
        serde_json::from_value(value).context("decode icons_bootstrap")
    }

    pub fn icons_open(&mut self, path: &str) -> Result<crate::icons_model::IconsSnapshot> {
        let params = serde_json::json!({ "path": path });
        let value = self.call("icons_open", Some(params))?;
        serde_json::from_value(value).context("decode icons_open")
    }

    pub fn icons_refresh(&mut self) -> Result<crate::icons_model::IconsSnapshot> {
        let value = self.call("icons_refresh", None)?;
        serde_json::from_value(value).context("decode icons_refresh")
    }

    pub fn icons_set_prefs(&mut self, params: Value) -> Result<crate::icons_model::IconsSnapshot> {
        let value = self.call("icons_set_prefs", Some(params))?;
        serde_json::from_value(value).context("decode icons_set_prefs")
    }

    pub fn icons_toggle_favorites(
        &mut self,
        ids: &[String],
    ) -> Result<crate::icons_model::IconsSnapshot> {
        let params = serde_json::json!({ "ids": ids });
        let value = self.call("icons_toggle_favorites", Some(params))?;
        serde_json::from_value(value).context("decode icons_toggle_favorites")
    }

    pub fn icons_delete(&mut self, ids: &[String]) -> Result<crate::icons_model::IconsSnapshot> {
        let params = serde_json::json!({ "ids": ids });
        let value = self.call("icons_delete", Some(params))?;
        serde_json::from_value(value).context("decode icons_delete")
    }

    pub fn icons_reveal(&mut self, path: &str) -> Result<()> {
        let params = serde_json::json!({ "path": path });
        let _ = self.call("icons_reveal", Some(params))?;
        Ok(())
    }

    pub fn icons_open_default(&mut self, path: &str) -> Result<()> {
        let params = serde_json::json!({ "path": path });
        let _ = self.call("icons_open_default", Some(params))?;
        Ok(())
    }

    pub fn icons_open_illustrator(&mut self, path: &str) -> Result<()> {
        let params = serde_json::json!({ "path": path });
        let _ = self.call("icons_open_illustrator", Some(params))?;
        Ok(())
    }

    pub fn icons_remember_selection(&mut self, ids: &[String]) -> Result<()> {
        let params = serde_json::json!({ "ids": ids });
        let _ = self.call("icons_remember_selection", Some(params))?;
        Ok(())
    }

    pub fn icons_launch_python(&mut self) -> Result<()> {
        let _ = self.call("icons_launch_python", None)?;
        Ok(())
    }

    pub fn icons_pick_folder(&mut self) -> Result<crate::icons_model::IconsSnapshot> {
        let value = self.call("icons_pick_folder", None)?;
        serde_json::from_value(value).context("decode icons_pick_folder")
    }

    pub fn icons_pin_current(&mut self) -> Result<crate::icons_model::IconsSnapshot> {
        let value = self.call("icons_pin_current", None)?;
        serde_json::from_value(value).context("decode icons_pin_current")
    }

    pub fn icons_unpin_current(&mut self) -> Result<crate::icons_model::IconsSnapshot> {
        let value = self.call("icons_unpin_current", None)?;
        serde_json::from_value(value).context("decode icons_unpin_current")
    }

    pub fn icons_manage_pinned(&mut self) -> Result<crate::icons_model::IconsSnapshot> {
        let value = self.call("icons_manage_pinned", None)?;
        serde_json::from_value(value).context("decode icons_manage_pinned")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prefs {
    #[serde(default = "default_show_on_startup")]
    pub show_on_startup: bool,
    #[serde(default = "default_theme")]
    pub ui_theme: String,
    #[serde(default = "default_sort_mode")]
    pub sort_mode: String,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            show_on_startup: true,
            ui_theme: "light".into(),
            sort_mode: "menu".into(),
        }
    }
}

fn default_show_on_startup() -> bool {
    true
}
fn default_theme() -> String {
    "light".into()
}
fn default_sort_mode() -> String {
    "menu".into()
}

impl Prefs {
    pub fn dark(&self) -> bool {
        self.ui_theme.eq_ignore_ascii_case("dark")
    }

    pub fn newest_first(&self) -> bool {
        self.sort_mode.eq_ignore_ascii_case("newest")
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct RunActionResult {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub recent: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct RecentResult {
    #[serde(default)]
    ids: Vec<String>,
}
