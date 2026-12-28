//! The Transform panel (`Window › Transform`, Ctrl+T, P-050): numerical Scale, Rotate,
//! Skew H/V, Offset X/Y, Copies, Apply, Duplicate & Transform, and Reset Transform.

use crate::a11y::Named;
use crate::app::App;
use crate::icons::Icon;
use crate::panels::linked_scale;
use crate::theme::{FORM_LABEL_DOCK, T, Type, form_row, text};
use anicraft_engine::geom::{Affine, Vec2};
use serde_json::json;

/// Persistent UI fields for the Transform panel.
#[derive(Clone, Debug)]
pub struct TransformState {
    pub scale_x: f32,
    pub scale_y: f32,
    pub constrain: bool,
    pub rotate: f32,
    pub skew_x: f32,
    pub skew_y: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub copies: u32,
}

impl Default for TransformState {
    fn default() -> Self {
        Self {
            scale_x: 100.0,
            scale_y: 100.0,
            constrain: true,
            rotate: 0.0,
            skew_x: 0.0,
            skew_y: 0.0,
            offset_x: 0.0,
            offset_y: 0.0,
            copies: 1,
        }
    }
}

impl TransformState {
    pub fn reset_fields(&mut self) {
        let keep_lock = self.constrain;
        *self = Self::default();
        self.constrain = keep_lock;
    }
}

pub fn panel(app: &mut App, ui: &mut egui::Ui) {
    let selected = !app.s.selection.is_empty();
    let origin_mode = app.s.style.transform_origin;
    let first_el = app.s.selected_elements().into_iter().next().map(|(_, e)| e);

    ui.vertical(|ui| {
        if let Some(el) = first_el {
            let d = el.transform.decompose();
            let skew_deg = d.skew.atan().to_degrees();
            let cur = format!(
                "{:.0}% × {:.0}% · {:.1}° · {:.1}°",
                d.sx * 100.0,
                d.sy * 100.0,
                d.rotation.to_degrees(),
                skew_deg
            );
            ui.label(text(Type::Caption, tr!("Current: {cur}", cur = cur)));
            ui.add_space(4.0);
        } else {
            ui.label(text(Type::Caption, tr!("Select an object to transform or duplicate")));
            ui.add_space(4.0);
        }

        let mut apply_now = false;
        let mut dup_now = false;
        let mut reset_selection = false;
        let mut zero_fields = false;

        {
            let st = &mut app.transform_panel;
            let (sx0, sy0) = (st.scale_x, st.scale_y);
            let percent = |v: f64, _: std::ops::RangeInclusive<usize>| {
                if (v - v.round()).abs() < 0.05 { format!("{v:.0}") } else { format!("{v:.1}") }
            };

            form_row(ui, FORM_LABEL_DOCK, tr!("Scale"), |ui| {
                let a = ui
                    .add(
                        egui::DragValue::new(&mut st.scale_x)
                            .prefix("W ")
                            .suffix(" %")
                            .speed(0.5)
                            .range(-1000.0..=1000.0)
                            .max_decimals(1)
                            .custom_formatter(percent),
                    )
                    .named(tr!("Transform Scale Width"));
                let b = ui
                    .add(
                        egui::DragValue::new(&mut st.scale_y)
                            .prefix("H ")
                            .suffix(" %")
                            .speed(0.5)
                            .range(-1000.0..=1000.0)
                            .max_decimals(1)
                            .custom_formatter(percent),
                    )
                    .named(tr!("Transform Scale Height"));
                let lock = crate::timeline::icon_button_wide(
                    ui,
                    tr!("Constrain proportions"),
                    Some(st.constrain),
                    if st.constrain { Icon::Lock } else { Icon::Unlock },
                    20.0,
                );
                if lock.clicked() {
                    st.constrain = !st.constrain;
                }
                if (a.changed() || b.changed()) && st.constrain {
                    (st.scale_x, st.scale_y) = linked_scale((sx0, sy0), (st.scale_x, st.scale_y), a.changed());
                }
            });

            form_row(ui, FORM_LABEL_DOCK, tr!("Rotate"), |ui| {
                ui.add(egui::DragValue::new(&mut st.rotate).suffix("°").speed(0.5).range(-360.0..=360.0).max_decimals(1))
                    .named(tr!("Transform Rotate Angle"));
            });

            form_row(ui, FORM_LABEL_DOCK, tr!("Skew"), |ui| {
                ui.add(
                    egui::DragValue::new(&mut st.skew_x)
                        .prefix("H ")
                        .suffix("°")
                        .speed(0.5)
                        .range(-89.0..=89.0)
                        .max_decimals(1),
                )
                .named(tr!("Transform Skew Horizontal"));
                ui.add(
                    egui::DragValue::new(&mut st.skew_y)
                        .prefix("V ")
                        .suffix("°")
                        .speed(0.5)
                        .range(-89.0..=89.0)
                        .max_decimals(1),
                )
                .named(tr!("Transform Skew Vertical"));
            });

            form_row(ui, FORM_LABEL_DOCK, tr!("Move"), |ui| {
                ui.add(egui::DragValue::new(&mut st.offset_x).prefix("X ").suffix(" px").speed(1.0).max_decimals(1))
                    .named(tr!("Transform Move X"));
                ui.add(egui::DragValue::new(&mut st.offset_y).prefix("Y ").suffix(" px").speed(1.0).max_decimals(1))
                    .named(tr!("Transform Move Y"));
            });

            form_row(ui, FORM_LABEL_DOCK, tr!("Copies"), |ui| {
                ui.add(egui::DragValue::new(&mut st.copies).speed(0.2).range(1..=50).clamp_existing_to_range(true))
                    .on_hover_text(tr!("Number of stepped duplicates to create"))
                    .named(tr!("Duplicate copies"));
                ui.label(text(Type::Caption, crate::i18n::t(origin_label(origin_mode))));
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(selected, egui::Button::new(tr!("Apply")).fill(T.accent))
                    .on_hover_text(tr!("Apply scale, rotation, skew and offset to the selection"))
                    .named(tr!("Apply transform"))
                    .clicked()
                {
                    apply_now = true;
                }
                if ui
                    .add_enabled(selected, egui::Button::new(tr!("Duplicate")))
                    .on_hover_text(tr!("Create stepped copies applying this transform to each copy"))
                    .named(tr!("Duplicate and Transform"))
                    .clicked()
                {
                    dup_now = true;
                }
                if ui
                    .add_enabled(selected, egui::Button::new(tr!("Reset")))
                    .on_hover_text(tr!("Clear scale, rotation and skew on the selection (Ctrl+Shift+Z)"))
                    .named(tr!("Reset transform"))
                    .clicked()
                {
                    reset_selection = true;
                }
                if ui
                    .button(tr!("100% / 0°"))
                    .on_hover_text(tr!("Reset panel fields to identity"))
                    .named(tr!("Clear transform fields"))
                    .clicked()
                {
                    zero_fields = true;
                }
            });
        }

        if zero_fields {
            app.transform_panel.reset_fields();
        }
        if reset_selection {
            app.request("modify.remove_transform", json!({}));
        }
        if apply_now {
            apply_transform(app);
        }
        if dup_now {
            let st = app.transform_panel.clone();
            app.request(
                "modify.duplicate_and_transform",
                json!({
                    "sx": st.scale_x / 100.0,
                    "sy": st.scale_y / 100.0,
                    "rotate": st.rotate,
                    "skew_x": st.skew_x,
                    "skew_y": st.skew_y,
                    "tx": st.offset_x,
                    "ty": st.offset_y,
                    "copies": st.copies,
                }),
            );
        }
    });
}

fn apply_transform(app: &mut App) {
    let st = app.transform_panel.clone();
    let Ok(lin) = anicraft_engine::linear_matrix(
        st.scale_x / 100.0,
        st.scale_y / 100.0,
        st.rotate,
        st.skew_x,
        st.skew_y,
    ) else {
        app.status_err(tr!("The transform would collapse the artwork"));
        return;
    };
    let anchor = app
        .s
        .transformation_point()
        .filter(|(_, own)| *own)
        .map(|(at, _)| at)
        .unwrap_or_else(|| {
            let b = app.s.selection_bounds();
            if b.is_empty() { Vec2::ZERO } else { b.center() }
        });
    let origin = app.s.style.transform_origin;
    if origin == anicraft_engine::TransformOrigin::Selection {
        let m = Affine::translate(st.offset_x, st.offset_y)
            .mul(&Affine::translate(anchor.x, anchor.y))
            .mul(&lin)
            .mul(&Affine::translate(-anchor.x, -anchor.y));
        app.request("modify.transform", json!({"a": m.m[0], "b": m.m[1], "c": m.m[2], "d": m.m[3], "e": m.m[4], "f": m.m[5], "origin": "selection"}));
    } else {
        // Group scale/rot/skew about each object's own origin plus translation in one gesture.
        let m = lin;
        app.request(
            "modify.transform",
            json!({"a": m.m[0], "b": m.m[1], "c": m.m[2], "d": m.m[3], "e": 0.0, "f": 0.0, "origin": origin.key()}),
        );
        if st.offset_x.abs() > 1e-4 || st.offset_y.abs() > 1e-4 {
            app.request("element.translate", json!({"dx": st.offset_x, "dy": st.offset_y}));
        }
    }
}

fn origin_label(m: anicraft_engine::TransformOrigin) -> &'static str {
    match m {
        anicraft_engine::TransformOrigin::Selection => tr_noop!("About selection"),
        anicraft_engine::TransformOrigin::Registration => tr_noop!("About registration"),
        anicraft_engine::TransformOrigin::Center => tr_noop!("About center"),
    }
}
