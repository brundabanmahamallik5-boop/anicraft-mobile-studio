//! Modify › Bitmap › Trace Bitmap… (#463): Animate's dialog with live vector preview.
//! Colour threshold, minimum area, curve fit and corner threshold; OK runs one
//! `modify.trace_bitmap`, one undo step. What was entered last is offered again (view state).

use crate::a11y::Named;
use crate::app::App;
use crate::theme::{FORM_LABEL_DIALOG, T, Type, form_row, text, with_type};
use anicraft_engine::doc::{BitmapId, Document, Element, ElementId, ElementKind, LayerId, Paint, Pixels, Shape, evaluate};
use anicraft_engine::geom::{Affine, FillRule};
use anicraft_engine::render::{View, render};
use anicraft_engine::trace::{Corners, CurveFit, TraceSettings, trace};
use egui::{Key, StrokeKind, pos2, vec2};
use serde_json::json;
use std::sync::Arc;

/// Max dimension (pixels) used for live interactive preview tracing so mobile slider drags stay fluid.
const PREVIEW_TRACE_SIDE: u32 = 144;
/// Logical preview viewport size inside the dialog.
const PREVIEW_BOX_W: f32 = 280.0;
const PREVIEW_BOX_H: f32 = 110.0;

struct PreviewCache {
    bitmap: BitmapId,
    settings: TraceSettings,
    shapes: usize,
    size: [u32; 2],
    texture: Option<egui::TextureHandle>,
    error: Option<String>,
}

/// The dialog while it is open.
pub struct TraceDialog {
    pub values: TraceSettings,
    focus: bool,
    preview_on: bool,
    preview: Option<PreviewCache>,
}

/// Opens the dialog for the selection. Without a selected bitmap the engine says why instead.
pub fn open(app: &mut App) {
    if !has_bitmap(app) {
        app.request("modify.trace_bitmap", json!({}));
        return;
    }
    app.playing = false;
    app.trace = Some(TraceDialog { values: app.trace_last, focus: true, preview_on: true, preview: None });
}

/// Whether a placed bitmap (or a shape filled with one) is selected.
pub fn has_bitmap(app: &App) -> bool {
    use anicraft_engine::doc::{ElementKind, Paint};
    app.s.selected_elements().iter().any(|(_, e)| matches!(&e.kind, ElementKind::Shape(sh) if matches!(sh.fill, Some(Paint::Bitmap { .. }))))
}

fn selected_bitmap(app: &App) -> Option<(BitmapId, Arc<Pixels>)> {
    for (_, e) in app.s.selected_elements() {
        if let ElementKind::Shape(sh) = &e.kind
            && let Some(Paint::Bitmap { bitmap, .. }) = &sh.fill
            && let Some(b) = app.s.doc.bitmap(*bitmap)
            && let Some(px) = b.pixels()
        {
            return Some((*bitmap, px));
        }
    }
    None
}

fn preview_pixels(px: &Arc<Pixels>, settings: &TraceSettings) -> (Arc<Pixels>, TraceSettings) {
    let (w, h) = (px.width.max(1), px.height.max(1));
    let long = w.max(h);
    if long <= PREVIEW_TRACE_SIDE {
        return (Arc::clone(px), *settings);
    }
    let scale = PREVIEW_TRACE_SIDE as f32 / long as f32;
    let pw = ((w as f32 * scale).round() as u32).clamp(1, PREVIEW_TRACE_SIDE);
    let ph = ((h as f32 * scale).round() as u32).clamp(1, PREVIEW_TRACE_SIDE);
    let mut rgba = vec![0u8; pw as usize * ph as usize * 4];
    for py in 0..ph {
        let sy = ((py as usize * h as usize) / ph as usize).min(h as usize - 1);
        for px_i in 0..pw {
            let sx = ((px_i as usize * w as usize) / pw as usize).min(w as usize - 1);
            let src = (sy * w as usize + sx) * 4;
            let dst = (py as usize * pw as usize + px_i as usize) * 4;
            if let (Some(s), Some(d)) = (px.rgba.get(src..src + 4), rgba.get_mut(dst..dst + 4)) {
                d.copy_from_slice(s);
            }
        }
    }
    let area_ratio = (pw as f32 * ph as f32) / (w as f32 * h as f32);
    let scaled_min = ((settings.min_area as f32 * area_ratio).round() as u32).clamp(1, 1000);
    (
        Arc::new(Pixels { width: pw, height: ph, rgba }),
        TraceSettings { min_area: scaled_min, ..*settings },
    )
}

fn update_preview(ctx: &egui::Context, bitmap: BitmapId, px: &Arc<Pixels>, settings: TraceSettings, cache: &mut Option<PreviewCache>) {
    if cache.as_ref().is_some_and(|c| c.bitmap == bitmap && c.settings == settings) {
        return;
    }
    let mut reuse_tex = cache.take().and_then(|c| c.texture);
    let (sampled, scaled_set) = preview_pixels(px, &settings);
    let (sw, sh) = (sampled.width.max(1) as f32, sampled.height.max(1) as f32);
    match trace(&sampled, &scaled_set) {
        Ok(traced) => {
            let shapes = traced.len();
            let mut doc = Document::default();
            doc.stage.width = sampled.width.max(1);
            doc.stage.height = sampled.height.max(1);
            let mut layer = anicraft_engine::doc::Layer::new(LayerId(1), "preview");
            let mut kf = anicraft_engine::doc::Keyframe::new(0, 1);
            let mut next_id = 10u64;
            for t in traced {
                next_id += 1;
                kf.elements.push(Arc::new(Element {
                    id: ElementId(next_id),
                    name: String::new(),
                    transform: Affine::IDENTITY,
                    color: Default::default(),
                    kind: ElementKind::Shape(Shape {
                        path: Arc::new(t.path),
                        fill: Some(Paint::Solid(t.color)),
                        stroke: None,
                        fill_rule: FillRule::NonZero,
                        merge: false,
                        warp: None,
                        primitive: None,
                    }),
                }));
            }
            layer.keyframes = vec![Arc::new(kf)];
            if let Some(scene) = doc.scenes.first_mut() {
                Arc::make_mut(scene).timeline.layers = vec![Arc::new(layer)];
            }
            let fit = (PREVIEW_BOX_W / sw).min(PREVIEW_BOX_H / sh).min(4.0);
            let rw = ((sw * fit).round() as u32).clamp(1, 512);
            let rh = ((sh * fit).round() as u32).clamp(1, 512);
            let view = View {
                transform: Affine::scale(rw as f32 / sw, rh as f32 / sh),
                width: rw,
                height: rh,
                background: None,
            };
            let dl = evaluate(&doc, 0);
            if let Ok((pm, _)) = render(&dl, &view) {
                let image = egui::ColorImage::from_rgba_unmultiplied([rw as usize, rh as usize], &pm.to_rgba8());
                match &mut reuse_tex {
                    Some(t) => t.set(image, egui::TextureOptions::LINEAR),
                    None => reuse_tex = Some(ctx.load_texture("trace-bitmap-preview", image, egui::TextureOptions::LINEAR)),
                }
            }
            *cache = Some(PreviewCache { bitmap, settings, shapes, size: [rw, rh], texture: reuse_tex, error: None });
        }
        Err(e) => {
            *cache = Some(PreviewCache { bitmap, settings, shapes: 0, size: [1, 1], texture: reuse_tex, error: Some(e.to_string()) });
        }
    }
}

/// The params a dialog's values run.
pub fn params(v: &TraceSettings) -> serde_json::Value {
    json!({
        "color_threshold": v.color_threshold.clamp(1, 500),
        "min_area": v.min_area.clamp(1, 1000),
        "curve_fit": v.curve_fit.key(),
        "corner_threshold": v.corners.key(),
    })
}

fn fit_label(c: CurveFit) -> &'static str {
    match c {
        CurveFit::Pixels => tr!("Pixels"),
        CurveFit::VeryTight => tr!("Very Tight"),
        CurveFit::Tight => tr!("Tight"),
        CurveFit::Normal => tr!("Normal"),
        CurveFit::Smooth => tr!("Smooth"),
        CurveFit::VerySmooth => tr!("Very Smooth"),
    }
}

fn corner_label(c: Corners) -> &'static str {
    match c {
        Corners::Many => tr!("Many corners"),
        Corners::Normal => tr!("Normal"),
        Corners::Few => tr!("Few corners"),
    }
}

pub fn window(app: &mut App, ctx: &egui::Context) {
    let target = if app.trace.as_ref().is_some_and(|d| d.preview_on) {
        selected_bitmap(app)
    } else {
        None
    };
    let Some(d) = &mut app.trace else { return };
    if d.preview_on
        && let Some((bid, px)) = target
    {
        update_preview(ctx, bid, &px, d.values, &mut d.preview);
    }

    let (mut submit, mut cancel) = (false, false);
    crate::windows::new(ctx, tr!("Trace Bitmap"))
        .id(egui::Id::unique("trace_bitmap"))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, -40.0])
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            form_row(ui, FORM_LABEL_DIALOG, tr!("Colour threshold"), |ui| {
                let r = with_type(ui, Type::Data, |ui| ui.add(egui::DragValue::new(&mut d.values.color_threshold).range(1..=500).speed(1.0)))
                    .named(tr!("Colour threshold"))
                    .on_hover_text(tr!("Neighbouring pixels whose colours differ by less than this are one colour: higher makes fewer shapes"));
                if d.focus {
                    r.request_focus();
                    d.focus = false;
                }
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    submit = true;
                }
            });
            form_row(ui, FORM_LABEL_DIALOG, tr!("Minimum area"), |ui| {
                let r = with_type(ui, Type::Data, |ui| ui.add(egui::DragValue::new(&mut d.values.min_area).range(1..=1000).suffix(" px").speed(0.5)))
                    .named(tr!("Minimum area"))
                    .on_hover_text(tr!("Areas of colour smaller than this many pixels join their neighbour"));
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    submit = true;
                }
            });
            form_row(ui, FORM_LABEL_DIALOG, tr!("Curve fit"), |ui| {
                egui::ComboBox::from_id_salt("trace_curve_fit")
                    .width(180.0)
                    .selected_text(fit_label(d.values.curve_fit))
                    .show_ui(ui, |ui| {
                        for c in CurveFit::ALL {
                            ui.selectable_value(&mut d.values.curve_fit, c, fit_label(c));
                        }
                    })
                    .response
                    .on_hover_text(tr!("How closely the outlines follow the pixels: Pixels follows them exactly, Very Smooth rounds them most"))
                    .set_name(tr!("Curve fit"));
            });
            form_row(ui, FORM_LABEL_DIALOG, tr!("Corner threshold"), |ui| {
                egui::ComboBox::from_id_salt("trace_corners")
                    .width(180.0)
                    .selected_text(corner_label(d.values.corners))
                    .show_ui(ui, |ui| {
                        for c in Corners::ALL {
                            ui.selectable_value(&mut d.values.corners, c, corner_label(c));
                        }
                    })
                    .response
                    .on_hover_text(tr!("Whether sharp turns in the outlines stay corners or are smoothed"))
                    .set_name(tr!("Corner threshold"));
            });

            crate::theme::checkbox(ui, &mut d.preview_on, tr!("Preview"));
            if d.preview_on {
                let (box_rect, _) = ui.allocate_exact_size(vec2(ui.available_width().min(320.0), PREVIEW_BOX_H + 8.0), egui::Sense::hover());
                ui.painter().rect_filled(box_rect, T.rc(), T.pasteboard);
                ui.painter().rect_stroke(box_rect, T.rc(), egui::Stroke::new(1.0, T.border), StrokeKind::Inside);
                if let Some(c) = &d.preview {
                    if let Some(err) = &c.error {
                        ui.painter().text(box_rect.center(), egui::Align2::CENTER_CENTER, err, crate::theme::font(Type::Caption), T.text_dim);
                    } else if let Some(tex) = &c.texture {
                        let [pw, ph] = c.size;
                        let fit = ((box_rect.width() - 8.0) / pw.max(1) as f32).min((box_rect.height() - 8.0) / ph.max(1) as f32);
                        let sz = vec2(pw as f32 * fit, ph as f32 * fit);
                        let img_rect = egui::Rect::from_center_size(box_rect.center(), sz);
                        ui.painter().image(tex.id(), img_rect, egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
                    }
                    ui.label(text(Type::Caption, trn!("{n} shape in preview", "{n} shapes in preview", c.shapes)));
                }
            }

            ui.label(text(
                Type::Caption,
                tr!("The selected bitmaps become filled shapes, one for each area of colour. Pixels under half opacity stay empty."),
            ));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button(tr!("OK")).clicked() {
                    submit = true;
                }
                if ui.button(tr!("Cancel")).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    cancel = true;
                }
            });
        });
    if submit {
        accept(app);
    } else if cancel {
        app.trace = None;
    }
}

/// OK: traces with the dialog's values and remembers them for the next time.
fn accept(app: &mut App) {
    let Some(d) = app.trace.take() else { return };
    app.trace_last = d.values;
    app.request("modify.trace_bitmap", params(&d.values));
}

#[cfg(test)]
mod tests {
    use super::*;
    use anicraft_engine::Session;
    use anicraft_engine::doc::{Bitmap, BitmapId, Document, ElementKind, Paint};
    use std::sync::Arc;

    fn app(ctx: &egui::Context) -> App {
        let mut s = Session::new(Document::default());
        let id = BitmapId(s.doc.alloc_id());
        let rgba: Vec<u8> = (0..16 * 16).flat_map(|i| if i % 16 < 8 { [200, 20, 20, 255] } else { [20, 20, 200, 255] }).collect();
        s.doc.bitmaps.push(Arc::new(Bitmap::from_rgba(id, "two.png", 16, 16, rgba).unwrap()));
        let mut app = App::with_context(ctx, s, Some(std::path::PathBuf::from("unused.png")));
        app.run("library.place", json!({"bitmap": id.0}));
        app
    }

    fn fills(app: &App) -> usize {
        app.s.visible_elements().iter().filter(|e| matches!(&e.kind, ElementKind::Shape(sh) if matches!(sh.fill, Some(Paint::Solid(_))))).count()
    }

    #[test]
    fn the_dialog_traces_with_its_values_and_remembers_them() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        open(&mut app);
        let d = app.trace.as_mut().expect("the dialog opens on a selected bitmap");
        assert_eq!(d.values, TraceSettings::default(), "Animate's defaults the first time");
        d.values.curve_fit = CurveFit::Pixels;
        d.values.min_area = 4;
        let before = app.s.doc.clone();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| window(&mut app, ui.ctx()));
        out.textures_delta.clear();
        assert_eq!(app.s.doc, before, "drawing the dialog changes nothing");
        let preview = app.trace.as_ref().and_then(|d| d.preview.as_ref()).expect("live preview generated");
        assert_eq!(preview.shapes, 2, "two-colour bitmap previews as 2 traced shapes");
        assert!(preview.texture.is_some());
        accept(&mut app);
        assert!(app.trace.is_none());
        assert_eq!(fills(&app), 2);
        assert_eq!(app.s.undo_label(), Some("Trace Bitmap…"));
        assert_eq!(app.trace_last.curve_fit, CurveFit::Pixels);
        app.run("edit.undo", json!({}));
        assert_eq!(fills(&app), 0, "one undo step");
        open(&mut app);
        assert_eq!(app.trace.as_ref().map(|d| d.values.min_area), Some(4), "offered again");
        // Nothing to trace: no dialog; the engine says why.
        app.trace = None;
        app.run("edit.deselect", json!({}));
        open(&mut app);
        assert!(app.trace.is_none());
        assert_eq!(
            params(&TraceSettings { color_threshold: 900, min_area: 0, ..TraceSettings::default() }),
            json!({"color_threshold": 500, "min_area": 1, "curve_fit": "normal", "corner_threshold": "normal"})
        );
    }
}
