//! Interactive stage handles for Rectangle and Oval Primitives (`P-020`): drag corner-radius
//! dots on a Rectangle Primitive or angle / inner-radius dots on an Oval Primitive directly on the
//! stage (touch and pointer). Each drag uses a single undo gesture (`modify.primitive`).

use crate::app::{App, Drag, Tool};
use crate::pathtools::Xf;
use crate::theme::T;
use anicraft_engine::doc::primitive::{MAX_INNER, Primitive};
use anicraft_engine::doc::{ElementId, ElementKind};
use anicraft_engine::geom::{Affine, Vec2};
use egui::{Color32, Pos2, Stroke, StrokeKind, vec2};
use serde_json::json;

/// Pick radius for stage handles, in screen points (comfortable for touch & mouse).
const PICK: f32 = 10.0;
/// Visual dot radius, in screen points.
const DOT: f32 = 4.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    RectCorner(usize),
    OvalStart,
    OvalEnd,
    OvalInner,
}

#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub id: ElementId,
    pub transform: Affine,
    pub prim: Primitive,
}

fn tool_shows(tool: Tool) -> bool {
    matches!(tool, Tool::Select | Tool::Subselect | Tool::RectPrimitive | Tool::OvalPrimitive)
}

/// The live primitive whose handles are currently shown on stage, if any.
pub fn shown(app: &App) -> Option<Shown> {
    if !tool_shows(app.tool)
        || app.onion.edit_multiple
        || crate::shape_envelope::shown(app).is_some()
        || crate::shape_distort::shown(app).is_some()
    {
        return None;
    }
    let layer = app.s.layer;
    let ids = app.s.selection.on(layer);
    let [id] = ids.as_slice() else { return None };
    let tl = app.s.timeline();
    if tl.layer(layer).is_some_and(|l| l.locked || tl.locked_by_folder(l.id)) {
        return None;
    }
    let kf = tl.layer(layer)?.keyframe_at(app.s.frame)?;
    let el = kf.elements.iter().find(|e| e.id == *id)?;
    let ElementKind::Shape(sh) = &el.kind else { return None };
    let prim = sh.live_primitive()?;
    Some(Shown { id: *id, transform: el.transform, prim })
}

const CORNERS: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

fn oval_bisector_deg(start: f32, end: f32) -> f32 {
    let sweep = (end - start).rem_euclid(360.0);
    if sweep < 1e-3 {
        start.rem_euclid(360.0)
    } else {
        (start + sweep * 0.5).rem_euclid(360.0)
    }
}

fn rect_handle_local(w: f32, h: f32, radii: [f32; 4], idx: usize) -> Vec2 {
    let (sx, sy) = CORNERS.get(idx).copied().unwrap_or((-1.0, -1.0));
    let r = radii.get(idx).copied().unwrap_or(0.0);
    Vec2::new(sx * (w * 0.5 - r), sy * (h * 0.5 - r))
}

fn oval_rim_local(w: f32, h: f32, frac: f32, deg: f32) -> Vec2 {
    let rad = deg.to_radians();
    Vec2::new(w * 0.5 * frac * rad.cos(), h * 0.5 * frac * rad.sin())
}

/// Handle list in preference order (for ovals when start == end, `OvalEnd` is checked first).
fn handles_of(prim: &Primitive) -> Vec<(Handle, Vec2)> {
    match *prim {
        Primitive::Rect { w, h, radii } => (0..4).map(|i| (Handle::RectCorner(i), rect_handle_local(w, h, radii, i))).collect(),
        Primitive::Oval { w, h, start, end, inner, .. } => {
            let mid = oval_bisector_deg(start, end);
            vec![
                (Handle::OvalEnd, oval_rim_local(w, h, 1.0, end)),
                (Handle::OvalStart, oval_rim_local(w, h, 1.0, start)),
                (Handle::OvalInner, oval_rim_local(w, h, inner, mid)),
            ]
        }
    }
}

fn hit(s: &Shown, xf: Xf, p: Pos2) -> Option<Handle> {
    let list = handles_of(&s.prim);
    // Exact/near tie broken by order in `list` (`OvalEnd` before `OvalStart` when equal angles).
    let mut best: Option<(Handle, f32, usize)> = None;
    for (ord, (h, local)) in list.into_iter().enumerate() {
        let stage_pt = s.transform.apply(local);
        let d = xf.to_screen(stage_pt).distance(p);
        if d <= PICK {
            let replace = match best {
                None => true,
                Some((_, bd, bo)) => d < bd - 0.5 || ((d - bd).abs() <= 0.5 && ord < bo),
            };
            if replace {
                best = Some((h, d, ord));
            }
        }
    }
    best.map(|(h, _, _)| h)
}

pub fn over_handle(app: &App, xf: Xf, p: Pos2) -> bool {
    shown(app).is_some_and(|s| hit(&s, xf, p).is_some())
}

pub fn drag_start(app: &mut App, xf: Xf, press: Pos2) -> Option<Drag> {
    let s = shown(app)?;
    let handle = hit(&s, xf, press)?;
    app.s.begin_gesture(tr_noop!("Primitive Options"));
    Some(Drag::Primitive { id: s.id, handle })
}

pub fn drag_to(app: &mut App, drag: Drag, cur: Vec2, unlink_or_snap: bool) {
    let Drag::Primitive { id, handle } = drag else { return };
    let layer = app.s.layer;
    let Some(el) = app.s.timeline().layer(layer).and_then(|l| l.keyframe_at(app.s.frame)).and_then(|k| k.elements.iter().find(|e| e.id == id)).cloned() else {
        return;
    };
    let ElementKind::Shape(sh) = &el.kind else { return };
    let Some(prim) = sh.live_primitive() else { return };
    let Some(inv) = el.transform.inverse() else { return };
    let lp = inv.apply(cur);

    match (prim, handle) {
        (Primitive::Rect { w, h, mut radii }, Handle::RectCorner(i)) => {
            let (sx, sy) = CORNERS.get(i).copied().unwrap_or((-1.0, -1.0));
            let most = w.min(h) * 0.5;
            let dx = w * 0.5 - sx * lp.x;
            let dy = h * 0.5 - sy * lp.y;
            let r = ((dx + dy) * 0.5).clamp(-most, most);
            if app.primitives.linked && !unlink_or_snap {
                radii = [r; 4];
            } else if let Some(slot) = radii.get_mut(i) {
                *slot = r;
            }
            app.run("modify.primitive", json!({"id": id.0, "radii": radii}));
        }
        (Primitive::Oval { w, h, start, end, .. }, Handle::OvalStart | Handle::OvalEnd) => {
            let rx = (w * 0.5).max(1e-3);
            let ry = (h * 0.5).max(1e-3);
            let mut deg = (lp.y / ry).atan2(lp.x / rx).to_degrees().rem_euclid(360.0);
            if unlink_or_snap {
                deg = ((deg / 15.0).round() * 15.0).rem_euclid(360.0);
            }
            let key = if handle == Handle::OvalStart { "start" } else { "end" };
            let _ = (start, end);
            app.run("modify.primitive", json!({"id": id.0, key: deg}));
        }
        (Primitive::Oval { w, h, start, end, .. }, Handle::OvalInner) => {
            let rx = (w * 0.5).max(1e-3);
            let ry = (h * 0.5).max(1e-3);
            let mid = oval_bisector_deg(start, end).to_radians();
            let ray = Vec2::new(mid.cos(), mid.sin());
            let norm = Vec2::new(lp.x / rx, lp.y / ry);
            let frac = norm.dot(ray).clamp(0.0, MAX_INNER);
            app.run("modify.primitive", json!({"id": id.0, "inner": frac * 100.0}));
        }
        _ => {}
    }
}

pub fn drag_end(app: &mut App) {
    app.s.end_gesture();
}

pub fn draw_overlay(app: &App, painter: &egui::Painter, xf: Xf, pointer: Option<Pos2>) {
    let Some(s) = shown(app) else { return };
    let active = match app.drag {
        Drag::Primitive { id, handle } if id == s.id => Some(handle),
        _ => None,
    };
    let hovered = if active.is_some() { None } else { pointer.and_then(|p| hit(&s, xf, p)) };
    let to_scr = |local: Vec2| xf.to_screen(s.transform.apply(local));
    let stroke = Stroke::new(1.5, T.selection);

    if let Primitive::Oval { w, h, start, end, inner, .. } = s.prim {
        let center = to_scr(Vec2::ZERO);
        let mid = oval_bisector_deg(start, end);
        let rim = to_scr(oval_rim_local(w, h, 1.0, mid));
        let inner_pt = to_scr(oval_rim_local(w, h, inner, mid));
        painter.line_segment([center, rim], Stroke::new(1.0, T.selection.gamma_multiply(0.45)));
        let _ = inner_pt;
    }

    for (h, local) in handles_of(&s.prim) {
        let c = to_scr(local);
        let hot = active == Some(h) || hovered == Some(h);
        let r = if hot { DOT + 1.5 } else { DOT };
        let fill = if hot { T.selection } else { Color32::WHITE };
        match h {
            Handle::OvalInner => {
                let pts = vec![c + vec2(0.0, -r), c + vec2(r, 0.0), c + vec2(0.0, r), c + vec2(-r, 0.0)];
                painter.add(egui::Shape::convex_polygon(pts, fill, stroke));
            }
            Handle::RectCorner(_) => {
                painter.circle(c, r, fill, stroke);
            }
            Handle::OvalStart | Handle::OvalEnd => {
                painter.rect(egui::Rect::from_center_size(c, vec2(r * 1.8, r * 1.8)), 1.0, fill, stroke, StrokeKind::Outside);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anicraft_engine::Session;
    use anicraft_engine::doc::Document;

    #[test]
    fn rect_primitive_handles_drag_and_undo_cleanly() {
        let ctx = egui::Context::default();
        let mut app = App::with_context(&ctx, Session::new(Document::default()), Some(std::path::PathBuf::from("unused.png")));
        let v = app.run("draw.rect_primitive", json!({"x": 100, "y": 100, "w": 200, "h": 120, "radius": 0, "fill": "#3366cc"})).unwrap();
        let id = ElementId(v["element"].as_u64().unwrap());
        app.run("element.select", json!({"ids": [id.0]}));
        app.tool = Tool::Select;

        let xf = Xf { origin: egui::Pos2::ZERO, zoom: 1.0 };
        let tl_screen = xf.to_screen(Vec2::new(100.0, 100.0));
        let drag = drag_start(&mut app, xf, tl_screen).expect("grabbed TL corner");
        assert_eq!(drag, Drag::Primitive { id, handle: Handle::RectCorner(0) });

        // Drag 25 px inwards along TL->center diagonal with linked=true.
        drag_to(&mut app, drag, Vec2::new(125.0, 125.0), false);
        drag_end(&mut app);

        let prim = shown(&app).unwrap().prim;
        assert_eq!(prim, Primitive::Rect { w: 200.0, h: 120.0, radii: [25.0; 4] });

        // Shift drag adjusts only corner 0 (e.g. inward 10px, negative = -10 at 90,90).
        let drag2 = drag_start(&mut app, xf, xf.to_screen(Vec2::new(125.0, 125.0))).unwrap();
        drag_to(&mut app, drag2, Vec2::new(90.0, 90.0), true);
        drag_end(&mut app);
        match shown(&app).unwrap().prim {
            Primitive::Rect { radii, .. } => {
                assert!((radii[0] - (-10.0)).abs() < 1e-3 && (radii[1] - 25.0).abs() < 1e-3, "{radii:?}");
            }
            _ => panic!("expected rect"),
        }

        // One undo step per drag.
        app.run("edit.undo", json!({}));
        assert_eq!(shown(&app).unwrap().prim, Primitive::Rect { w: 200.0, h: 120.0, radii: [25.0; 4] });
    }

    #[test]
    fn oval_primitive_handles_drag_angles_and_inner_radius() {
        let ctx = egui::Context::default();
        let mut app = App::with_context(&ctx, Session::new(Document::default()), Some(std::path::PathBuf::from("unused.png")));
        let v = app.run("draw.oval_primitive", json!({"x": 100, "y": 100, "w": 200, "h": 200, "start": 0, "end": 0, "inner": 0, "fill": "#ff5500"})).unwrap();
        let id = ElementId(v["element"].as_u64().unwrap());
        app.run("element.select", json!({"ids": [id.0]}));
        app.tool = Tool::OvalPrimitive;

        let xf = Xf { origin: egui::Pos2::ZERO, zoom: 1.0 };
        // Outer rim at 0 degrees = center (200, 200) + (100, 0) = (300, 200). Prefer OvalEnd when equal.
        let drag = drag_start(&mut app, xf, xf.to_screen(Vec2::new(300.0, 200.0))).expect("grabbed oval end handle");
        assert_eq!(drag, Drag::Primitive { id, handle: Handle::OvalEnd });

        // Drag to bottom (200, 300) = 90 degrees.
        drag_to(&mut app, drag, Vec2::new(200.0, 300.0), false);
        drag_end(&mut app);

        match shown(&app).unwrap().prim {
            Primitive::Oval { start, end, inner, .. } => {
                assert!((start - 0.0).abs() < 1e-3 && (end - 90.0).abs() < 1e-2 && inner.abs() < 1e-3, "{start} {end} {inner}");
            }
            _ => panic!("expected oval"),
        }

        // Now inner handle sits at center (200, 200). Drag along 45° halfway to rim -> ~50%.
        let drag_in = drag_start(&mut app, xf, xf.to_screen(Vec2::new(200.0, 200.0))).expect("grabbed inner handle");
        assert_eq!(drag_in, Drag::Primitive { id, handle: Handle::OvalInner });
        let dist = 50.0 * std::f32::consts::FRAC_1_SQRT_2;
        drag_to(&mut app, drag_in, Vec2::new(200.0 + dist, 200.0 + dist), false);
        drag_end(&mut app);

        match shown(&app).unwrap().prim {
            Primitive::Oval { inner, .. } => {
                assert!((inner - 0.5).abs() < 0.02, "inner={inner}");
            }
            _ => panic!("expected oval"),
        }
    }
}
