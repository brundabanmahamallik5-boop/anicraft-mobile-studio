//! The Info panel (`Window › Info`, Ctrl+I, P-050): live cursor stage coordinates, sampled pixel
//! RGBA / hex under the pointer, selection bounds, and stage properties.
//!
//! Pixel sampling runs only while the panel is visible on screen and is cached by
//! `(revision, frame, rounded x, rounded y)` so mobile FPS stays unaffected.

use crate::app::App;
use crate::theme::{FORM_LABEL_DOCK, SQUARE, T, Type, form_row, text, to_color32};
use anicraft_engine::doc::Rgba;
use anicraft_engine::geom::Vec2;

/// Cached sample under the pointer so moving sub-pixel or holding still does zero work.
#[derive(Clone, Debug, Default)]
pub struct InfoState {
    last_key: Option<(u64, u32, i32, i32)>,
    last_rgb: Option<[u8; 3]>,
}

pub fn panel(app: &mut App, ui: &mut egui::Ui) {
    let cursor = app.cursor_stage;
    let rgb = cursor.and_then(|pos| {
        let qx = pos.x.round().clamp(-1e6, 1e6) as i32;
        let qy = pos.y.round().clamp(-1e6, 1e6) as i32;
        let key = (app.s.revision, app.s.frame, qx, qy);
        if app.info_panel.last_key != Some(key) {
            app.info_panel.last_rgb = anicraft_engine::sample_at(&app.s, Vec2::new(pos.x, pos.y), 1.0).ok();
            app.info_panel.last_key = Some(key);
        }
        app.info_panel.last_rgb
    });

    ui.vertical(|ui| {
        // Color swatch + RGBA + hex under pointer.
        form_row(ui, FORM_LABEL_DOCK, tr!("Color"), |ui| {
            let [r, g, b] = rgb.unwrap_or([0, 0, 0]);
            let a = if rgb.is_some() { 255_u8 } else { 0_u8 };
            let (swatch, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
            let fill = if rgb.is_some() {
                to_color32(Rgba::new(f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0, 1.0))
            } else {
                T.field
            };
            ui.painter().rect_filled(swatch, SQUARE, fill);
            ui.painter().rect_stroke(swatch, SQUARE, egui::Stroke::new(1.0, T.border), egui::StrokeKind::Inside);
            if rgb.is_some() {
                let hex = format!("#{r:02X}{g:02X}{b:02X}"); // i18n-exempt: CSS hex color literal
                let readout = format!("{hex}  R {r} G {g} B {b} A {a}");
                ui.label(text(Type::Data, readout));
            } else {
                ui.label(text(Type::Data, tr!("—")));
            }
        });

        let unit = app.s.doc.stage.unit;
        form_row(ui, FORM_LABEL_DOCK, tr!("Cursor"), |ui| {
            if let Some(pos) = cursor {
                let coords = format!("X {}   Y {} {}", unit.format_value(pos.x), unit.format_value(pos.y), unit.short()); // i18n-exempt: numeric coordinate pair
                ui.label(text(Type::Data, coords));
            } else {
                let empty = "X —   Y —"; // i18n-exempt: empty numeric coordinate pair
                ui.label(text(Type::Data, empty));
            }
        });

        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);

        let sb = app.s.selection_bounds();
        form_row(ui, FORM_LABEL_DOCK, tr!("Selection"), |ui| {
            if !sb.is_empty() {
                let dims = format!("W {}   H {} {}", unit.format_value(sb.width()), unit.format_value(sb.height()), unit.short()); // i18n-exempt: numeric box dimensions
                ui.label(text(Type::Data, dims));
            } else {
                ui.label(text(Type::Caption, tr!("None")));
            }
        });
        if !sb.is_empty() {
            form_row(ui, FORM_LABEL_DOCK, tr!("Origin"), |ui| {
                let orig = format!("X {}   Y {} {}", unit.format_value(sb.min.x), unit.format_value(sb.min.y), unit.short()); // i18n-exempt: numeric origin pair
                ui.label(text(Type::Data, orig));
            });
        }

        ui.add_space(4.0);
        let stage = &app.s.doc.stage;
        form_row(ui, FORM_LABEL_DOCK, tr!("Stage"), |ui| {
            let fps_s = format!("{:.0}", stage.fps);
            if unit == anicraft_engine::doc::RulerUnit::Px {
                ui.label(text(Type::Data, tr!("{w} × {h} · {fps} fps", w = stage.width, h = stage.height, fps = fps_s)));
            } else {
                let dims = format!("{} × {}{} · {fps_s} fps", unit.format_value(stage.width as f32), unit.format_value(stage.height as f32), unit.suffix());
                // i18n-exempt: physical stage dimensions and fps readout
                ui.label(text(Type::Data, dims));
            }
        });
    });
}
