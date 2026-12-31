//! File › File Info dialog: editable document metadata and live project stats (P-050).

use crate::app::App;
use eframe::egui;
use serde_json::json;

#[derive(Default)]
pub struct State {
    pub open: bool,
    title: String,
    author: String,
    description: String,
    tags: String,
}

/// Opens the File Info window seeded from the active document's metadata.
pub fn open(app: &mut App) {
    let m = &app.s.doc.meta;
    app.file_info.title = m.title.clone();
    app.file_info.author = m.author.clone();
    app.file_info.description = m.description.clone();
    app.file_info.tags = m.tags.clone();
    app.file_info.open = true;
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.file_info.open {
        return;
    }
    let mut open = app.file_info.open;
    let mut save_req = false;
    let mut reload_req = false;
    let st = app.s.doc.stage;
    let scenes = app.s.doc.scenes.len();
    let layers = app.s.timeline().layers.len();
    let frames = app.s.doc.frame_count();
    let secs = frames as f32 / st.fps.max(1.0);
    let symbols = app.s.doc.library.len();
    let bitmaps = app.s.doc.bitmaps.len();
    let sounds = app.s.doc.sounds.len();
    let doc_class = app.s.doc.document_class.clone();
    let dirty = app.file_info.title != app.s.doc.meta.title
        || app.file_info.author != app.s.doc.meta.author
        || app.file_info.description != app.s.doc.meta.description
        || app.file_info.tags != app.s.doc.meta.tags;

    crate::windows::new(ctx, tr!("File Info"))
        .id(egui::Id::unique("file_info_win"))
        .open(&mut open)
        .resizable(true)
        .default_width(340.0)
        .max_height((ctx.content_rect().height() - 48.0).max(200.0))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
                ui.strong(tr!("Metadata"));
                egui::Grid::new("file_info_meta").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label(tr!("Title"));
                    ui.add(egui::TextEdit::singleline(&mut app.file_info.title).desired_width(210.0).hint_text(tr!("Untitled animation")));
                    ui.end_row();
                    ui.label(tr!("Author"));
                    ui.add(egui::TextEdit::singleline(&mut app.file_info.author).desired_width(210.0).hint_text(tr!("Creator name")));
                    ui.end_row();
                    ui.label(tr!("Tags"));
                    ui.add(egui::TextEdit::singleline(&mut app.file_info.tags).desired_width(210.0).hint_text(tr!("cartoon, 2d, character")));
                    ui.end_row();
                    ui.label(tr!("Notes"));
                    ui.add(egui::TextEdit::multiline(&mut app.file_info.description).desired_rows(3).desired_width(210.0).hint_text(tr!("Description or production notes…")));
                    ui.end_row();
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled(dirty, egui::Button::new(tr!("Save Metadata"))).clicked() {
                        save_req = true;
                    }
                    if ui.add_enabled(dirty, egui::Button::new(tr!("Revert"))).clicked() {
                        reload_req = true;
                    }
                });
                ui.separator();
                ui.strong(tr!("Document Stats"));
                egui::Grid::new("file_info_stats").num_columns(2).spacing([14.0, 4.0]).show(ui, |ui| {
                    ui.label(tr!("Stage"));
                    ui.label(tr!("{w} × {h} px", w = st.width, h = st.height));
                    ui.end_row();
                    ui.label(tr!("Frame rate"));
                    ui.label(format!("{:.2} fps", st.fps));
                    ui.end_row();
                    ui.label(tr!("Scenes"));
                    ui.label(scenes.to_string());
                    ui.end_row();
                    ui.label(tr!("Layers (scene)"));
                    ui.label(layers.to_string());
                    ui.end_row();
                    ui.label(tr!("Total frames"));
                    let secs_s = format!("{secs:.2}");
                    ui.label(tr!("{frames} ({secs} s)", frames = frames, secs = secs_s));
                    ui.end_row();
                    ui.label(tr!("Library"));
                    ui.label(tr!("{symbols} symbols · {bitmaps} bitmaps · {sounds} sounds", symbols = symbols, bitmaps = bitmaps, sounds = sounds));
                    ui.end_row();
                    if !doc_class.is_empty() {
                        ui.label(tr!("Document class"));
                        ui.label(doc_class);
                        ui.end_row();
                    }
                });
            });
        });

    if save_req {
        let payload = json!({
            "title": app.file_info.title,
            "author": app.file_info.author,
            "description": app.file_info.description,
            "tags": app.file_info.tags,
        });
        if app.run("doc.set_meta", payload).is_some() {
            app.status_ok(tr!("Saved document metadata."));
        }
    } else if reload_req {
        let m = &app.s.doc.meta;
        app.file_info.title = m.title.clone();
        app.file_info.author = m.author.clone();
        app.file_info.description = m.description.clone();
        app.file_info.tags = m.tags.clone();
    }
    app.file_info.open = open;
}
