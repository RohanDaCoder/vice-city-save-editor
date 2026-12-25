//! Application state: file drop, tabs, edit status, download button.

use eframe::egui::{self, Color32, Context, Ui};
use vcsave::SaveFile;

use crate::views::{self, Tab};

/// The browser save editor.
pub struct SaveEditorWeb {
    /// The parsed save, if one was dropped onto the page.
    save: Option<SaveFile>,
    /// Original file name of the loaded save.
    filename: String,
    /// Status line.
    status: String,
    /// Whether the status is an error.
    status_is_error: bool,
    /// Whether unsaved (undownloaded) edits exist.
    dirty: bool,
    /// Active tab.
    tab: Tab,
}

impl SaveEditorWeb {
    /// Creates the app; no file is loaded until one is dropped.
    pub fn new() -> SaveEditorWeb {
        SaveEditorWeb {
            save: None,
            filename: String::new(),
            status: String::new(),
            status_is_error: false,
            dirty: false,
            tab: Tab::Overview,
        }
    }

    fn set_status(&mut self, error: bool, text: impl Into<String>) {
        self.status = text.into();
        self.status_is_error = error;
    }

    fn load_bytes(&mut self, name: &str, bytes: &[u8]) {
        match SaveFile::from_bytes(bytes) {
            Ok(save) => {
                let platform = save
                    .platform()
                    .map_or_else(|err| format!("unknown ({err})"), |p| p.to_string());
                let checksum = if save.checksum_ok() {
                    "checksum OK"
                } else {
                    "stored checksum does not match; downloading will fix it"
                };
                self.set_status(
                    save.checksum_ok(),
                    format!("loaded {name} — {platform}, {checksum}"),
                );
                self.save = Some(save);
                self.filename = name.to_string();
                self.dirty = false;
            }
            Err(err) => {
                self.save = None;
                self.set_status(true, format!("{name}: {err}"));
            }
        }
    }

    fn poll_dropped_files(&mut self, ctx: &Context) {
        let dropped = ctx.input(|input| {
            input.raw.dropped_files.first().and_then(|file| {
                file.bytes
                    .as_ref()
                    .map(|bytes| (file.name.clone(), bytes.as_ref().to_vec()))
            })
        });
        if let Some((name, bytes)) = dropped {
            let name = if name.is_empty() {
                "save.b".to_string()
            } else {
                name
            };
            self.load_bytes(&name, &bytes);
        }
    }

    fn download(&mut self) {
        let Some(save) = &self.save else {
            return;
        };
        let filename = if self.filename.is_empty() {
            "GTAVCsf1.b".to_string()
        } else {
            self.filename.clone()
        };
        crate::download::trigger(&filename, &save.to_bytes());
        self.dirty = false;
        self.set_status(false, format!("offered {filename} as a download"));
    }

    fn top_bar(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Vice City Save Editor");
            ui.weak(format!("v{}", env!("CARGO_PKG_VERSION")));
            if let Some(save) = &self.save {
                if let Ok(platform) = save.platform() {
                    ui.label(format!("— {platform}"));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(
                        self.save.is_some(),
                        egui::Button::new("Download edited save"),
                    )
                    .clicked()
                {
                    self.download();
                }
                if self.dirty {
                    ui.colored_label(Color32::from_rgb(0xD0, 0x7B, 0x0E), "unsaved edits");
                }
            });
        });
        if !self.status.is_empty() {
            let color = if self.status_is_error {
                Color32::from_rgb(0xC0, 0x39, 0x2B)
            } else {
                Color32::from_rgb(0x37, 0x8B, 0x37)
            };
            ui.colored_label(color, &self.status);
        }
        ui.separator();
        ui.horizontal(|ui| {
            for (tab, label) in Tab::ALL {
                let selected = self.tab == tab;
                if ui.selectable_label(selected, label).clicked() {
                    self.tab = tab;
                }
            }
        });
    }

    fn welcome(ui: &mut Ui) {
        ui.add_space(24.0);
        ui.heading("Drop a save file onto this page");
        ui.add_space(8.0);
        ui.label("Supported: GTAVCsf*.b (PC retail and Steam) and the");
        ui.label("GTA3sf*.b files of the Android/iOS 10th-anniversary ports.");
        ui.add_space(12.0);
        ui.weak("Everything runs locally in your browser; nothing is uploaded.");
        ui.add_space(12.0);
        ui.hyperlink_to(
            "github.com/RohanDaCoder/vice-city-save-editor",
            "https://github.com/RohanDaCoder/vice-city-save-editor",
        );
    }
}

impl eframe::App for SaveEditorWeb {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.poll_dropped_files(ctx);
        egui::TopBottomPanel::top("top").show(ctx, |ui| self.top_bar(ui));
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.save.is_none() {
                Self::welcome(ui);
                return;
            }
            let Self {
                save,
                status,
                status_is_error,
                dirty,
                tab,
                ..
            } = self;
            let Some(save) = save.as_mut() else {
                return;
            };
            views::show(ui, save, status, status_is_error, dirty, *tab);
        });
    }
}
