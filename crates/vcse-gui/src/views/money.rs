//! Money tab: cash, displayed cash and hidden packages.

use eframe::egui;
use vcsave::SaveFile;

use crate::row;
use crate::status::Status;

/// Renders the money tab.
pub fn show(ui: &mut egui::Ui, save: &mut SaveFile, status: &mut Status, dirty: &mut bool) {
    egui::Grid::new("money")
        .min_col_width(190.0)
        .striped(true)
        .show(ui, |ui| {
            row!(ui, save, status, dirty, "Money", money, set_money);
            row!(
                ui,
                save,
                status,
                dirty,
                "Displayed money",
                displayed_money,
                set_displayed_money
            );
            row!(
                ui,
                save,
                status,
                dirty,
                "Hidden packages collected",
                hidden_packages_collected,
                set_hidden_packages_collected
            );
            row!(
                ui,
                save,
                status,
                dirty,
                "Hidden packages total",
                hidden_packages_total,
                set_hidden_packages_total
            );
        });

    ui.add_space(8.0);
    ui.weak(
        "The game recomputes the displayed money when it next saves; \
             editing both fields keeps them consistent.",
    );
}
