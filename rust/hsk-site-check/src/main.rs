//! GUI + CLI entry for hsk-site-check.

use std::env;
use std::io::{self, IsTerminal, Write};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use eframe::egui;
use hsk_site_check::{analyze, DEFAULT_URL};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if should_run_cli(&args) {
        let url = cli_url(&args);
        run_cli(&url);
        return;
    }
    let initial_url = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| DEFAULT_URL.to_string());
    if let Err(err) = run_gui(initial_url) {
        eprintln!("GUI error: {err}");
        std::process::exit(1);
    }
}

fn should_run_cli(args: &[String]) -> bool {
    if args.iter().any(|a| a == "--cli" || a == "-c") {
        return true;
    }
    if args.iter().any(|a| a == "--gui" || a == "-g") {
        return false;
    }
    // Bare URL → CLI for a quick report from the shell.
    if args
        .iter()
        .any(|a| !a.starts_with('-') && (a.contains('.') || a.contains("://")))
    {
        return true;
    }
    // No TTY (piped) → CLI with default URL.
    if !io::stdout().is_terminal() && args.is_empty() {
        return true;
    }
    false
}

fn cli_url(args: &[String]) -> String {
    args.iter()
        .find(|a| !a.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| DEFAULT_URL.to_string())
}

fn run_cli(url: &str) {
    match analyze(url) {
        Ok(report) => {
            println!("{}", report.report_text);
        }
        Err(err) => {
            eprintln!("❌ {err}");
            std::process::exit(1);
        }
    }
}

fn run_gui(initial_url: String) -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([720.0, 560.0])
            .with_title("HSK Site Check"),
        ..Default::default()
    };
    eframe::run_native(
        "HSK Site Check",
        options,
        Box::new(|_cc| Ok(Box::new(App::new(initial_url)))),
    )
}

struct App {
    url: String,
    report: String,
    status: String,
    busy: bool,
    rx: Option<Receiver<Result<String, String>>>,
}

impl App {
    fn new(url: String) -> Self {
        Self {
            url,
            report: String::new(),
            status: "Enter a URL and click Check.".into(),
            busy: false,
            rx: None,
        }
    }

    fn start_check(&mut self) {
        if self.busy {
            return;
        }
        let url = self.url.clone();
        let (tx, rx) = mpsc::channel();
        self.busy = true;
        self.status = "Checking…".into();
        self.rx = Some(rx);
        thread::spawn(move || {
            let result = analyze(&url).map(|r| r.report_text).map_err(|e| e);
            let _ = tx.send(result);
        });
    }

    fn poll_result(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.rx else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(text)) => {
                self.report = text;
                self.status = "Done.".into();
                self.busy = false;
                self.rx = None;
            }
            Ok(Err(err)) => {
                self.report.clear();
                self.status = format!("Error: {err}");
                self.busy = false;
                self.rx = None;
            }
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.status = "Check failed (worker stopped).".into();
                self.busy = false;
                self.rx = None;
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_result(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Site blocking check");
            ui.label("Runs DNS, TCP, TLS, HTTP, and traceroute from this computer.");
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label("URL:");
                let edit = ui.add_enabled(
                    !self.busy,
                    egui::TextEdit::singleline(&mut self.url).desired_width(420.0),
                );
                if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.start_check();
                }
                if ui
                    .add_enabled(!self.busy, egui::Button::new("Check"))
                    .clicked()
                {
                    self.start_check();
                }
            });

            ui.label(&self.status);
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.report.is_empty(), egui::Button::new("Copy"))
                    .clicked()
                {
                    ui.ctx().copy_text(self.report.clone());
                    self.status = "Copied to clipboard.".into();
                }
                if ui
                    .add_enabled(!self.report.is_empty(), egui::Button::new("Save"))
                    .clicked()
                {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("site-check-report.txt")
                        .add_filter("Text", &["txt"])
                        .save_file()
                    {
                        match std::fs::File::create(&path).and_then(|mut f| {
                            f.write_all(self.report.as_bytes())?;
                            Ok(())
                        }) {
                            Ok(()) => self.status = format!("Saved: {}", path.display()),
                            Err(err) => self.status = format!("Save failed: {err}"),
                        }
                    }
                }
            });

            ui.add_space(6.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(egui::RichText::new(&self.report).monospace())
                            .wrap()
                            .selectable(true),
                    );
                });
        });
    }
}
