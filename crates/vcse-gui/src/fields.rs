//! Shared UI row macros used by every editor view.
//!
//! The macros expand `$crate::egui` and `$crate::status::Status`, so view
//! modules need no specific imports to use them. They must be called inside
//! an [`egui::Grid`] and take the `&mut vcsave::SaveFile`, `&mut Status`
//! and `&mut bool` (dirty flag) that every view receives.

/// Renders a `label` plus an editable numeric field for one save field.
///
/// `$get` and `$set` are `SaveFile` method names without parentheses.
#[macro_export]
macro_rules! row {
    ($ui:expr, $save:expr, $status:expr, $dirty:expr, $label:expr, $get:ident, $set:ident) => {{
        $ui.strong($label);
        match $save.$get() {
            Ok(mut value) => {
                let response = $ui.add($crate::egui::DragValue::new(&mut value));
                if response.changed() {
                    match $save.$set(value) {
                        Ok(()) => *$dirty = true,
                        Err(err) => *$status = $crate::status::Status::Error(err.to_string()),
                    }
                }
            }
            Err(err) => {
                $ui.weak(format!("unreadable ({err})"));
            }
        }
        $ui.end_row();
    }};
}

/// Like [`row!`], but clamps the edited value to `$range`.
#[macro_export]
macro_rules! row_range {
    ($ui:expr, $save:expr, $status:expr, $dirty:expr, $label:expr, $get:ident, $set:ident, $range:expr) => {{
        $ui.strong($label);
        match $save.$get() {
            Ok(mut value) => {
                let drag = $crate::egui::DragValue::new(&mut value).range($range);
                let response = $ui.add(drag);
                if response.changed() {
                    match $save.$set(value) {
                        Ok(()) => *$dirty = true,
                        Err(err) => *$status = $crate::status::Status::Error(err.to_string()),
                    }
                }
            }
            Err(err) => {
                $ui.weak(format!("unreadable ({err})"));
            }
        }
        $ui.end_row();
    }};
}

/// Renders a checkbox bound to one on/off save field.
#[macro_export]
macro_rules! check {
    ($ui:expr, $save:expr, $status:expr, $dirty:expr, $label:expr, $get:ident, $set:ident) => {{
        match $save.$get() {
            Ok(mut value) => {
                if $ui
                    .checkbox(&mut value, $label)
                    .on_disabled_hover_text("unavailable in this save")
                    .changed()
                {
                    match $save.$set(value) {
                        Ok(()) => *$dirty = true,
                        Err(err) => *$status = $crate::status::Status::Error(err.to_string()),
                    }
                }
            }
            Err(err) => {
                $ui.label($label);
                $ui.weak(format!("unreadable ({err})"));
            }
        }
    }};
}
