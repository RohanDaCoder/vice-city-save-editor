//! Application state: top bar, tab navigation, open/save, update banner.

use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError};

use eframe::egui::{self, Color32, Context, Ui};
use vcsave::SaveFile;

use crate::status::Status;
use crate::update::{spawn_update_check, UpdateReply, UpdateState};
use crate::views::{self, Tab};

/// The egui application.
pub struct SaveEditorApp {
    /// Path of the save file being edited.
    path: String,
    /// The parsed save, if one is loaded.
    save: Option<SaveFile>,
    /// Status line contents.
    status: Status,
    /// Whether unsaved edits exist.
    dirty: bool,
    /// Active editor tab.
    tab: Tab,
    /// Update check outcome.
    update_state: UpdateState,
    /// Channel carrying the background update reply.
    update_rx: Option<Receiver<UpdateReply>>,
}

impl SaveEditorApp {
    /// Creates the app and starts the background update check.
    pub fn new(cc: &eframe::CreationContext<'_>) -> SaveEditorApp {
        let update_rx = spawn_update_check(&cc.egui_ctx);
        SaveEditorApp {
            path: String::new(),
            save: None,
            status: Status::Idle,
            dirty: false,
            tab: Tab::Player,
            update_state: UpdateState::Pending,
            update_rx: Some(update_rx),
        }
    }

    /// Consumes the background update reply once it arrives.
    fn poll_update(&mut self) {
        let Some(receiver) = &self.update_rx else {
            return;
        };
        match receiver.try_recv() {
            Ok(Ok(Some(update))) => {
                self.update_state = UpdateState::Available {
                    version: update.version,
                    url: update.html_url,
                    dismissed: false,
                };
                self.update_rx = None;
            }
            Ok(Ok(None)) => {
                self.update_state = UpdateState::UpToDate;
                self.update_rx = None;
            }
            Ok(Err(err)) => {
                self.update_state = UpdateState::Failed(err);
                self.update_rx = None;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.update_rx = None,
        }
    }

    /// Opens the first file dragged onto the window.
    fn poll_dropped_files(&mut self, ctx: &Context) {
        let dropped = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .find_map(|file| file.path.clone())
        });
        if let Some(path) = dropped {
            self.load(&path);
        }
    }

    /// Loads a save file into the editor.
    fn load(&mut self, path: &Path) {
        self.path = path.display().to_string();
        match SaveFile::open(path) {
            Ok(save) => {
                self.status = if save.checksum_ok() {
                    Status::Info(format!(
                        "loaded {} ({} — checksum OK)",
                        self.path,
                        save.platform()
                            .map_or("unknown layout", vcsave::Platform::name)
                    ))
                } else {
                    Status::Error(
                        "loaded, but the stored checksum does not match; \
                         saving will recompute it"
                            .to_string(),
                    )
                };
                self.save = Some(save);
                self.dirty = false;
            }
            Err(err) => {
                self.save = None;
                self.status = Status::Error(format!("{}: {err}", self.path));
            }
        }
    }

    /// Writes the edited save back to `path` with a fresh checksum.
    fn save_now(&mut self) {
        let Some(save) = &self.save else {
            self.status = Status::Error("no save is loaded".to_string());
            return;
        };
        if self.path.trim().is_empty() {
            self.status = Status::Error("no file path set".to_string());
            return;
        }
        let path = std::path::PathBuf::from(self.path.trim());
        match save.save_to(&path) {
            Ok(()) => {
                self.dirty = false;
                self.status = Status::Info(format!("saved {}", path.display()));
            }
            Err(err) => self.status = Status::Error(format!("{}: {err}", path.display())),
        }
    }

    /// The dismissible "new version available" banner, if any.
    fn update_banner(&mut self, ctx: &Context) {
        let banner = match &self.update_state {
            UpdateState::Available {
                version,
                url,
                dismissed: false,
            } => Some((version.clone(), url.clone())),
            _ => None,
        };
        if let Some((version, url)) = banner {
            egui::TopBottomPanel::top("update_banner").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(
                        Color32::from_rgb(0x2E, 0x86, 0xDE),
                        format!("A new version ({version}) is available."),
                    );
                    ui.hyperlink_to("Download", &url);
                    if ui.small_button("Dismiss").clicked() {
                        self.update_state = UpdateState::Available {
                            version,
                            url,
                            dismissed: true,
                        };
                    }
                });
            });
        }
    }

    /// Path field, Open/Save buttons and the tab strip.
    fn top_bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("Save file:");
            let edit = ui.add(
                egui::TextEdit::singleline(&mut self.path)
                    .desired_width(f32::INFINITY)
                    .hint_text("path to a GTAVCsf*.b file, or drag one onto this window"),
            );
            if edit.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                let target = std::path::PathBuf::from(self.path.trim());
                self.load(&target);
            }
            if ui.button("Open").clicked() {
                let target = std::path::PathBuf::from(self.path.trim());
                self.load(&target);
            }
            let save_enabled = self.save.is_some();
            if ui
                .add_enabled(save_enabled, egui::Button::new("Save"))
                .clicked()
            {
                self.save_now();
            }
            if let Some(save) = &self.save {
                let platform = save
                    .platform()
                    .map_or_else(|_| String::new(), |platform| platform.to_string());
                if !platform.is_empty() {
                    ui.weak(platform);
                }
            }
            if self.dirty {
                ui.colored_label(Color32::from_rgb(0xD0, 0x7B, 0x0E), "unsaved changes");
            }
        });
        ui.horizontal(|ui| {
            for (tab, label) in Tab::ALL {
                let selected = self.tab == tab;
                if ui.selectable_label(selected, label).clicked() {
                    self.tab = tab;
                }
            }
            let (color, text) = match &self.status {
                Status::Idle => (ui.style().visuals.weak_text_color(), String::new()),
                Status::Info(text) => (Color32::from_rgb(0x37, 0x8B, 0x37), text.clone()),
                Status::Error(text) => (Color32::from_rgb(0xC0, 0x39, 0x2B), text.clone()),
            };
            if !text.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.colored_label(color, text);
                });
            }
        });
    }

    /// The active editor tab for a loaded save.
    fn editor(&mut self, ui: &mut Ui) {
        let Self {
            save,
            status,
            dirty,
            tab,
            ..
        } = self;
        if let Some(save) = save.as_mut() {
            views::show(ui, save, status, dirty, *tab);
        }
    }

    /// The welcome screen shown when no save is loaded.
    fn welcome(&self, ui: &mut Ui) {
        ui.heading("Vice City Save Editor");
        ui.add_space(8.0);
        ui.label("No save loaded.");
        ui.add_space(8.0);
        ui.label("Type the path to a GTAVCsf*.b file above (or paste it),");
        ui.label("then press Enter or click Open. You can also drag the");
        ui.label("file onto this window. Mobile saves (GTA3sf*.b from the");
        ui.label("Android/iOS 10th-anniversary ports) open the same way.");
        ui.add_space(12.0);
        ui.weak(format!(
            "vcse-gui {} — clean-room Rust implementation",
            env!("CARGO_PKG_VERSION")
        ));
        ui.hyperlink_to(
            "github.com/RohanDaCoder/vice-city-save-editor",
            "https://github.com/RohanDaCoder/vice-city-save-editor",
        );
        ui.add_space(12.0);
        ui.label("About updates: this app checks GitHub releases once at");
        ui.label("startup (semver) and never blocks on the network.");
        match &self.update_state {
            UpdateState::UpToDate => {
                ui.colored_label(
                    Color32::from_rgb(0x37, 0x8B, 0x37),
                    "you are running the latest version",
                );
            }
            UpdateState::Failed(_) => {
                ui.weak("update check unavailable (offline?)");
            }
            _ => {}
        }
    }
}

impl eframe::App for SaveEditorApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.poll_update();
        self.poll_dropped_files(ctx);
        self.update_banner(ctx);
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| self.top_bar(ui));
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.save.is_some() {
                self.editor(ui);
            } else {
                self.welcome(ui);
            }
        });
    }
}
