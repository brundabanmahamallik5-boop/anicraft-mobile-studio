//! The Swatches panel's commands (ADR 0078): the document's saved colours and gradients.
//!
//! Swatches live in the document (`Document::swatches`), so every change here is an undo step
//! and is saved with the file, as Animate keeps them per document. Applying a swatch is
//! `paint.set_fill` (fill) or `element.set_stroke` (stroke) underneath, so the selection and
//! the tool colour change exactly as they do from the Colour panel.
//!
//! A swatch set moves between documents and computers as a small JSON file
//! (`swatch.export` / `swatch.import`); GIMP palettes (`.gpl`, an open plain-text format)
//! import too. Adobe's `.aco`, `.ase` and `.clr` formats are proprietary and not read.

use crate::params::*;
use crate::{CommandSpec, EngineError, Result, Session};
use anicraft_doc::swatch::{MAX_PALETTE_BYTES, clean_name, default_set, parse_gpl};
use anicraft_doc::{GradientStop, MAX_SWATCHES, Rgba, Spread, Swatch, SwatchPaint};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

pub fn specs() -> Vec<CommandSpec> {
    let c = |id, label, params, mutates, run| CommandSpec { id, label, menu: "", shortcut: None, params, mutates, run };
    vec![
        c("swatch.list", "Swatches", "{} the document's swatches, in the Swatches panel's order → {swatches: [{index, name, type, color | stops, tagged?, ..}], count}", false, list as crate::RunFn),
        c(
            "swatch.add",
            "Add Swatch",
            "{from?: fill|stroke (default fill: the fill swatch's colour or gradient; stroke: the stroke colour), or the swatch itself: type?: solid|linear|radial, color? (\"#rrggbb\" | \"#rrggbbaa\", solid), stops?: [{offset: 0..1, color}, ..] (2 to 15), spread?: extend|reflect|repeat, linear_rgb?: bool, focal?: -0.98..0.98 (radial); name?, tagged?: bool, at? (index; default: the end)} → {index, count}",
            true,
            add,
        ),
        c("swatch.remove", "Delete Swatch", "{index} → {count}", true, remove),
        c("swatch.move", "Move Swatch", "{from, to} (indices: the swatch at `from` ends up at `to`) → {index}", true, move_swatch),
        c("swatch.duplicate", "Duplicate Swatch", "{index} puts a copy right after it → {index, count}", true, duplicate),
        c("swatch.rename", "Rename Swatch", "{index, name} (empty: no name, the hex shows on hover)", true, rename),
        c(
            "swatch.set_tag",
            "Tag Swatch",
            "{index, tagged: bool} marks a swatch as tagged (global sync): editing it updates every matching fill, stroke, and text colour across the document → {index, tagged}",
            true,
            set_tag,
        ),
        c(
            "swatch.edit",
            "Edit Swatch",
            "{index, color? | stops?, spread?, linear_rgb?, focal?, type?, name?, tagged?, propagate?: bool (default true)} edits a swatch; if tagged and `propagate` is true, updates every matching fill, stroke, and text colour across scenes, groups, and symbols → {index, tagged, changed, swatch}",
            true,
            edit,
        ),
        c(
            "swatch.apply",
            "Apply Swatch",
            "{index, target?: fill|stroke (default fill), selection?: bool (default true)} sets the fill swatch (as paint.set_fill: a gradient is fitted to each shape) or the stroke colour, and unless `selection` is false the selected shapes' fills or strokes. A gradient swatch can't be a stroke (strokes are one colour) → {target, changed}",
            true,
            apply,
        ),
        c("swatch.clear", "Clear Swatches", "{} removes every swatch but black and white (Animate's Clear Colors; undoable)", true, clear),
        c("swatch.reset", "Default Swatches", "{} replaces the swatches with a new document's set (undoable)", true, reset),
        c("swatch.import", "Import Swatches", "{path: a swatch file (.json, from swatch.export) or a GIMP palette (.gpl), replace?: bool (default false: added at the end)} → {imported, count}", true, import),
        c("swatch.export", "Export Swatches", "{path} writes the document's swatches to a swatch file (JSON) → {written, swatches}", false, export),
    ]
}

/// `#rrggbb`, or `#rrggbbaa` when not opaque.
pub fn hex(c: Rgba) -> String {
    c.to_hex_alpha()
}

fn stops_json(stops: &[GradientStop]) -> Value {
    json!(stops.iter().map(|s| json!({"offset": s.offset, "color": hex(s.color)})).collect::<Vec<_>>())
}

/// A swatch as commands and swatch files write it.
pub fn swatch_json(s: &Swatch) -> Value {
    let mut v = match &s.paint {
        SwatchPaint::Solid { color } => json!({"type": "solid", "color": hex(*color)}),
        SwatchPaint::Linear { stops, spread, linear_rgb } => json!({"type": "linear", "stops": stops_json(stops), "spread": spread.key(), "linear_rgb": linear_rgb}),
        SwatchPaint::Radial { stops, spread, linear_rgb, focal } => json!({"type": "radial", "stops": stops_json(stops), "spread": spread.key(), "linear_rgb": linear_rgb, "focal": focal}),
    };
    if let Some(o) = v.as_object_mut() {
        if !s.name.is_empty() {
            o.insert("name".into(), json!(s.name));
        }
        if s.tagged {
            o.insert("tagged".into(), json!(true));
        }
    }
    v
}

/// A swatch from its JSON (see `swatch.add`). `None` when `v` names no paint (no type, colour
/// or stops), so the caller can fall back to the current one.
pub fn swatch_from_json(v: &Value) -> Result<Option<Swatch>> {
    let kind = opt_str(v, "type")?;
    let color = opt_color(v, "color")?;
    let stops = crate::cmds_paint::opt_stops(v)?;
    let spread = match opt_str(v, "spread")? {
        None => Spread::Pad,
        Some(k) => Spread::from_key(k).ok_or_else(|| EngineError::Param(format!("unknown spread '{k}' (extend, reflect or repeat)")))?,
    };
    let linear_rgb = opt_bool(v, "linear_rgb")?.unwrap_or(false);
    let focal = crate::cmds_paint::opt_focal(v)?.unwrap_or(0.0);
    let kind = match (kind, &color, &stops) {
        (None, None, None) => return Ok(None),
        (Some(k), ..) => k,
        (None, _, Some(_)) => "linear",
        (None, Some(_), None) => "solid",
    };
    let need_stops = || stops.clone().ok_or_else(|| EngineError::Param(format!("a {kind} swatch needs 'stops' (2 to 15 like {{\"offset\": 0, \"color\": \"#ff0000\"}})")));
    let paint = match kind {
        "solid" => SwatchPaint::Solid { color: color.ok_or_else(|| EngineError::Param("a solid swatch needs 'color' (like \"#ff8800\")".into()))? },
        "linear" => SwatchPaint::Linear { stops: need_stops()?, spread, linear_rgb },
        "radial" => SwatchPaint::Radial { stops: need_stops()?, spread, linear_rgb, focal },
        other => return Err(EngineError::Param(format!("unknown swatch type '{other}' (solid, linear or radial)"))),
    };
    let name = opt_str(v, "name")?.unwrap_or("");
    let tagged = opt_bool(v, "tagged")?.unwrap_or(false);
    Swatch::new(name, paint).with_tagged(tagged).sanitized().map(Some).ok_or_else(|| EngineError::Param("that swatch can't be kept (a gradient needs two stops)".into()))
}

fn index_param(s: &Session, p: &Value, key: &str) -> Result<usize> {
    let n = s.doc.swatches.len();
    let i = opt_u64(p, key)?.ok_or_else(|| EngineError::Param(format!("param '{key}' is required (a swatch's index)")))?;
    usize::try_from(i).ok().filter(|i| *i < n).ok_or_else(|| if n == 0 { EngineError::State("the document has no swatches".into()) } else { EngineError::Param(format!("param '{key}' must be a swatch index, 0 to {}", n - 1)) })
}

fn swatches_mut(s: &mut Session) -> &mut Vec<Swatch> {
    Arc::make_mut(&mut s.doc.swatches)
}

fn list(s: &mut Session, _: &Value) -> Result<Value> {
    let v: Vec<Value> = s
        .doc
        .swatches
        .iter()
        .enumerate()
        .map(|(i, sw)| {
            let mut j = swatch_json(sw);
            if let Some(o) = j.as_object_mut() {
                o.insert("index".into(), json!(i));
            }
            j
        })
        .collect();
    Ok(json!({"count": v.len(), "swatches": v}))
}

/// The swatch `swatch.add` makes from the current colours: the fill swatch, or the stroke.
fn current(s: &Session, from: &str) -> Result<Swatch> {
    match from {
        "fill" => SwatchPaint::from_paint(&s.style.fill_paint()).map(|p| Swatch::new("", p)).ok_or_else(|| EngineError::State("a bitmap fill can't be a swatch (swatches hold colours and gradients)".into())),
        "stroke" => SwatchPaint::from_paint(&s.style.stroke_paint()).map(|p| Swatch::new("", p)).ok_or_else(|| EngineError::State("a bitmap stroke can't be a swatch (swatches hold colours and gradients)".into())),
        other => Err(EngineError::Param(format!("param 'from' must be fill or stroke, not '{other}'"))),
    }
}

fn add(s: &mut Session, p: &Value) -> Result<Value> {
    if s.doc.swatches.len() >= MAX_SWATCHES {
        return Err(EngineError::State(format!("a document keeps at most {MAX_SWATCHES} swatches; delete some first")));
    }
    let mut sw = match (opt_str(p, "from")?, swatch_from_json(p)?) {
        (Some(_), Some(_)) => return Err(EngineError::Param("give either 'from' or the swatch's own type, colour or stops, not both".into())),
        (None, Some(sw)) => sw,
        (from, None) => current(s, from.unwrap_or("fill"))?,
    };
    if let Some(n) = opt_str(p, "name")? {
        sw.name = clean_name(n);
    }
    if let Some(t) = opt_bool(p, "tagged")? {
        sw.tagged = t;
    }
    let n = s.doc.swatches.len();
    let at = match opt_u64(p, "at")? {
        None => n,
        Some(i) => usize::try_from(i).ok().filter(|i| *i <= n).ok_or_else(|| EngineError::Param(format!("param 'at' must be 0 to {n}")))?,
    };
    swatches_mut(s).insert(at, sw);
    Ok(json!({"index": at, "count": n + 1}))
}

fn remove(s: &mut Session, p: &Value) -> Result<Value> {
    let i = index_param(s, p, "index")?;
    let v = swatches_mut(s);
    v.remove(i);
    Ok(json!({"count": v.len()}))
}

fn move_swatch(s: &mut Session, p: &Value) -> Result<Value> {
    let from = index_param(s, p, "from")?;
    let to = index_param(s, p, "to")?;
    if from != to {
        let v = swatches_mut(s);
        let sw = v.remove(from);
        v.insert(to, sw);
    }
    Ok(json!({"index": to}))
}

fn duplicate(s: &mut Session, p: &Value) -> Result<Value> {
    let i = index_param(s, p, "index")?;
    if s.doc.swatches.len() >= MAX_SWATCHES {
        return Err(EngineError::State(format!("a document keeps at most {MAX_SWATCHES} swatches; delete some first")));
    }
    let v = swatches_mut(s);
    let copy = v.get(i).cloned().ok_or_else(|| EngineError::Param("no such swatch".into()))?;
    v.insert(i + 1, copy);
    Ok(json!({"index": i + 1, "count": v.len()}))
}

fn rename(s: &mut Session, p: &Value) -> Result<Value> {
    let i = index_param(s, p, "index")?;
    let name = clean_name(str_req(p, "name")?);
    if let Some(sw) = swatches_mut(s).get_mut(i) {
        sw.name = name.clone();
    }
    Ok(json!({"index": i, "name": name}))
}

fn apply(s: &mut Session, p: &Value) -> Result<Value> {
    let i = index_param(s, p, "index")?;
    let sw = s.doc.swatches.get(i).cloned().ok_or_else(|| EngineError::Param("no such swatch".into()))?;
    let selection = opt_bool(p, "selection")?.unwrap_or(true);
    match opt_str(p, "target")?.unwrap_or("fill") {
        "fill" => {
            let mut fill = swatch_json(&sw);
            if let Some(o) = fill.as_object_mut() {
                o.remove("name");
                o.remove("tagged");
                o.insert("selection".into(), json!(selection));
            }
            let r = crate::cmds_paint::set_fill(s, &fill)?;
            Ok(json!({"target": "fill", "changed": r.get("changed").cloned().unwrap_or(json!(0))}))
        }
        "stroke" => {
            let mut stroke = swatch_json(&sw);
            if let Some(o) = stroke.as_object_mut() {
                o.remove("name");
                o.remove("tagged");
                o.insert("selection".into(), json!(selection));
            }
            let r = crate::cmds_paint::set_stroke(s, &stroke)?;
            Ok(json!({"target": "stroke", "changed": r.get("changed").cloned().unwrap_or(json!(0))}))
        }
        other => Err(EngineError::Param(format!("param 'target' must be fill or stroke, not '{other}'"))),
    }
}

fn clear(s: &mut Session, _: &Value) -> Result<Value> {
    s.doc.swatches = Arc::new(vec![Swatch::solid(Rgba::BLACK), Swatch::solid(Rgba::WHITE)]);
    Ok(json!({"count": 2}))
}

fn reset(s: &mut Session, _: &Value) -> Result<Value> {
    s.doc.swatches = Arc::new(default_set());
    Ok(json!({"count": s.doc.swatches.len()}))
}

/// The JSON swatch file: `{"format": "anicraft-swatches", "version": 1, "swatches": [..]}`.
pub fn file_json(swatches: &[Swatch]) -> String {
    let v = json!({"format": FORMAT, "version": 1, "swatches": swatches.iter().map(swatch_json).collect::<Vec<_>>()});
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

const FORMAT: &str = "anicraft-swatches";

/// The swatches in a swatch file (JSON) or a GIMP palette, told apart by their content.
pub fn parse_file(text: &str) -> Result<Vec<Swatch>> {
    if text.len() > MAX_PALETTE_BYTES {
        return Err(EngineError::Param("the swatch file is too large".into()));
    }
    if text.trim_start_matches('\u{feff}').trim_start().starts_with("GIMP Palette") {
        return parse_gpl(text).map(|(_, v)| v).map_err(EngineError::Param);
    }
    let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|e| EngineError::Param(format!("this isn't a swatch file or a GIMP palette ({e})")))?;
    if v.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(EngineError::Param(format!("this JSON isn't a swatch file (its \"format\" must be \"{FORMAT}\")")));
    }
    let list = v.get("swatches").and_then(Value::as_array).ok_or_else(|| EngineError::Param("the swatch file has no \"swatches\" list".into()))?;
    let mut out = Vec::new();
    for item in list.iter().take(MAX_SWATCHES) {
        // A swatch this version can't read is skipped, so a newer file still opens.
        if let Ok(Some(sw)) = swatch_from_json(item) {
            out.push(sw);
        }
    }
    if out.is_empty() {
        return Err(EngineError::Param("the swatch file has no swatches in it".into()));
    }
    Ok(out)
}

fn import(s: &mut Session, p: &Value) -> Result<Value> {
    let path = PathBuf::from(str_req(p, "path")?);
    if crate::vfs::len(&path)? > MAX_PALETTE_BYTES as u64 {
        return Err(EngineError::Param(format!("{} is too large to be a swatch file", path.display())));
    }
    let found = parse_file(&crate::vfs::read_to_string(&path)?)?;
    let replace = opt_bool(p, "replace")?.unwrap_or(false);
    let v = swatches_mut(s);
    if replace {
        v.clear();
    }
    let room = MAX_SWATCHES.saturating_sub(v.len());
    if room == 0 {
        return Err(EngineError::State(format!("a document keeps at most {MAX_SWATCHES} swatches; delete some first")));
    }
    let n = found.len().min(room);
    v.extend(found.into_iter().take(n));
    Ok(json!({"imported": n, "count": v.len()}))
}

fn export(s: &mut Session, p: &Value) -> Result<Value> {
    let path = PathBuf::from(str_req(p, "path")?);
    if s.doc.swatches.is_empty() {
        return Err(EngineError::State("the document has no swatches to export".into()));
    }
    let text = file_json(&s.doc.swatches);
    crate::vfs::write(&path, text.as_bytes())?;
    Ok(json!({"written": path.display().to_string(), "swatches": s.doc.swatches.len(), "bytes": text.len()}))
}

fn set_tag(s: &mut Session, p: &Value) -> Result<Value> {
    let i = index_param(s, p, "index")?;
    let tagged = opt_bool(p, "tagged")?.ok_or_else(|| EngineError::Param("param 'tagged' is required (true or false)".into()))?;
    if let Some(sw) = swatches_mut(s).get_mut(i) {
        sw.tagged = tagged;
    }
    Ok(json!({"index": i, "tagged": tagged}))
}

fn edit(s: &mut Session, p: &Value) -> Result<Value> {
    let i = index_param(s, p, "index")?;
    let old_sw = s.doc.swatches.get(i).cloned().ok_or_else(|| EngineError::Param("no such swatch".into()))?;
    let propagate = opt_bool(p, "propagate")?.unwrap_or(true);
    let kind = opt_str(p, "type")?;
    let color = opt_color(p, "color")?;
    let stops = crate::cmds_paint::opt_stops(p)?;
    let spread = match opt_str(p, "spread")? {
        None => None,
        Some(k) => Some(Spread::from_key(k).ok_or_else(|| EngineError::Param(format!("unknown spread '{k}' (extend, reflect or repeat)")))?),
    };
    let linear_rgb = opt_bool(p, "linear_rgb")?;
    let focal = crate::cmds_paint::opt_focal(p)?;

    let new_paint = if kind.is_some() {
        swatch_from_json(p)?
            .ok_or_else(|| EngineError::Param("provide 'color' or 'stops' when specifying swatch 'type'".into()))?
            .paint
    } else if let Some(c) = color
        && stops.is_none()
        && spread.is_none()
        && linear_rgb.is_none()
        && focal.is_none()
    {
        SwatchPaint::Solid { color: c }
    } else if stops.is_some() || spread.is_some() || linear_rgb.is_some() || focal.is_some() {
        match &old_sw.paint {
            SwatchPaint::Linear { stops: os, spread: osp, linear_rgb: ol } => SwatchPaint::Linear {
                stops: stops.unwrap_or_else(|| os.clone()),
                spread: spread.unwrap_or(*osp),
                linear_rgb: linear_rgb.unwrap_or(*ol),
            },
            SwatchPaint::Radial { stops: os, spread: osp, linear_rgb: ol, focal: of } => SwatchPaint::Radial {
                stops: stops.unwrap_or_else(|| os.clone()),
                spread: spread.unwrap_or(*osp),
                linear_rgb: linear_rgb.unwrap_or(*ol),
                focal: focal.unwrap_or(*of),
            },
            SwatchPaint::Solid { .. } => {
                let st = stops.ok_or_else(|| EngineError::Param("changing a solid swatch to a gradient requires 'stops' (2 to 15)".into()))?;
                SwatchPaint::Linear { stops: st, spread: spread.unwrap_or(Spread::Pad), linear_rgb: linear_rgb.unwrap_or(false) }
            }
        }
    } else {
        old_sw.paint.clone()
    };

    let mut candidate = old_sw.clone();
    candidate.paint = new_paint;
    if let Some(name) = opt_str(p, "name")? {
        candidate.name = clean_name(name);
    }
    if let Some(t) = opt_bool(p, "tagged")? {
        candidate.tagged = t;
    }
    let next = candidate.sanitized().ok_or_else(|| EngineError::Param("that swatch can't be kept (a gradient needs two stops)".into()))?;
    if let Some(slot) = swatches_mut(s).get_mut(i) {
        *slot = next.clone();
    }

    let changed = if next.tagged && propagate && old_sw.paint != next.paint {
        propagate_swatch_change(s, &old_sw.paint, &next.paint)
    } else {
        0
    };
    Ok(json!({
        "index": i,
        "tagged": next.tagged,
        "changed": changed,
        "swatch": swatch_json(&next),
    }))
}

fn base_paint_from_swatch(sw: &SwatchPaint) -> anicraft_doc::Paint {
    use anicraft_doc::Paint;
    use anicraft_geom::{Affine, Vec2};
    match sw {
        SwatchPaint::Solid { color } => Paint::Solid(*color),
        SwatchPaint::Linear { stops, spread, linear_rgb } => Paint::Linear {
            start: Vec2::new(-1.0, 0.0),
            end: Vec2::new(1.0, 0.0),
            stops: stops.clone(),
            spread: *spread,
            linear_rgb: *linear_rgb,
        },
        SwatchPaint::Radial { stops, spread, linear_rgb, focal } => Paint::Radial {
            center: Vec2::ZERO,
            radius: 1.0,
            stops: stops.clone(),
            spread: *spread,
            linear_rgb: *linear_rgb,
            focal: *focal,
            matrix: Affine::IDENTITY,
        },
    }
}

fn remap_paint(paint: &mut anicraft_doc::Paint, old: &SwatchPaint, new: &SwatchPaint, bounds: Option<anicraft_geom::Rect>) -> bool {
    use anicraft_doc::Paint;
    use anicraft_geom::Rect;
    if SwatchPaint::from_paint(paint).as_ref() != Some(old) {
        return false;
    }
    match (paint.clone(), new) {
        (_, SwatchPaint::Solid { color }) => {
            *paint = Paint::Solid(*color);
        }
        (Paint::Linear { start, end, .. }, SwatchPaint::Linear { stops, spread, linear_rgb }) => {
            *paint = Paint::Linear { start, end, stops: stops.clone(), spread: *spread, linear_rgb: *linear_rgb };
        }
        (Paint::Radial { center, radius, matrix, .. }, SwatchPaint::Radial { stops, spread, linear_rgb, focal }) => {
            *paint = Paint::Radial { center, radius, stops: stops.clone(), spread: *spread, linear_rgb: *linear_rgb, focal: *focal, matrix };
        }
        _ => {
            let b = bounds.unwrap_or_else(|| Rect::new(0.0, 0.0, 100.0, 100.0));
            *paint = base_paint_from_swatch(new).fitted(&b);
        }
    }
    true
}

fn element_matches(el: &anicraft_doc::Element, old: &SwatchPaint, solid_old: Option<Rgba>) -> bool {
    use anicraft_doc::ElementKind;
    match &el.kind {
        ElementKind::Shape(sh) => {
            sh.fill.as_ref().is_some_and(|p| SwatchPaint::from_paint(p).as_ref() == Some(old))
                || sh.stroke.as_ref().is_some_and(|st| SwatchPaint::from_paint(&st.paint()).as_ref() == Some(old))
        }
        ElementKind::Text(tb) => solid_old.is_some_and(|oc| {
            tb.color == oc || tb.runs.iter().any(|r| r.style.color == oc) || tb.fills.iter().any(|f| f.color == oc)
        }),
        ElementKind::Group { members } => members.layers.iter().any(|l| {
            l.keyframes.iter().any(|kf| kf.elements.iter().any(|e| element_matches(e, old, solid_old)))
        }),
        ElementKind::Symbol { .. } | ElementKind::Camera => false,
    }
}

fn remap_timeline(tl: &mut anicraft_doc::Timeline, old: &SwatchPaint, new: &SwatchPaint, solid_pair: Option<(Rgba, Rgba)>) -> usize {
    use anicraft_doc::ElementKind;
    let solid_old = solid_pair.map(|(oc, _)| oc);
    let mut changed = 0usize;
    for li in 0..tl.layers.len() {
        let layer_hit = tl.layers[li].keyframes.iter().any(|kf| kf.elements.iter().any(|e| element_matches(e, old, solid_old)));
        if !layer_hit {
            continue;
        }
        let layer = Arc::make_mut(&mut tl.layers[li]);
        for ki in 0..layer.keyframes.len() {
            let kf_hit = layer.keyframes[ki].elements.iter().any(|e| element_matches(e, old, solid_old));
            if !kf_hit {
                continue;
            }
            let kf = Arc::make_mut(&mut layer.keyframes[ki]);
            for ei in 0..kf.elements.len() {
                if !element_matches(&kf.elements[ei], old, solid_old) {
                    continue;
                }
                let el = Arc::make_mut(&mut kf.elements[ei]);
                match &mut el.kind {
                    ElementKind::Shape(sh) => {
                        let bounds = sh.path.bounds();
                        if let Some(fill) = sh.fill.as_mut()
                            && remap_paint(fill, old, new, Some(bounds))
                        {
                            changed += 1;
                        }
                        if let Some(st) = sh.stroke.as_mut() {
                            let mut sp = st.paint();
                            if remap_paint(&mut sp, old, new, Some(bounds)) {
                                *st = st.clone().with_paint(sp);
                                changed += 1;
                            }
                        }
                    }
                    ElementKind::Text(tb) => {
                        if let Some((oc, nc)) = solid_pair {
                            let tb = Arc::make_mut(tb);
                            if tb.color == oc {
                                tb.color = nc;
                            }
                            for r in &mut tb.runs {
                                if r.style.color == oc {
                                    r.style.color = nc;
                                }
                            }
                            for f in &mut tb.fills {
                                if f.color == oc {
                                    f.color = nc;
                                }
                            }
                            changed += 1;
                        }
                    }
                    ElementKind::Group { members } => {
                        changed += remap_timeline(members, old, new, solid_pair);
                    }
                    ElementKind::Symbol { .. } | ElementKind::Camera => {}
                }
            }
        }
    }
    changed
}

fn propagate_swatch_change(s: &mut Session, old: &SwatchPaint, new: &SwatchPaint) -> usize {
    let solid_pair = match (old, new) {
        (SwatchPaint::Solid { color: oc }, SwatchPaint::Solid { color: nc }) => Some((*oc, *nc)),
        _ => None,
    };
    let mut changed = 0usize;
    for scene in &mut s.doc.scenes {
        changed += remap_timeline(&mut Arc::make_mut(scene).timeline, old, new, solid_pair);
    }
    for sym in &mut s.doc.library {
        changed += remap_timeline(&mut Arc::make_mut(sym).timeline, old, new, solid_pair);
    }
    if SwatchPaint::from_paint(&s.style.fill_paint()).as_ref() == Some(old) {
        match new {
            SwatchPaint::Solid { color } => s.style.set_fill_color(*color),
            _ => {
                s.style.fill = new.primary_color();
                let mut p = s.style.fill_paint();
                remap_paint(&mut p, old, new, None);
                s.style.fill_paint = Some(p);
            }
        }
    }
    if SwatchPaint::from_paint(&s.style.stroke_paint()).as_ref() == Some(old) {
        match new {
            SwatchPaint::Solid { color } => s.style.set_stroke_color(*color),
            _ => {
                s.style.stroke = new.primary_color();
                let mut p = s.style.stroke_paint();
                remap_paint(&mut p, old, new, None);
                s.style.stroke_paint = Some(p);
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_swatch_files_accept_a_utf8_byte_order_mark() {
        let text = file_json(&default_set());
        let expected = parse_file(&text).unwrap();
        assert!(!expected.is_empty());
        assert_eq!(parse_file(&format!("\u{feff}{text}")).unwrap(), expected);
    }

    #[test]
    fn tagged_swatch_edit_syncs_fills_strokes_text_groups_and_symbols_with_undo() {
        use anicraft_doc::ElementKind;

        let mut s = Session::default();
        let added = s.execute("swatch.add", &json!({"color": "#ff2244", "name": "Hero Red", "tagged": true})).unwrap();
        let idx = added["index"].as_u64().unwrap();
        assert!(s.doc.swatches[idx as usize].tagged);

        // Build artwork using Hero Red (shape fill+stroke, another unrelated shape, text, and a Library symbol).
        s.execute("draw.rect", &json!({"x": 10, "y": 10, "w": 60, "h": 40, "fill": "#ff2244", "stroke": "#ff2244"})).unwrap();
        s.execute("draw.rect", &json!({"x": 100, "y": 10, "w": 40, "h": 40, "fill": "#00cc66", "stroke": "#003399"})).unwrap();
        s.execute("text.create", &json!({"text": "Hi", "x": 10, "y": 80, "color": "#ff2244"})).unwrap();

        s.execute("library.new_symbol", &json!({"name": "Badge", "kind": "graphic", "edit": true})).unwrap();
        s.execute("draw.rect", &json!({"x": 0, "y": 0, "w": 30, "h": 30, "fill": "#ff2244"})).unwrap();

        // Untagging leaves document shapes alone on edit; re-tagging syncs them globally.
        s.execute("swatch.set_tag", &json!({"index": idx, "tagged": false})).unwrap();
        let no_sync = s.execute("swatch.edit", &json!({"index": idx, "color": "#ff5500"})).unwrap();
        assert_eq!(no_sync["changed"], 0);
        s.undo().unwrap();

        s.execute("swatch.set_tag", &json!({"index": idx, "tagged": true})).unwrap();
        let synced = s.execute("swatch.edit", &json!({"index": idx, "color": "#1188ee"})).unwrap();
        assert_eq!(synced["tagged"], true);
        assert!(synced["changed"].as_u64().unwrap() >= 3, "expected fill+stroke, text, and symbol shape to sync: {synced}");

        let target = Rgba::hex(0x1188ee);
        let stage_els = &s.doc.timeline(0).layers[0].keyframes[0].elements;
        let ElementKind::Shape(hero) = &stage_els[0].kind else { panic!() };
        assert_eq!(hero.fill, Some(anicraft_doc::Paint::Solid(target)));
        assert_eq!(hero.stroke.as_ref().map(|st| st.color), Some(target));
        let ElementKind::Shape(other) = &stage_els[1].kind else { panic!() };
        assert_eq!(other.fill, Some(anicraft_doc::Paint::Solid(Rgba::hex(0x00cc66))));
        assert_eq!(other.stroke.as_ref().map(|st| st.color), Some(Rgba::hex(0x003399)));
        let ElementKind::Text(tb) = &stage_els[2].kind else { panic!() };
        assert_eq!(tb.color, target);
        let ElementKind::Shape(sym_sh) = &s.doc.library[0].timeline.layers[0].keyframes[0].elements[0].kind else { panic!() };
        assert_eq!(sym_sh.fill, Some(anicraft_doc::Paint::Solid(target)));

        // Single undo restores all synced shapes, text, symbols, and swatch.
        s.undo().unwrap();
        assert_eq!(s.doc.swatches[idx as usize].paint, SwatchPaint::Solid { color: Rgba::hex(0xff2244) });
        let ElementKind::Shape(hero_back) = &s.doc.timeline(0).layers[0].keyframes[0].elements[0].kind else { panic!() };
        assert_eq!(hero_back.fill, Some(anicraft_doc::Paint::Solid(Rgba::hex(0xff2244))));
    }
}
