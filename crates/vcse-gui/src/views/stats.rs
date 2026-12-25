//! Stats tab: a scrollable, editable list of every statistics field.

use eframe::egui;
use vcsave::{SaveFile, StatValue, STATS_FIELDS};

use crate::status::Status;

/// Renders the stats tab.
pub fn show(ui: &mut egui::Ui, save: &mut SaveFile, status: &mut Status, dirty: &mut bool) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Grid::new("stats")
                .min_col_width(280.0)
                .striped(true)
                .show(ui, |ui| {
                    for field in STATS_FIELDS {
                        ui.label(field.label);
                        match save.stat(field.name) {
                            Ok(StatValue::U32(mut value)) => {
                                if ui
                                    .add(egui::DragValue::new(&mut value).speed(0.1))
                                    .changed()
                                {
                                    apply(save, field.name, StatValue::U32(value), status, dirty);
                                }
                            }
                            Ok(StatValue::I32(mut value)) => {
                                if ui
                                    .add(egui::DragValue::new(&mut value).speed(0.1))
                                    .changed()
                                {
                                    apply(save, field.name, StatValue::I32(value), status, dirty);
                                }
                            }
                            Ok(StatValue::F32(mut value)) => {
                                if ui.add(egui::DragValue::new(&mut value)).changed() {
                                    apply(save, field.name, StatValue::F32(value), status, dirty);
                                }
                            }
                            Err(err) => {
                                ui.weak(format!("unreadable ({err})"));
                            }
                        }
                        ui.end_row();
                    }
                });
        });
}

/// Applies one stats edit and reports failures on the status line.
fn apply(save: &mut SaveFile, name: &str, value: StatValue, status: &mut Status, dirty: &mut bool) {
    match save.set_stat(name, value) {
        Ok(()) => *dirty = true,
        Err(err) => *status = Status::Error(format!("{name}: {err}")),
    }
}
