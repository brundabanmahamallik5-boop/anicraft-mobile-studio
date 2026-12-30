//! Motion Presets & Copy/Paste Motion (Adobe Animate parity P-041).
//!
//! Applies ready-made, undoable motion tweens (`timeline.create_motion_tween` +
//! `motion.set_key` + `motion.set_ease`), supports copying/pasting motion tracks
//! between layers/objects, and lets artists save custom presets (persisted in
//! browser `localStorage` on web builds).

use crate::app::App;
use crate::theme::{T, Type, text};
use crate::windows;
use egui::{Align2, vec2};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[cfg(target_arch = "wasm32")]
const STORAGE_KEY: &str = "anicraft.motion_presets";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrackKey {
    /// Property key accepted by `motion.set_key` (e.g. "x", "y", "scale_x", "alpha", "rotation").
    pub property: String,
    /// Relative position along the preset duration (`0.0..=1.0`).
    pub t: f32,
    /// Value offset (for `x`, `y`, `rotation`, `skew`) or absolute percentage (for `scale_*`, `alpha`).
    pub value: f32,
    /// Whether `value` is added to the object's base property (`true`) or absolute (`false`).
    pub relative: bool,
    /// AniCraft easing preset name (e.g. "BounceOut", "QuadOut", "BackOut").
    pub ease: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub desc: String,
    pub keys: Vec<TrackKey>,
}

pub struct State {
    pub open: bool,
    pub duration: u32,
    pub save_name: String,
    pub copied: Option<Preset>,
    pub custom: Vec<Preset>,
    #[cfg(target_arch = "wasm32")]
    loaded: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            open: false,
            duration: 24,
            save_name: String::new(),
            copied: None,
            custom: Vec::new(),
            #[cfg(target_arch = "wasm32")]
            loaded: false,
        }
    }
}

impl State {
    fn ensure_loaded(&mut self) {
        #[cfg(target_arch = "wasm32")]
        if !self.loaded {
            self.loaded = true;
            if let Some(raw) = crate::web::storage_get(STORAGE_KEY)
                && let Ok(list) = serde_json::from_str::<Vec<Preset>>(&raw)
            {
                self.custom = list.into_iter().take(40).collect();
            }
        }
    }

    fn persist(&self) {
        #[cfg(target_arch = "wasm32")]
        if let Ok(json) = serde_json::to_string(&self.custom) {
            let _ = crate::web::storage_set(STORAGE_KEY, &json);
        }
    }
}

fn builtin_presets() -> Vec<Preset> {
    let k = |property: &str, t: f32, value: f32, relative: bool, ease: &str| TrackKey {
        property: property.to_string(),
        t,
        value,
        relative,
        ease: ease.to_string(),
    };
    vec![
        Preset {
            name: tr!("Bounce In").into(),
            desc: tr!("Drops in & bounces to rest").into(),
            keys: vec![
                k("y", 0.0, -160.0, true, "BounceOut"),
                k("y", 1.0, 0.0, true, "Linear"),
                k("scale_y", 0.0, 90.0, false, "QuadOut"),
                k("scale_y", 1.0, 100.0, false, "Linear"),
            ],
        },
        Preset {
            name: tr!("Fade In").into(),
            desc: tr!("Smoothly appears (0% → 100%)").into(),
            keys: vec![
                k("alpha", 0.0, 0.0, false, "QuadOut"),
                k("alpha", 1.0, 100.0, false, "Linear"),
            ],
        },
        Preset {
            name: tr!("Fade Out").into(),
            desc: tr!("Smoothly fades away (100% → 0%)").into(),
            keys: vec![
                k("alpha", 0.0, 100.0, false, "QuadIn"),
                k("alpha", 1.0, 0.0, false, "Linear"),
            ],
        },
        Preset {
            name: tr!("Slide Left").into(),
            desc: tr!("Enters smoothly from left").into(),
            keys: vec![
                k("x", 0.0, -240.0, true, "CubicOut"),
                k("x", 1.0, 0.0, true, "Linear"),
            ],
        },
        Preset {
            name: tr!("Slide Right").into(),
            desc: tr!("Enters smoothly from right").into(),
            keys: vec![
                k("x", 0.0, 240.0, true, "CubicOut"),
                k("x", 1.0, 0.0, true, "Linear"),
            ],
        },
        Preset {
            name: tr!("Pulse Pop").into(),
            desc: tr!("Snappy scale pop & settle").into(),
            keys: vec![
                k("scale_x", 0.0, 100.0, false, "BackOut"),
                k("scale_y", 0.0, 100.0, false, "BackOut"),
                k("scale_x", 0.45, 125.0, false, "QuadInOut"),
                k("scale_y", 0.45, 125.0, false, "QuadInOut"),
                k("scale_x", 0.78, 92.0, false, "QuadOut"),
                k("scale_y", 0.78, 92.0, false, "QuadOut"),
                k("scale_x", 1.0, 100.0, false, "Linear"),
                k("scale_y", 1.0, 100.0, false, "Linear"),
            ],
        },
        Preset {
            name: tr!("Spin 360°").into(),
            desc: tr!("Smooth full rotation").into(),
            keys: vec![
                k("rotation", 0.0, 0.0, true, "QuadInOut"),
                k("rotation", 1.0, 360.0, true, "Linear"),
            ],
        },
        Preset {
            name: tr!("Zoom In").into(),
            desc: tr!("Scales up from 25% with fade").into(),
            keys: vec![
                k("scale_x", 0.0, 25.0, false, "BackOut"),
                k("scale_y", 0.0, 25.0, false, "BackOut"),
                k("scale_x", 1.0, 100.0, false, "Linear"),
                k("scale_y", 1.0, 100.0, false, "Linear"),
                k("alpha", 0.0, 0.0, false, "QuadOut"),
                k("alpha", 1.0, 100.0, false, "Linear"),
            ],
        },
    ]
}

fn ensure_motion_span(app: &mut App) -> Option<(u32, u32)> {
    let f = app.s.frame;
    let in_motion = app.s.active_layer().and_then(|l| l.keyframe_at(f)).is_some_and(|k| k.motion.is_some());
    if !in_motion {
        let has_art = app.s.active_layer().and_then(|l| l.keyframe_at(f)).is_some_and(|k| !k.elements.is_empty());
        if !has_art {
            app.status_err(tr!("Select a layer with artwork on this frame first."));
            return None;
        }
        app.run("timeline.create_motion_tween", json!({}))?;
    }
    let layer = app.s.active_layer()?;
    let kf = layer.keyframe_at(app.s.frame)?;
    Some((kf.start, kf.duration.max(1)))
}

fn current_base_value(info: &Value, prop: &str) -> f32 {
    info.get("values")
        .and_then(|v| v.get(prop))
        .and_then(Value::as_f64)
        .map_or(0.0, |n| n as f32)
}

pub fn apply_preset(app: &mut App, preset: &Preset) {
    let Some((start, cur_dur)) = ensure_motion_span(app) else {
        return;
    };
    let dur = app.motion_presets.duration.max(2);
    // Grow span if shorter than requested preset duration.
    if cur_dur < dur {
        let add = dur - cur_dur;
        app.run("timeline.insert_frame", json!({"frame": start + cur_dur - 1, "count": add}));
    }
    let span_len = app
        .s
        .active_layer()
        .and_then(|l| l.keyframe_at(start))
        .map_or(dur, |k| k.duration.max(2));
    let info = app.run("motion.info", json!({"frame": start})).unwrap_or(Value::Null);
    let mut bases = std::collections::BTreeMap::<String, f32>::new();
    for tk in &preset.keys {
        let base = *bases.entry(tk.property.clone()).or_insert_with(|| current_base_value(&info, &tk.property));
        let frame = start + ((span_len - 1) as f32 * tk.t.clamp(0.0, 1.0)).round() as u32;
        let val = if tk.relative { base + tk.value } else { tk.value };
        app.run("motion.set_key", json!({"property": tk.property, "value": val, "frame": frame}));
        if tk.ease != "Linear" {
            app.run("motion.set_ease", json!({"property": tk.property, "easing": tk.ease, "frame": frame}));
        }
    }
    app.run("timeline.goto", json!({"frame": start}));
    app.status_ok(tr!("Applied motion preset “{name}”. Press Play to preview!", name = preset.name));
}

pub fn capture_current(app: &mut App, name: String) -> Option<Preset> {
    let info = app.run("motion.info", json!({}))?;
    let tracks = info.get("tracks")?.as_array()?;
    let layer = app.s.active_layer()?;
    let kf = layer.keyframe_at(app.s.frame)?;
    let start = kf.start;
    let span = kf.duration.saturating_sub(1).max(1) as f32;
    let mut keys = Vec::new();
    for tr in tracks {
        let prop = tr.get("property").and_then(Value::as_str)?;
        if prop.starts_with("filter.") {
            continue;
        }
        let relative = matches!(prop, "x" | "y" | "rotation" | "skew");
        let Some(klist) = tr.get("keys").and_then(Value::as_array) else { continue };
        let origin = klist
            .first()
            .and_then(|k| k.get("value"))
            .and_then(Value::as_f64)
            .map_or(0.0, |v| v as f32);
        for k in klist {
            let Some(frame) = k.get("frame").and_then(Value::as_u64).map(|v| v as u32) else { continue };
            let Some(value) = k.get("value").and_then(Value::as_f64).map(|v| v as f32) else { continue };
            let t = ((frame.saturating_sub(start)) as f32 / span).clamp(0.0, 1.0);
            let ease = k.get("ease").and_then(Value::as_str).unwrap_or("Linear").to_string();
            let stored = if relative { value - origin } else { value };
            keys.push(TrackKey { property: prop.to_string(), t, value: stored, relative, ease });
        }
    }
    if keys.is_empty() {
        app.status_err(tr!("No motion keyframes found on this frame."));
        return None;
    }
    Some(Preset { name, desc: tr!("Saved motion preset").into(), keys })
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.motion_presets.open {
        return;
    }
    app.motion_presets.ensure_loaded();
    let mut open = app.motion_presets.open;
    let content = ctx.content_rect();
    let win_w = (content.width() - 24.0).clamp(260.0, 380.0);
    let max_h = (content.height() - 48.0).max(200.0);
    windows::new(ctx, tr!("Motion Presets"))
        .id(egui::Id::unique("motion_presets_win"))
        .open(&mut open)
        .resizable(true)
        .collapsible(false)
        .pivot(Align2::CENTER_CENTER)
        .default_pos(content.center())
        .default_size(vec2(win_w, max_h.min(390.0)))
        .show(ctx, |ui| {
            ui.set_max_width(win_w);
            ui.horizontal(|ui| {
                ui.label(text(Type::Label, tr!("Length:")).color(T.text_dim));
                for d in [12u32, 24, 36, 48] {
                    if ui.selectable_label(app.motion_presets.duration == d, format!("{d}f")).clicked() {
                        app.motion_presets.duration = d;
                    }
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr!("Copy Motion")).on_hover_text(tr!("Copy this frame's motion tween")).clicked()
                    && let Some(p) = capture_current(app, tr!("Copied Motion").into())
                {
                    app.motion_presets.copied = Some(p);
                    app.status_ok(tr!("Motion copied! Select another object & tap Paste Motion."));
                }
                let has_copy = app.motion_presets.copied.is_some();
                if ui.add_enabled(has_copy, egui::Button::new(tr!("Paste Motion"))).clicked()
                    && let Some(p) = app.motion_presets.copied.clone()
                {
                    apply_preset(app, &p);
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().max_height((max_h - 140.0).max(110.0)).show(ui, |ui| {
                ui.label(text(Type::Heading, tr!("Built-in Presets")).color(T.text_dim));
                ui.add_space(4.0);
                let builtins = builtin_presets();
                ui.horizontal_wrapped(|ui| {
                    for p in &builtins {
                        let btn = ui.add_sized(vec2(106.0, 32.0), egui::Button::new(&p.name));
                        if btn.on_hover_text(&p.desc).clicked() {
                            apply_preset(app, p);
                        }
                    }
                });
                if !app.motion_presets.custom.is_empty() {
                    ui.add_space(8.0);
                    ui.label(text(Type::Heading, tr!("My Saved Presets")).color(T.text_dim));
                    let mut remove_idx = None;
                    let mut apply_item = None;
                    for (idx, p) in app.motion_presets.custom.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui.button(&p.name).clicked() {
                                apply_item = Some(p.clone());
                            }
                            if ui.small_button("×").on_hover_text(tr!("Delete preset")).clicked() {
                                remove_idx = Some(idx);
                            }
                        });
                    }
                    if let Some(p) = apply_item {
                        apply_preset(app, &p);
                    }
                    if let Some(i) = remove_idx
                        && i < app.motion_presets.custom.len()
                    {
                        app.motion_presets.custom.remove(i);
                        app.motion_presets.persist();
                    }
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut app.motion_presets.save_name).hint_text(tr!("Preset name…")).desired_width(140.0));
                if ui.button(tr!("Save Current")).clicked() {
                    let name = app.motion_presets.save_name.trim().to_string();
                    let final_name = if name.is_empty() {
                        tr!("Preset {n}", n = app.motion_presets.custom.len() + 1).to_string()
                    } else {
                        name
                    };
                    if let Some(p) = capture_current(app, final_name) {
                        app.motion_presets.custom.push(p);
                        app.motion_presets.save_name.clear();
                        app.motion_presets.persist();
                        app.status_ok(tr!("Saved custom motion preset."));
                    }
                }
            });
        });
    app.motion_presets.open = open;
}
