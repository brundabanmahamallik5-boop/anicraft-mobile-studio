//! The Scenes panel (`Window › Scenes`, `Shift+F2`): lists the movie's scenes in playback order
//! and lets the user switch, add, duplicate, inline-rename, reorder and delete scenes. Every edit
//! delegates to a `scene.*` engine command so undo/redo and timeline state stay consistent.

use crate::a11y::{self, Named};
use crate::app::App;
use crate::icons::{self, Icon};
use crate::theme::{T, TARGET, Type, text};
use egui::{Color32, Key, Rect, Role, Sense, Stroke, StrokeKind, pos2, vec2};
use serde_json::json;

/// Transient UI state for the Scenes panel (view-only, never saved to the document).
#[derive(Clone, Debug, Default)]
pub struct ScenesState {
    /// Scene index and buffer while inline-renaming a scene row.
    pub rename: Option<(usize, String)>,
    /// Requests keyboard focus on the inline rename field on its first frame.
    pub focus_rename: bool,
}

enum Act {
    Select(usize),
    StartRename(usize, String),
    CommitRename(usize, String),
    CancelRename,
    New,
    Duplicate(usize),
    MoveUp(usize),
    MoveDown(usize),
    Delete(usize),
}

fn bar_button(ui: &mut egui::Ui, tip: &str, icon: Icon, enabled: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(TARGET, TARGET), if enabled { Sense::click() } else { Sense::hover() });
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, T.rc(), T.hover);
    }
    let colour = if !enabled {
        T.text_faint
    } else if resp.hovered() {
        T.icon_hot
    } else {
        T.icon
    };
    icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(16.0, 16.0)), icon, colour);
    a11y::control(ui, &resp, Role::Button, tip, None);
    resp.on_hover_text(tip)
}

pub fn panel(app: &mut App, ui: &mut egui::Ui) {
    let scenes = app.s.doc.scenes.clone();
    let count = scenes.len();
    let cur = app.s.scene.min(count.saturating_sub(1));
    if app.scenes_panel.rename.as_ref().is_some_and(|(i, _)| *i >= count) {
        app.scenes_panel.rename = None;
    }

    let mut act: Option<Act> = None;

    ui.horizontal_wrapped(|ui| {
        let total_frames = app.s.doc.frame_count();
        ui.label(text(
            Type::Caption,
            trn!("{n} scene · {f} frames total", "{n} scenes · {f} frames total", count, f = total_frames),
        ));
    });
    ui.add_space(4.0);

    let list_max_h = (ui.available_height() - TARGET - 36.0).max(80.0);
    egui::ScrollArea::vertical()
        .id_salt("scenes_list")
        .max_height(list_max_h)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            let row_w = ui.available_width().max(40.0);
            for (i, sc) in scenes.iter().enumerate() {
                let active = i == cur;
                let frames = sc.timeline.frame_count();
                if let Some((ri, ref mut buf)) = app.scenes_panel.rename
                    && ri == i
                {
                    let edit = egui::TextEdit::singleline(buf)
                        .id_salt(("scene_rename_field", i))
                        .desired_width((row_w - 8.0).max(40.0))
                        .hint_text(tr!("Scene name"));
                    let resp = ui.add(edit).named(&tr!("Rename scene {n}", n = i + 1));
                    if std::mem::take(&mut app.scenes_panel.focus_rename) {
                        resp.request_focus();
                    }
                    if ui.input(|inp| inp.key_pressed(Key::Escape)) {
                        act = Some(Act::CancelRename);
                    } else if (resp.lost_focus() && ui.input(|inp| inp.key_pressed(Key::Enter))) || resp.lost_focus() {
                        act = Some(Act::CommitRename(i, buf.clone()));
                    }
                    continue;
                }

                let (rect, resp) = ui.allocate_exact_size(vec2(row_w, TARGET), Sense::click());
                if ui.is_rect_visible(rect) {
                    let bg = if active {
                        T.active
                    } else if resp.hovered() {
                        T.hover
                    } else {
                        Color32::TRANSPARENT
                    };
                    if bg != Color32::TRANSPARENT {
                        ui.painter().rect_filled(rect, T.rc(), bg);
                    }
                    if active {
                        ui.painter().rect_stroke(rect, T.rc(), Stroke::new(1.0, T.accent), StrokeKind::Inside);
                    }
                    let fg = if active { T.on_active } else { T.text };
                    let dim = if active { T.on_active } else { T.text_dim };
                    let frames_txt = trn!("{n} frame", "{n} frames", frames);
                    let frames_galley = ui.painter().layout_no_wrap(frames_txt.clone(), crate::theme::font(Type::DataSmall), dim);
                    let badge_w = frames_galley.rect.width();
                    let left_pad = 8.0;
                    let right_pad = 8.0;
                    let max_title_w = (rect.width() - left_pad - right_pad - badge_w - 8.0).max(20.0);
                    let title = format!("{}. {}", i + 1, sc.name); // i18n-exempt: indexed scene title pattern
                    let mut job = egui::text::LayoutJob::simple_singleline(title, crate::theme::font(Type::Body), fg);
                    job.wrap = egui::text::TextWrapping { max_width: max_title_w, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
                    let title_galley = ui.painter().layout_job(job);
                    ui.painter().galley(pos2(rect.left() + left_pad, rect.center().y - title_galley.rect.height() * 0.5), title_galley, fg);
                    ui.painter().galley(pos2((rect.right() - right_pad - badge_w).max(rect.left() + left_pad), rect.center().y - frames_galley.rect.height() * 0.5), frames_galley, dim);
                }

                let frames_label = trn!("{n} frame", "{n} frames", frames);
                let row_name = tr!("Scene {n}: {name} ({frames})", n = i + 1, name = sc.name.as_str(), frames = frames_label);
                a11y::control(ui, &resp, Role::Button, &row_name, Some(active));
                let resp = resp.on_hover_text(tr!("Click to switch to this scene; double-click to rename"));
                if resp.double_clicked() {
                    act = Some(Act::StartRename(i, sc.name.clone()));
                } else if resp.clicked() && !active {
                    act = Some(Act::Select(i));
                }
                resp.context_menu(|ui| {
                    if ui.button(tr!("Rename Scene")).clicked() {
                        act = Some(Act::StartRename(i, sc.name.clone()));
                        ui.close();
                    }
                    if ui.button(tr!("Duplicate Scene")).clicked() {
                        act = Some(Act::Duplicate(i));
                        ui.close();
                    }
                    if ui.add_enabled(i > 0, egui::Button::new(tr!("Move Earlier"))).clicked() {
                        act = Some(Act::MoveUp(i));
                        ui.close();
                    }
                    if ui.add_enabled(i + 1 < count, egui::Button::new(tr!("Move Later"))).clicked() {
                        act = Some(Act::MoveDown(i));
                        ui.close();
                    }
                    ui.separator();
                    if ui.add_enabled(count > 1, egui::Button::new(tr!("Delete Scene"))).clicked() {
                        act = Some(Act::Delete(i));
                        ui.close();
                    }
                });
            }
        });

    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if bar_button(ui, tr!("Add a new scene after the current scene"), Icon::Plus, count < anicraft_engine::doc::MAX_SCENES).clicked() {
            act = Some(Act::New);
        }
        if bar_button(ui, tr!("Duplicate the active scene"), Icon::Copy, count < anicraft_engine::doc::MAX_SCENES).clicked() {
            act = Some(Act::Duplicate(cur));
        }
        if bar_button(ui, tr!("Move the active scene earlier"), Icon::ChevronUp, cur > 0).clicked() {
            act = Some(Act::MoveUp(cur));
        }
        if bar_button(ui, tr!("Move the active scene later"), Icon::ChevronDown, cur + 1 < count).clicked() {
            act = Some(Act::MoveDown(cur));
        }
        if bar_button(ui, tr!("Delete the active scene"), Icon::Trash, count > 1).clicked() {
            act = Some(Act::Delete(cur));
        }
        if let Some(sc) = scenes.get(cur)
            && ui.small_button(tr!("Rename")).on_hover_text(tr!("Rename the active scene")).clicked()
        {
            act = Some(Act::StartRename(cur, sc.name.clone()));
        }
    });

    if let Some(act) = act {
        match act {
            Act::Select(i) => {
                app.scenes_panel.rename = None;
                app.run("scene.select", json!({"scene": i}));
            }
            Act::StartRename(i, name) => {
                app.scenes_panel.rename = Some((i, name));
                app.scenes_panel.focus_rename = true;
            }
            Act::CommitRename(i, name) => {
                app.scenes_panel.rename = None;
                let trimmed = name.trim();
                if !trimmed.is_empty() && scenes.get(i).is_some_and(|sc| sc.name != trimmed) {
                    app.run("scene.rename", json!({"scene": i, "name": trimmed}));
                }
            }
            Act::CancelRename => {
                app.scenes_panel.rename = None;
            }
            Act::New => {
                app.scenes_panel.rename = None;
                app.run("scene.new", json!({}));
            }
            Act::Duplicate(i) => {
                app.scenes_panel.rename = None;
                app.run("scene.duplicate", json!({"scene": i}));
            }
            Act::MoveUp(i) => {
                app.scenes_panel.rename = None;
                app.run("scene.move_up", json!({"scene": i}));
            }
            Act::MoveDown(i) => {
                app.scenes_panel.rename = None;
                app.run("scene.move_down", json!({"scene": i}));
            }
            Act::Delete(i) => {
                app.scenes_panel.rename = None;
                app.run("scene.delete", json!({"scene": i}));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dock::Panel;
    use std::path::PathBuf;

    #[test]
    fn scenes_panel_lists_adds_renames_reorders_and_deletes_scenes() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        crate::theme::apply(&ctx);
        let mut app = App::with_context(&ctx, anicraft_engine::Session::default(), Some(PathBuf::from("unused.png")));
        app.show_panel(Panel::Scenes);
        assert_eq!(app.s.doc.scenes.len(), 1);
        app.run("scene.new", json!({"name": "Intro"}));
        app.run("scene.new", json!({"name": "Ending"}));
        assert_eq!(app.s.doc.scenes.len(), 3);
        assert_eq!(app.s.scene, 2);

        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))), ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| app.frame(ui));
        out.textures_delta.clear();
        let update = out.platform_output.accesskit_update.expect("accesskit tree");
        let labels: Vec<String> = update.nodes.iter().filter_map(|(_, n)| n.label().map(str::to_string)).collect();
        assert!(labels.iter().any(|l| l.contains("Intro")), "Intro scene rendered: {labels:?}");
        assert!(labels.iter().any(|l| l.contains("Ending")), "Ending scene rendered: {labels:?}");

        app.run("scene.rename", json!({"scene": 1, "name": "Prologue"}));
        app.run("scene.move_up", json!({"scene": 2}));
        assert_eq!(app.s.doc.scenes[1].name, "Ending");
        assert_eq!(app.s.doc.scenes[2].name, "Prologue");
        app.run("scene.delete", json!({"scene": 1}));
        assert_eq!(app.s.doc.scenes.len(), 2);
    }
}
