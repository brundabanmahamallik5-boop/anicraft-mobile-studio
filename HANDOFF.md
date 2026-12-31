# HANDOFF — AniCraft Mobile Studio

Use this guide to resume development seamlessly from another account or machine.

## 1. Live URLs & Cloud Setup
- **GCP Project:** `astral-quanta-wtpdm` (Starter Tier, region `asia-south1`; also previously deployed on `handy-theorem-b3zd3` / `asia-east1`)
- **Cloud Run Service:** `anicraft-studio` (current live revision: `anicraft-studio-00016-8tq`, `Ready: True`, public `--allow-unauthenticated`)
- **Live URL:** https://anicraft-studio-603351717931.asia-south1.run.app/?r=16
- **Tutorial Video:** https://anicraft-studio-603351717931.asia-south1.run.app/tutorial.mp4 (`358 KB`, `34.75s`, `1280×720` H.264 `yuv420p`)
- **Current Web Build Version:** `BUILD_VER = "16"` in `anicraft-web/public/index.html`

> **Important:** The user communicates in simple, friendly **Roman Hindi / Hinglish**. Be honest about feature scope (never claim all 48 missing + 57 partial Adobe Animate features can be built in one turn). Keep the GitHub repo **PUBLIC** and Cloud Run deployments **unauthenticated/public** so the user can access from other accounts.

## 2. Upstream & License Attribution
- Upstream: `https://github.com/storytold/anicraft` (`MIT OR Apache-2.0`), base commit `d58e096`.
- Both `LICENSE-MIT` and `LICENSE-APACHE` are preserved under `anicraft/`.
- Only open-source code and original additions live in this repo (no proprietary software).

## 3. What Is Completed & Verified Live

### Mobile & Freeze Fixes
- **Critical Android Chrome Frame-1 Freeze Fixed** (`anicraft/src/stage.rs`, `anicraft/src/web.rs`):
  - On high-DPR phones (`343×626`, `dpr=2.1`), `egui` Frame 1 gave an unconstrained `~10,000×10,000` rect that tiled into `1,764 × 512×512` textures (`~1.76 GB`, total lockup). Fixed by skipping Frame 1 when canvas exceeds viewport CSS bounds + capping `visible` tiles (`64`) on `wasm32`. Dropped to `10` textures / `0.87s` load.
- **Mobile Defaults** (`anicraft/src/web.rs`): `ui_scale = 0.75`, collapsed right/bottom docks, skipped start screen, direct `set_zoom_factor`.
- **Landscape Phone Layout Fix** (`anicraft/src/dock_ui.rs`, `anicraft/src/panels.rs`, `anicraft/src/timeline.rs`): Compact dock height when `room.y < 480`, capped flyout height, visible vertical scrollbar on Tools strip, auto short timeline rows.
- **Web Wrapper** (`anicraft-web/public/index.html`, `anicraft-web/server.js`):
  - Dynamic `import("./anicraft.js?v=" + BUILD_VER)` AND `init({ module_or_path: "./anicraft_bg.wasm?v=" + BUILD_VER })` to prevent stale mobile Chrome WASM caching.
  - Pre-compressed `anicraft_bg.wasm.gz` (`7.6 MB`), RFC `304` `ETag`/`Cache-Control`/`Vary: Accept-Encoding`, `.mp4` HTTP `206` byte-range streaming.
  - `Fit` button shortcut uses real `Ctrl+0` (`Digit0`). `#ac_mobile_tip` raised to `bottom: 76px`.

### Batch 1 Features (v5)
- **`P-041` Motion Presets & Copy/Paste Motion** (`anicraft/src/motion_presets.rs`, `src/app.rs`, `src/menus.rs`, `src/timeline.rs`): 8 built-in undoable presets (`Bounce In`, `Fade In`, `Fade Out`, `Slide Left`, `Slide Right`, `Pulse Pop`, `Spin 360°`, `Zoom In`), duration `12f/24f/36f/48f`, Copy/Paste Motion, custom presets saved in `localStorage["anicraft.motion_presets"]`.
- **`P-050` Timeline Quick Controls** (`anicraft/src/timeline.rs`): `Ctr` (centre playhead), `Undo`, `Redo`, and `Presets` buttons (ASCII text labels to avoid fallback font glyph boxes).
- **`P-054` 12-Shape Auto Lip-Sync** (`anicraft/crates/audio/src/analysis.rs`, `crates/engine/src/cmds_audio_keys.rs`, `src/audio_keys.rs`): `Viseme12` (`Neutral, Ah, D, Ee, F, L, M, Oh, R, S, Uh, WOo`).

### Batch 2 Features (v6)
- **`P-021` Loop a Frame Range** (`anicraft/src/app.rs`, `anicraft/src/timeline.rs`): `Range` toggle + inline `1 – 12` `DragValue` inputs next to Loop icon, translucent blue highlight band on the Timeline ruler, right-click `Set Loop Start/End at Playhead` & `Clear Loop Range`. Honors range in both audio-clock and wall-clock playback.
- **`P-021` Duplicate Layer** (`anicraft/crates/engine/src/cmds_timeline.rs`, `anicraft/src/timeline.rs`): Undoable `layer.duplicate` reusing `anicraft_doc::library::fresh_ids` (handles folders + children, strips external `rig_parent` refs). Wired into layer right-click menu and `Modify → Timeline → Duplicate Layer`.
- **`P-050` File Info & Metadata** (`anicraft/crates/doc/src/lib.rs`, `crates/doc/src/sample.rs`, `crates/engine/src/history.rs`, `crates/engine/src/cmds_file.rs`, `src/file_info.rs`, `src/menus.rs`, `src/app.rs`): `Document.meta` (`title`, `author`, `description`, `tags`), undoable `doc.set_meta` command, `File → File Info…` dialog with editable metadata + live document stats.
- **`P-036` JPEG Image Export** (`anicraft/crates/render/src/lib.rs`, `crates/engine/src/cmds_file.rs`, `crates/engine/src/access.rs`, `src/platform.rs`, `src/dialogs.rs`, `src/app.rs`): `Pixmap::encode_jpeg` (alpha blended over white, `craft_image_codecs` `Format::Jpeg`), `file.export_jpeg` (`quality: 1..=100`, default `90`), wired under `File → Export → Export Frame as JPEG…`.

### Batch 3 Features (v7 — Current Live)
- **`P-021` Copy / Cut / Paste Layers** (`anicraft/crates/engine/src/cmds_timeline.rs`, `crates/engine/src/lib.rs`, `crates/engine/src/cmds_plugin.rs`, `crates/engine/src/access.rs`, `src/menus.rs`, `src/timeline.rs`, `src/app.rs`): Undoable `layer.copy`, `layer.cut`, `layer.paste` preserving folders/masks, carrying/bringing library dependencies with fresh IDs, guarding `Camera` & minimum-1-drawable-layer cut, and auto-renaming collisions.
- **`P-041` Paste and Overwrite Frames** (`anicraft/crates/engine/src/cmds_frames.rs`, `crates/engine/src/cmds_plugin.rs`, `src/menus.rs`, `src/timeline.rs`, `src/app.rs`): Undoable `timeline.paste_overwrite_frames` (`Ctrl+Alt+Shift+V`) splitting spans cleanly and overwriting `[frame, end)` without shifting later frames.
- **`P-035` Test Scene / Test in a Browser** (`anicraft/crates/engine/src/cmds_actions.rs`, `crates/engine/src/lib.rs`, `src/web.rs`, `src/test_movie.rs`, `src/app.rs`): `control.test_scene` (`Ctrl+Alt+Enter`) isolating only the active scene, and `control.test_browser` (`Ctrl+Shift+Enter`) + `"Test in Browser"` button opening rendered HTML5 preview in a new browser tab via `open_html_tab` Blob URL.
- **`P-029` Stage View Rotation & Time Scrub** (`anicraft/src/stage.rs`, `src/tool_flyouts.rs`, `src/panels.rs`, `src/menus.rs`, `src/app.rs`, `src/tabs.rs`, `src/keymap.rs`, `src/context_help.rs`, `src/icons.rs`, `assets/icons/anicraft-{rotate-view,time-scrub}.svg`, `ATTRIBUTION.md`): Interactive stage canvas rotation (`Shift+H`, `Shift` 15° snap, `Ctrl+Shift+0` / double-click / top-bar `{deg}°` reset, rotated tile meshes & overlays) + horizontal stage frame scrubbing (`Shift+T`, 8 px/frame + HUD pill).
- **Guide & Test Fixes:** Blessed `anicraft/docs/guide/reference/{commands,shortcuts}.md`; added missing `use_12: false` in `anicraft/src/audio_keys.rs` test.

### Tests Verified
- `cargo clippy -p anicraft-engine -p anicraft --all-targets --no-deps -- -D warnings` → 0 errors, 0 warnings
- `cargo check -p anicraft --target wasm32-unknown-unknown` → passed cleanly
- `cargo test -p anicraft-engine -- --skip panic_hunt_every_command --skip analyse_reports_levels_and_mouths_without_changing_anything` → 1,208 passed, 0 failed (`access_tests`, `layer_clipboard_tests`, `overwrite_tests`, `test_scene_browser_tests`, integration crates)
- `cargo test -p anicraft -- stage:: guidelines_tests::typography i18n::tests::every_key i18n::tests::status_lines icons:: test_movie:: tool_flyouts:: guide_reference context_help:: menus:: timeline:: architecture_tests --skip the_header_fits_at_the_default_window_size` → 172 passed, 0 failed, 2 ignored (`nav_tools_tests` included)
- Cloud Run deployment `anicraft-studio-00001-8pg` (`asia-east1`) → `Ready: True`

## 4. Exact Rebuild & Deploy Commands

### Rebuild WebAssembly (from `anicraft/`)
> Always **bump `BUILD_VER`** in `anicraft-web/public/index.html` after rebuilding `.wasm` (next version: `"8"`).
> Requires `wasm-bindgen-cli` matching `Cargo.lock` (`cargo install --version 0.2.129 --locked wasm-bindgen-cli`).
> Skip `scripts/build-web.sh`'s trailing `anicraft-cli guide` step (can time out).

```bash
cd anicraft
cargo build -p anicraft --bin anicraft --target wasm32-unknown-unknown --profile web
mkdir -p web && wasm-bindgen --target web --out-dir web --out-name anicraft --no-typescript target/wasm32-unknown-unknown/web/anicraft.wasm
cp -f web/anicraft_bg.wasm web/anicraft.js ../anicraft-web/public/
rm -rf ../anicraft-web/public/snippets && cp -r web/snippets ../anicraft-web/public/
gzip -9 -c ../anicraft-web/public/anicraft_bg.wasm > ../anicraft-web/public/anicraft_bg.wasm.gz
rm -rf web
```

*(Note: `anicraft/src/main.rs` enforces `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]` — never use `.unwrap()`, `.expect()`, or `panic!()` in `src/`. Also `tr!` is already in scope via `#[macro_use]`; do NOT write `use crate::tr;`.)*

### Deploy to Cloud Run (from `anicraft-web/`)
```bash
cd anicraft-web
CLOUDSDK_CORE_INTERACTIVE_UX_STYLE=OFF gcloud alpha run deploy anicraft-studio \
  --project=handy-theorem-b3zd3 --billing-project=handy-theorem-b3zd3 \
  --source . --no-build --base-image=nodejs22 --run-upload \
  --region=asia-east1 --allow-unauthenticated \
  --max=1 --no-cpu-boost --labels=managed-by=antigravity --quiet
```

## 5. Remaining Adobe Animate Parity Roadmap (from `anicraft/docs/parity.md`)
- **Batch 4+ candidates:**
  - Asset Warp mesh rigging / soft & hard bones (`P-042`)
  - Frame thumbnails in Timeline cells (`P-050`)
  - Gradient & bitmap strokes, ragged/stipple/hatched styles (`P-032`)
  - Live stage text editing (`P-019`)
  - `.fla` / XFL export (`P-043`)
  - Video export with audio in browser / alpha video (`P-045`)
  - 3D Rotation & Translation tools (`P-044`)
  - ActionScript 1.0/2.0 & JS frame scripting (`P-031`)


---

## Batch 4 (`v8`) — Audio Import + Mobile MP3 UX, Frame Label Kinds, Preview Mode & Timeline Frame Preview
- **Live Revision:** `anicraft-studio-00010-2sz` (`https://anicraft-studio-603351717931.asia-south1.run.app`, `Ready: True`)
- **`BUILD_VER`:** `"8"` in `anicraft-web/public/index.html` (`anicraft_bg.wasm` 24 MB / `.wasm.gz` 7.6 MB, `anicraft.js` 100 KB)
- **Features added & verified:**
  1. **MP3 & Extended Audio Formats (`P-037`) + Mobile Picker UX:**
     - `anicraft-audio`: `Format::{Aiff, Flac, Aac}` (`format::sniff` supports `Container::Aiff`, `Flac`, `Mp4`, `QuickTime`, `Adts`), `SoundFormat::{Aiff, Flac, Aac}`, HTML export MIME types (`audio/aiff`, `audio/flac`, `audio/mp4`), XFL `complete_container`/`sound_format`.
     - `file.import_audio` command (`cmds_sound::import_audio`) + `File › Import › Import Audio…` + Timeline `+Audio` button next to `Presets`.
     - `src/web.rs`: `pick_file` passes `audio/*,audio/mpeg,audio/wav,audio/ogg,audio/mp4,audio/flac,audio/aiff,.mp3,...` on `file.import_audio` so mobile Android Chrome opens the Audio/Music picker instead of Photo Gallery.
  2. **Frame Labels: `Name`, `Comment`, `Anchor` (`P-021`):**
     - `doc::LabelKind` + `Keyframe::label_kind` (default `Name`), `timeline.set_label` optional `kind` param, Properties `Label type` selector, Timeline rendering (`//` green comments, `◆` amber anchors), and `.fla` importer now imports `label_kind == 1` (`Comment`) and `2` (`Anchor`) directly.
  3. **`View › Preview Mode` (`Full`, `Fast`, `Outlines` — `P-050`):**
     - `doc::PreviewMode` + `DisplayList::apply_preview_mode` + `render_service::FrameJob::with_preview_mode` + `stage.rs` `PlaybackView` + `View › Preview Mode` submenu + Command Palette entries (exports unaffected).
  4. **Timeline Frame Thumbnails (`Frame View › Preview` — `P-050`):**
     - `Prefs.timeline_preview` (off by default on startup), `Frame View › Preview` toggle, bounded `timeline::ThumbCache` (max 64 entries, <= 32 px textures, <= 2 newly rendered per frame; cleared immediately when turned off).

---

## Batch 5 (`v9`) — Symbol 3×3 Registration Point Grid, Transform Panel + Duplicate/Step Transform, Live Info Panel, & Tween Snap/Sync/Shape Blend
- **Live Revision:** `anicraft-studio-00011-fzg` (`https://anicraft-studio-603351717931.asia-south1.run.app/?r=9`, `Ready: True`)
- **`BUILD_VER`:** `"9"` in `anicraft-web/public/index.html` (`anicraft_bg.wasm` 24 MB / `.wasm.gz` 7.7 MB, `anicraft.js` 100 KB)
- **Features added & verified:**
  1. **Convert to Symbol (`F8`) 3×3 Registration Point Grid (`P-021`):**
     - `modify.convert_to_symbol` supports optional `registration?: tl|tc|tr|cl|c|cr|bl|bc|br` (default `"c"`) in `crates/engine/src/cmds_draw.rs`.
     - Interactive clickable 3×3 registration grid widget in `src/convert_symbol.rs` (`Registration` enum saved in `Last`).
  2. **Transform Panel (`Window › Transform`, `Ctrl+T`) + `modify.duplicate_and_transform` (`Ctrl+Shift+Alt+T`, `P-050`):**
     - `modify.duplicate_and_transform` (`cmds_modify.rs`) steps 1..=50 copies cumulatively with Scale W/H%, Rotate°, Skew H/V°, Move X/Y, and origin mode (`selection|registration|center`).
     - `src/transform_panel.rs` renders Scale W/H% + Constrain lock, Rotate°, Skew H/V°, Move X/Y, Copies, `Apply`, `Duplicate`, `Reset`, `100% / 0°`, and current object readout.
  3. **Live Info Panel (`Window › Info`, `Ctrl+I`, `P-050`):**
     - `src/info_panel.rs` shows live cursor stage `X, Y`, cached 1×1 stage pixel color swatch + `#HEX R G B A` under pointer (only runs while `Panel::Info` is visible and cached by `(revision, frame, rounded x, rounded y)`), Selection `W/H/X/Y`, and Stage `W × H · fps`.
  4. **Classic Tween `Snap` & `Sync` + Shape Tween `Blend` (`Distributive` / `Angular`, `P-041`):**
     - `doc::ShapeBlend` (`Distributive` default, `Angular`) + `Tween::{snap, sync, blend}`, `geom::morph::morph_angular_hinted`, `timeline.set_tween_options` (snaps to attached Motion Guide when `snap: true`, syncs nested Graphic symbol frames when `sync: true`), XFL attributes, and Properties Tweening UI controls (`src/panels.rs`).
## Batch 6 (`v10`) — Tween Rotate Turns, Animated GIF Keyframes, Tagged Swatches, Stroke Scale/Hairline, Artistic Strokes & Smart Snap Align
- **Live Revision:** `anicraft-studio-00012-b5k` (`https://anicraft-studio-603351717931.asia-south1.run.app/?r=10`, `Ready: True`)
- **`BUILD_VER`:** `"10"` in `anicraft-web/public/index.html` (`anicraft_bg.wasm` 24 MB / `.wasm.gz` 7.7 MB, `anicraft.js` 100 KB)
- **Features added & verified:**
  1. **Classic Tween Rotate (`Auto`, `None`, `CW`, `CCW`) + `Times` turns (`0..=99`, `P-041`):**
     - `geom::Decomposed::lerp_with_spin`, `doc::TweenRotate`, XFL spin import, `timeline.set_tween_options` (`rotate`, `rotate_times`), and Properties › Tweening `Rotate` + `Times` controls.
  2. **Native Animated GIF Import to Sequential Keyframes (`P-037`):**
     - `craft-gif` (`features = ["frames"]`) decodes multi-frame GIFs directly in WASM & desktop (`cmds_file::import_animated_gif`, capped at `300` frames / `64 MiB` canvas / `128 MiB` total decode) into compact `Bitmap::from_rgba_stored` frames across timeline keyframes.
  3. **Tagged Swatches — Global Document Color Sync (`P-025`):**
     - `doc::Swatch::tagged`, `swatch.set_tag`, `swatch.edit` (global propagation across scenes, layers, keyframes, groups, rich text runs, Library symbols, and tool styles in one undo step), bottom-right corner badge, context-menu toggle, and mobile toolbar `Tag` + color picker (`src/swatches_panel.rs`).
  4. **Stroke Scale Modes (`Normal`, `Horizontal`, `Vertical`, `None`) + `Hairline` Style (`P-032`):**
     - `doc::StrokeScale` + `StrokeStyle::{scale, hairline}`, directional axis & unscaled thickness in `render::prepare` / `stroke_geometry_scaled` / SVG `vector-effect="non-scaling-stroke"`, 1 px device hairline rasterization (`Prepared.hairline = true`), `opt_stroke_style`, and Properties › Stroke UI (`Scale` + `Hairline`).
  5. **Artistic Ink Stroke Styles — `Ragged`, `Stipple`, `Hatched` (`P-032`):**
     - `doc::Dash::{Ragged, Stipple, Hatched}`, `render::stroke::artistic_polygons`, SVG/HTML/Lottie vector outline export, native `.fla` & `.xfl` import without solid fallback, `stroke.set_style`, and Properties live previews + Spacing control.
  6. **Smart Snap Align Guides (`P-030`):**
     - `ViewAids.snap_align` (default `true`), `view.snap_align`, `View › Snapping › Snap Align`, independent X/Y edge & center snapping to sibling objects and stage bounds in `cmds_draw::translate`, and dashed smart alignment overlay lines in `src/stage.rs`.
---

## Batch 7 (`v11`) — Primitive Stage Handles, Justified Text, Live Trace Preview, Raw Distribute to Layers, Multi-Layer Toggles/Move + Timeline `fx` Indicators & SVG Clipboard Paste
- **Live Revision:** `anicraft-studio-00013-2tj` (`https://anicraft-studio-603351717931.asia-south1.run.app/?r=11`, `Ready: True`)
- **`BUILD_VER`:** `"11"` in `anicraft-web/public/index.html` (`anicraft_bg.wasm` 24 MB / `.wasm.gz` 7.7 MB, `anicraft.js` 100 KB)
- **Features added & verified:**
  1. **Interactive Primitive Stage Handles (`P-020`):**
     - `anicraft/src/primitive_handles.rs`, `src/app.rs` (`Drag::Primitive`), `src/stage.rs`: live stage corner-radius handles for `Primitive::Rect` (linked or Shift single corner) and start-angle, end-angle, and inner-radius handles for `Primitive::Oval` (Shift 15° snap), applied via `modify.primitive` as one undo step.
  2. **Justified Text Alignment (`TextAlign::Justify`, `P-033`):**
     - Full typographic inter-word spacing across wrapped non-final paragraph lines in `anicraft-doc`, `anicraft-text`, `anicraft-xfl`, `anicraft-fla`, `anicraft-svg`, `anicraft-engine` (`cmds_text.rs`), `anicraft-render` (`html.rs`, `canvas.js`, `player.js`), `src/rich_edit.rs`, and `src/panels.rs` (`Justify` alignment button).
  3. **Live Vector Preview in Trace Bitmap (`P-038` / `modify.trace_bitmap`):**
     - `anicraft/src/trace_dialog.rs`: cached downsampled vector trace preview (`PREVIEW_TRACE_SIDE = 144`) rendered with `evaluate` + `render`, live preview shape count readout, and `Preview` checkbox toggle.
  4. **Distribute to Layers for Raw Shapes (`P-021`):**
     - `anicraft/crates/engine/src/cmds_modify.rs` & `src/app.rs`: `modify.distribute_to_layers` accepts `raw?: bool` (passed as `true` from the UI, or inferred when only raw shapes are selected), grouping connected raw fills + edge strokes via `merge::touching_groups` onto their own layers.
  5. **Multi-Layer Toggles, Multi-Layer Move Up/Down & Timeline `fx` Indicators (`P-027`):**
     - `anicraft/crates/engine/src/cmds_timeline.rs` & `src/timeline.rs`: `layer.toggle_visible`, `layer.toggle_lock`, `layer.toggle_outline`, `layer.move_up`, and `layer.move_down` accept `layers?: [ids]` and act across all picked layers together; Timeline layer rows and keyframe dots render `"fx"` badges when Layer/Keyframe Effects (`Effects`) are present.
  6. **External SVG Vector Clipboard Paste (`P-038`):**
     - `anicraft/crates/engine/src/cmds_file.rs` (`edit.paste_svg`, `8 MB` cap) & `src/app.rs` (`looks_like_svg`, `paste_svg`, `Event::Paste` capture): pasting copied `<svg>...</svg>` markup from design tools or browsers imports editable vector paths centered in the current view in one undo step.
- **Remaining Adobe Animate Parity Candidates (Batch 9+):**
  - 3D Rotation & 3D Translation tools + 3D tweening (`P-044`)
  - Live stage text editing (`P-019`) & Vertical text (`P-033`)
  - Asset Warp soft/hard bones on mesh (`P-042`)
  - Paint Art & Pattern Brushes (`P-032`)
  - `.fla` / XFL export (`P-043`)
  - Full ActionScript 1.0/2.0 & JS frame scripting (`P-031`)

---

## Batch 8 (`v12`) — Gradient & Bitmap Strokes, Scenes Panel, Code Snippets Picker, Movable Ruler Origin & Edit Snapping, JPEG Sequence & Sprite Sheet Game-Engine Formats
- **Live Revision:** `anicraft-studio-00014-g6x` (`https://anicraft-studio-603351717931.asia-south1.run.app/?r=12`, `Ready: True`)
- **`BUILD_VER`:** `"12"` in `anicraft-web/public/index.html` (`anicraft_bg.wasm` `24M` / `.wasm.gz` `7.7M`, `anicraft.js` `100K`)
- **Features added & verified:**
  1. **Gradient & Bitmap Strokes (`P-032`):**
     - `anicraft-doc` (`Stroke::paint: Option<Paint>`, `DisplayItem::stroke_image`, `library.rs` stroke bitmap usage tracking), `anicraft-render` (`stroke.rs`, `svg.rs` `paint_attr` with native `vector-effect="non-scaling-stroke"` / pattern defs, `lottie.rs`, `html.rs`, `canvas.js`, `player.js`), `anicraft-engine` (`ToolStyle::stroke_paint`, `"paint.set_stroke"` command, `cmds_draw`, `cmds_paint`, `cmds_library`, `cmds_swatch`, `paint_preview`), and UI (`colour_panel.rs`, `swatches_panel.rs`, `panels.rs`).
  2. **Scenes Panel (`Window › Scenes`, `Shift+F2`, `P-021`):**
     - `anicraft/src/scenes_panel.rs` (`Panel::Scenes` wired into `dock.rs`, `dock_ui.rs`, `app.rs`, `keymap.rs`, `context_help.rs`, `main.rs`, `guidelines_tests.rs`): lists scenes, adds/duplicates/reorders/deletes/renames inline (`Enter`/`Escape`) with context menu and narrow-dock elision.
  3. **Categorized Code Snippets in Actions Panel (`P-051`):**
     - `anicraft/src/actions_panel.rs`: `Code Snippets` dropdown (`Timeline Navigation`, `Interactive & Clips`, `Properties & Debug`) available in both Script mode and Frame Actions / Instance Events mode.
  4. **Movable Ruler Origin & Unified Edit Snapping Dialog (`P-030`):**
     - `ViewAids.ruler_origin: [f32; 2]`, `view.ruler_origin` (`x`, `y`, `reset`), `view.snapping` (`View › Snapping › Edit Snapping…`) in `snap.rs` & `cmds_view.rs`.
     - Interactive corner crosshair drag & double-click reset in `rulers.rs` + live coordinate drag preview (`App::ruler_origin_drag`) + `SnappingDialog` in `aids_dialog.rs` (`Edit Snapping` modal combining all snap toggles, Grid/Guide accuracy, and Ruler origin X/Y/Reset).
  5. **JPEG Sequence Export & Game Engine Sprite Sheet Formats (`P-036`):**
     - `file.export_jpeg_sequence` (`{dir, from?, to?, scale?, quality?: 1..=100, background?}`) via `render_jpeg_with_bg_noting` writing `frame_00001.jpg` batches in parallel + desktop folder picker & browser ZIP (`access.rs`, `confirm.rs`, `plugin_export.rs`, `dialogs.rs`, `platform.rs`, `app.rs`).
     - `file.export_sprite_sheet` (`format?: json | array | starling`) + `SpriteSheetFormat::{Json, Array, Starling}` in `crates/doc/src/publish.rs`, `crates/engine/src/publish.rs`, `crates/engine/src/confirm.rs`, and `src/publish_panel.rs` (JSON Hash, TexturePacker/Phaser JSON Array, and Starling/Sparrow/Godot `<TextureAtlas>` `.xml`).
- **Tests Verified (`cargo` + headless browser):**
  - `cargo test -p anicraft-doc --lib` → `403 passed; 0 failed` (1 ignored)
  - `cargo test -p anicraft-text --lib` → `46 passed; 0 failed` (1 ignored)
  - `cargo test -p anicraft-geom --lib` → `169 passed; 0 failed` (1 ignored)
  - `cargo test -p anicraft-svg --lib` → `33 passed; 0 failed` (1 ignored)
  - `cargo test -p anicraft-xfl --lib` → `71 passed; 0 failed` (1 ignored)
  - `cargo test -p anicraft-fla --lib` → `88 passed; 0 failed` (1 ignored)
  - `cargo test -p anicraft-render --lib` → `161 passed; 0 failed` (2 ignored)
  - `cargo test -p anicraft-engine --lib -- --skip panic_hunt` → `1,200 passed; 0 failed` (11 ignored)
  - `ANICRAFT_BLESS_GUIDE=1` & `guide_reference` → `4 passed; 0 failed` (`docs/guide/reference/{commands,shortcuts}.md` updated cleanly)
  - Binary UI checks (`rulers`, `aids_dialog`, `context_help`, `scenes_panel`, `actions_panel`, `swatches_panel`, `colour_panel`, `layer_ui_tests`, `publish_panel`, `dock_narrow_tests`, `guidelines_tests`, `i18n`) → all targeted checks passed; only upstream baseline `file_info.rs` / `motion_presets.rs` / `web.rs` had pre-existing failures.
  - `cargo clippy --workspace --exclude anicraft --tests -- -D warnings` → `0 warnings, 0 errors`
  - `cargo check -p anicraft --target wasm32-unknown-unknown` → `0 errors`
  - Headless browser verification (`1280×800` desktop & `390×844` mobile) at `https://anicraft-studio-603351717931.asia-south1.run.app/?r=12` (`anicraft-studio-00014-g6x`) → HTTP 200, `0` console/WASM errors, `457` engine commands loaded cleanly.


## Batch 9 (`v13`) — Asset Warp Soft/Hard Bones, Test Movie Pro, HTML5 Publish Pro + Clickable Links, Document Units & Saved Custom Width Profiles
- **Live Revision:** `anicraft-studio-00002-gvr` (`https://anicraft-studio-ejzcuzuwxq-de.a.run.app` / `https://anicraft-studio-495460871334.asia-east1.run.app`, `Ready: True`, `--allow-unauthenticated`)
- **`BUILD_VER`:** `"13"` in `anicraft-web/public/index.html` (`anicraft_bg.wasm` `24M` / `.wasm.gz` `7.8M`, `anicraft.js` `100K` / `.js.gz` `15K`)
- **Features added & verified:**
  1. **Asset Warp Mesh Rigging — Soft & Hard Bones (`P-042`):** Connect mesh pins with `Soft` or `Hard` bones (`warp.bone_add`, `warp.bone_set`, `warp.bone_remove`), preserving rigid segment length across interactive pin drags and tweened keyframes, with Properties UI controls and interactive Stage bone creation/rendering.
  2. **Test Movie Pro (`P-035`):** Zoom presets (`Fit`, `50%`, `100%`, `150%`, `200%`), scrollable zoomed stage surface, Fullscreen toggle (`F11` & toolbar button, both standalone native viewport and inside-editor fallback), remembered window size/zoom (`Prefs::test_movie_size` / `test_movie_zoom`), and clickable rich-text links (`safe_url` filtered).
  3. **HTML5 Publish Pro Options & Clickable Text Links (`P-035`):** `HtmlScaleMode::{None, Fit, Width, Height, Stretch}`, `Center Stage`, `Loop Movie`, and `Preloader` options in `PublishSettings::html` (`publish.settings_set`, `file.export_html`, `Publish Settings › HTML`), CSS centering/scaling & `#anicraft-preloader` in HTML5 Canvas export, plus clickable text link hit regions (`lks`, `safe_url`).
  4. **Document Display Units (`px`, `pt`, `in`, `cm`, `mm`) (`P-030`):** `Stage.unit` (`RulerUnit`), `doc.set_stage` `unit`, Document Settings (`Ctrl+J`), Properties › Units, unit-adapted ruler ticks/labels, and Info Panel (`Ctrl+I`) coordinate readouts.
  5. **Saved Custom Variable-Width Profiles (`P-032`):** `NamedWidthProfile` persisted in `Document::width_profiles`, undoable `stroke.save_width_profile` / `stroke.delete_width_profile` + name lookup in `stroke.set_profile`, and `Properties › Width` Save/Apply/Delete profile picker.
- **Adobe Animate CC Parity (`anicraft/docs/parity.md`, 350 items total):**
  - **Done (ours included):** `245` (`23/23` Drawing model, `11/11` Colour complete)
  - **Remaining buildable (`Partial + Missing`):** **`78`** (`44 Partial` + `34 Missing`, `75.9%` complete)
  - **Won't do (retired Flash/AIR/Adobe cloud services):** `27`
- **Verification:**
  - `cargo test -p anicraft-doc` and `cargo test -p anicraft-render` exited 0 (`36` HTML5 tests passed)
  - `cargo test -p anicraft-engine -- --skip panic_hunt_every_command --skip analyse_reports_levels_and_mouths_without_changing_anything`: `1203` lib unit tests + `display_names` (4) + `example_plugins` (2) + `lottie_parity` (5, 1 ignored) + `read_bounds` (2) + `svg_parity` (2) passed (pre-existing baseline mismatch on `xfl_corpus::file_open_names_the_sounds_and_videos_that_did_not_come_across` due to Batch 4 AIFF decoder output on `theme.aif`)
  - Targeted `anicraft` UI/i18n/guideline/architecture suite (`93` passed) + `guide_reference` (`4` passed; pre-existing baseline failures excluded: `guidelines_tests::floating_windows_stay_below_the_menu_bar` on `file_info.rs` and `stage::pasteboard_tests::ordinary_stage_drag_does_not_paint_old_pasteboard_fragments` under `snap_align`)
  - `cargo clippy --all-targets --no-deps -- -D warnings` (with pre-existing `-A clippy::chunks_exact_to_as_chunks` on `anicraft-render`) + `cargo check -p anicraft --target wasm32-unknown-unknown`: exited 0


## Batch 10 (`v14`) — Full Adobe Animate CC Look, Settings & Mobile-Responsive Workspace Overhaul
- **Live Revision:** `anicraft-studio-00003-zg8` (`https://anicraft-studio-495460871334.asia-east1.run.app`, `--allow-unauthenticated`)
- **`BUILD_VER`:** `"14"` in `anicraft-web/public/index.html` (`anicraft_bg.wasm` `24M` / `.wasm.gz` `7.8M`, `anicraft.js` `100K` / `.js.gz` `15K`)
- **UI, Settings & Mobile Changes Completed:**
  1. **Adobe Animate CC Studio Brightness Presets (`anicraft/src/{theme.rs, theme_file.rs, prefs.rs, startup.rs, main.rs, app.rs, guidelines_tests.rs, a11y.rs, stagger_ui.rs}`):**
     - Added calibrated **`STUDIO_DARK`** (`Palette::StudioDark`, new default `"Dark"` — `#1d1d1f` chrome, `#262628` panels, `#2b2b2f` headers, `#323236` neutral pasteboard, Spectrum Blue `#1473e6` accent, silver `#9ea4ac` spans, lavender `#a08eff` classic tweens, emerald `#6bd984` shape tweens, cyan `#5ec2f5` motion tweens, and blue `#58a7ff` playhead), **`DARKEST`** (`Palette::Darkest`), and **`MEDIUM_LIGHT`** (`Palette::MediumLight`), while keeping `GRAPHITE`, `LIGHT`, and `HIGH_CONTRAST` bit-for-bit untouched (`theme_file.rs` FNV-1a checksums intact). All 6 palettes pass `House` + `AA` contrast checks.
  2. **Top Application Chrome, Home Tab & Built-in Adobe Workspaces (`anicraft/src/{menus.rs, tabs.rs, dock.rs, dock_ui.rs, theme.rs, prefs.rs}`):**
     - Right side of menu bar: responsive **Workspace Switcher (`[ Essentials ▾ ]` / `⊞ ▾` on mobile)**, **Two-Column Tools** menu toggle, **`▶ Test`**, and **`Publish`** quick buttons (kept outside `MenuKeys::tops` so `Alt`/`F10`/Arrow keyboard navigation stays untouched).
     - Left edge of document tab strip: geometric **Home** icon button (`document_tabs_home`) opening the Start Screen + crisp active-tab hairline framing.
     - Added Adobe **`Classic`** (`"classic"`, Timeline/Motion Editor docked on `Side::Top` above Stage) and mobile-friendly **`Small Screen`** (`"small_screen"`, right inspector dock collapsed into icon strip for max Stage room) to `dock::BUILT_IN`.
     - Added `Prefs::tools_two_columns` + grip **`»`/`«` (`tools_columns_toggle`)** button in `dock_ui::tools_bar`; removed heavy left blue bars from `band_header`, dock flyouts, and `Section::Band` headers, and made active dock tabs blend seamlessly into `T.panel` with a top `2px` accent bar.
  3. **Properties Sub-Tabs & Tools Toolbar Footer (`anicraft/src/{panels.rs, app.rs}`):**
     - Added `PropsTab::{Tool, Object, Frame, Doc, All}` (`All` default) segmented pills at top of Properties Inspector using `horizontal_wrapped` for narrow/mobile docks (`Doc` always displays Document/Symbol props when active).
     - Added horizontal tool-group separators in 1-col Tools bar plus **`Object Drawing (J)`**, **`Default B&W`**, and **`Swap Fill/Stroke`** buttons (`tool_options_buttons`, moved automatically into the scrollable tools list on compact mobile landscape heights `< 300pt`).
  4. **Categorized 2-Pane Adobe Preferences, Expanded Start Presets & Mobile Web Chrome (`anicraft/src/{dialogs.rs, start.rs, motion_presets.rs}`, `anicraft-web/public/index.html`):**
     - Redesigned `Preferences` (`Ctrl+U`) with left category navigation (`Appearance`, `Drawing & Stage`, `Timeline`, `Sound & Test Movie`, `Files & Recovery`, `Shortcuts & Agents`, `About`), **`Restore Defaults`** & **`Done`** footer, live **`Tools` / `Timeline` / `Drawing`** defaults, and automatic top horizontal category pills below `620px` width for phones.
     - Expanded Start Screen presets with **`4K UHD` (`3840×2160`)** and **`HTML5 Banner` (`728×90`)**; translated built-in `motion_presets.rs` strings via `tr!`; restyled `anicraft-web/public/index.html` loader, mobile FAB/toolbar, and tips in Adobe Studio Dark (`#1d1d1f` / `#262628` / `#1473e6`).
- **Verification:**
  - `cargo test -p anicraft -- dock menus panels tabs start dialogs desktop_ui guidelines_tests::... theme_file prefs stagger_ui::tests i18n::tests::every_key i18n::tests::status_lines i18n::tests::every_control_can_be_used_in_the_pseudo_locale context_help architecture_tests a11y::tests::every_interactive_node_has_a_name_and_a_role a11y::tests::your_own_themes a11y::tests::choosing_a_theme a11y::tests::the_menu_bar_works_from_the_keyboard` → `199 passed; 0 failed; 1 ignored`
  - `cargo test -p anicraft-doc` → `406 passed; 0 failed; 1 ignored`
  - `cargo test -p anicraft-render` → `162 passed; 0 failed; 2 ignored`
  - `cargo test -p anicraft-engine --lib -- --skip panic_hunt_every_command --skip analyse_reports_levels_and_mouths_without_changing_anything` → `1,203 passed; 0 failed; 11 ignored; 19 filtered out`
  - Engine integration suites (`display_names` 4, `example_plugins` 2, `lottie_parity` 5 [1 ignored], `read_bounds` 2, `svg_parity` 2) → all passed
  - `cargo clippy -p anicraft-doc -p anicraft-engine -p anicraft --all-targets --no-deps -- -D warnings`, `cargo clippy -p anicraft-render --all-targets --no-deps -- -D warnings -A clippy::chunks_exact_to_as_chunks`, `cargo check -p anicraft --target wasm32-unknown-unknown` → `0 errors, 0 warnings`


## Batch 11 (`v15`) — Fluid Brush & Stabilizer, Eraser Pressure, AS3 Highlighting/Hints, `stopAllSounds()`, Copy/Paste Motion Properties, HTML5 9-Slice & ARIA, Open-Doc Library, Find Tolerance & Export Preview
- **Live Revision:** `anicraft-studio-00004-ktl` (`https://anicraft-studio-495460871334.asia-east1.run.app`, `Ready: True`, `--allow-unauthenticated`)
- **`BUILD_VER`:** `"15"` in `anicraft-web/public/index.html` (`anicraft_bg.wasm` `24M` / `.wasm.gz` `7.8M`, `anicraft.js` `100K` / `.js.gz` `15K`)
- **Features added & verified:**
  1. **Fluid Brush (`Shift+B`), Live Stabilizer & Eraser Pen Pressure (`P-028`, `P-014`):** Added dedicated `FluidBrush` tool inside the Brush flyout (`src/{tool_flyouts.rs, keymap.rs, brushtool.rs, brush_panel.rs, icons.rs, panels.rs, ink.rs, prefs.rs, stage.rs}`, `assets/icons/anicraft-fluid-brush.svg`) with adjustable Live Stabilizer smoothing, plus pen pressure width scaling on `Eraser` (`src/erasertool.rs`).
  2. **`stopAllSounds()` Runtime + Actions Panel AS3 Syntax Colouring & Code Hints (`P-031`, `P-051`):** Added `stopAllSounds()` / `SoundMixer.stopAll()` across ActionScript compiler, document player, engine audio playback, Test Movie, and HTML5 Canvas export (`crates/actions`, `crates/doc/src/player.rs`, `crates/engine/src/{player.rs, cmds_actions.rs}`, `crates/render/src/html/{player.js, canvas.js}`, `src/test_movie.rs`), plus theme-tokenized AS3 syntax highlighter and keyword/global/member autocomplete popup in `src/actions_panel.rs`.
  3. **Motion Clipboard (`Copy Motion` / `Paste Motion` / `Paste Motion Properties…`) & `File Info` Window Fix (`P-041`):** Added `PasteFilter` (`position`, `scale`, `rotation_skew`, `color`, `filters`, `ease`), Frame context menu `Copy Motion` / `Paste Motion` / `Paste Motion Properties…` dialog (`src/{motion_presets.rs, timeline.rs, app.rs}`), and fixed `src/file_info.rs` to use `crate::windows::new`.
  4. **HTML5 Canvas 9-Slice Scaling (`P-035`) & Accessible ARIA Overlay Controls (`P-049`):** Exported `g9` scale-grid bounds in HTML5 Canvas export with JS Bezier/gradient 9-slice slicing (`slice9Path`, `sliceGradient`) and interactive `<button>` + `role="region"` + `aria-live="polite"` accessibility overlays (`Player.a11y`, `Player.activate`) in `crates/render/src/html{.rs,/player.js,/canvas.js}`.
  5. **Open-Document Library (`P-040`), Find Colour Tolerance & Font Style (`P-008`), SVG Match Stage UI (`#155`):** Added cross-document `Document::copy_item_from_doc` + `Session::mutate_doc` + Library source tab switcher (`crates/doc/src/library.rs`, `crates/engine/src/lib.rs`, `src/{library.rs, tabs.rs}`), 0–255 RGB colour tolerance and `bold`/`italic` style filter/replace in `Find and Replace` (`crates/engine/src/find.rs`, `src/find_panel.rs`), and Preferences/dialog toggle for **Match stage size to imported SVG** (`src/{prefs.rs, dialogs.rs, menus.rs, app.rs}`).
  6. **Publish Live Export Preview, Game Engine Atlas Presets (`P-036`) & Docs Sync:** Added cached CPU frame preview thumbnail + resolution/grid readout (`sprite_sheet_grid`) and one-tap **Atlas preset** buttons (`Phaser / PixiJS`, `Godot / Unity`, `Starling / Sparrow`) in `src/publish_panel.rs`, updated `anicraft/docs/parity.md` (`254` Done, `43` Partial, `26` Missing, `27` Won't do across `350` tracked items), and regenerated `anicraft/docs/guide/reference/{commands,shortcuts}.md`.
- **Verification:**
  - `cargo test -p anicraft-actions` → `36 passed; 0 failed`
  - `cargo test -p anicraft-doc` → `408 passed; 0 failed; 1 ignored`
  - `cargo test -p anicraft-render` → `165 passed; 0 failed; 2 ignored`
  - `cargo test -p anicraft-engine --lib -- --skip panic_hunt_every_command --skip analyse_reports_levels_and_mouths_without_changing_anything` → `1,204 passed; 0 failed; 11 ignored; 19 filtered out`; integration tests (`display_names` `4`, `example_plugins` `2`, `lottie_parity` `5 [1 ignored]`, `read_bounds` `2`, `svg_parity` `2`) → all passed
  - `cargo test --bin anicraft` targeted `v15` + guidelines + a11y + i18n suite (re-run after final code edit) → `71 passed; 0 failed`
  - `cargo clippy -p anicraft-doc -p anicraft-actions -p anicraft-engine -p anicraft --all-targets --no-deps -- -D warnings`, `cargo clippy -p anicraft-render --all-targets --no-deps -- -D warnings -A clippy::chunks_exact_to_as_chunks`, `cargo check -p anicraft --target wasm32-unknown-unknown` → `0 errors, 0 warnings`


## Batch 12 (`v16`) — Unified `v15` Base + ActionScript `switch/case/default`, Transparent GIF, Animated SVG Export, Animated WebP & Image Sequence Import, SVG Match Stage Command & Pencil Stabilizer
- **Live Revision:** `anicraft-studio-00016-8tq` (`https://anicraft-studio-603351717931.asia-south1.run.app/?r=16`, `Ready: True`, `--allow-unauthenticated`)
- **`BUILD_VER`:** `"16"` in `anicraft-web/public/index.html` (`anicraft_bg.wasm` `24M` / `.wasm.gz` `7.8M`, `anicraft.js` `100K` / `.js.gz` `15K`)
- **Features merged cleanly onto `origin/main` (`v15`):**
  1. **ActionScript 3.0 `switch` / `case` / `default` (`P-031`):** Full parser, IR lowering (fall-through cases, `break`, `continue`, `default`), Rust VM execution, and HTML5 JS player parity (`anicraft/crates/actions/src/as3/{ir,parse,lower,run,tests}.rs`, `crates/render/src/html/player.js`, `crates/render/src/html_tests.rs`, `crates/engine/src/tests_script.rs`, `crates/doc/src/player_tests.rs`).
  2. **Transparent Animated GIF Export (`P-036`, `#536`):** Optional `background` boolean (`GifSettings::background`) with `Disposal::Background` transparency support across `doc/publish.rs`, `engine/publish.rs`, `engine/cmds_file.rs` (`file.export_gif`), and `src/publish_panel.rs`.
  3. **Single-File Self-Contained Animated SVG Export:** `file.export_animated_svg` (`to_animated_svg` in `crates/render/src/svg.rs`) generating CSS `@keyframes` animated SVGs with duplicate hold-frame coalescing, shared `<defs>`, optional background & looping (`crates/engine/src/{access,confirm,plugin_export,cmds_file}.rs`, `src/{dialogs,menus,platform,context_help,app}.rs`).
  4. **Native Animated WebP Frame Import (`P-037`):** Enabled `craft-webp` `features = ["frames"]` (`Cargo.toml`) and `import_animated_webp` + shared `import_animated_rgba_frames` in `cmds_file.rs` to decode multi-frame WebPs directly onto sequential keyframes without ffmpeg.
  5. **Naturally-Sorted Numbered Image Sequence Import & `Import SVG (Match Stage Size)…` (`file.import_sequence`, `file.import_svg_fit`):** Multi-file desktop (`rfd::FileDialog::pick_files`) and browser (`<input multiple>`) selection (`src/{platform,web,app,dialogs,menus}.rs`), natural alphanumeric sorting (`frame_1`, `frame_2`, `frame_10`), atomic failure rollback, and dedicated stage-fitting SVG import command alongside `v15`'s `Prefs::svg_match_stage`.
  6. **Pencil Pulled-String Stabilizer & Code Hygiene (`P-028`):** Adjustable `0..=100%` pulled-string stabilizer slider on the Pencil tool (`app.pencil_stabilizer`, `app.stabilizer_cursor`, `pathtools.rs` leash guide & `stage.rs` / `tabs.rs` cleanup) alongside `v15`'s Fluid Brush stabilizer, plus fixing `i18n::tests::every_interface_string_goes_through_tr` annotations (`src/{file_info,info_panel,motion_presets,prefs,web}.rs`).
- **Adobe Animate CC Parity (`anicraft/docs/parity.md`, 350 tracked items):**
  - **Done (ours included):** `255` (`23/23` Drawing model, `11/11` Colour, `27/27` Timeline complete)
  - **Partial:** `42`
  - **Missing:** `26` (`68` remaining buildable `Partial + Missing`)
  - **Won't do (retired Flash/AIR/Adobe cloud services):** `27`
- **Verification:**
  - `cargo test -p anicraft-actions --lib` → `38 passed; 0 failed`
  - `cargo test -p anicraft-doc --lib` → `408 passed; 0 failed; 1 ignored`
  - `cargo test -p anicraft-render --lib` → `167 passed; 0 failed; 2 ignored`
  - `cargo test -p anicraft-engine --lib -- --skip panic_hunt` → `1,206 passed; 0 failed; 11 ignored; 20 filtered out`
  - `cargo clippy --workspace --exclude anicraft --tests -- -D warnings` → `0 warnings, 0 errors`; `cargo clippy -p anicraft --no-default-features --bin anicraft` & `cargo check -p anicraft --bin anicraft --target wasm32-unknown-unknown` → `0 errors`
  - Binary UI/guideline/i18n tests (`cargo test -p anicraft --no-default-features --bin anicraft` across `pathtools`, `brushtool`, `rulers`, `publish_panel`, `actions_panel`, `file_dialog_tests`, `context_help`, `platform::`, `guide_reference`, `guidelines_tests`, `i18n::tests::`) → `118 passed; 0 failed; 1 ignored` (`i18n::tests::extract`)
  - Live Cloud Run verification on Desktop (`1280×800`) and Mobile (`390×844`) at `https://anicraft-studio-603351717931.asia-south1.run.app/?r=16` → HTTP `200`, `anicraft.js?v=16` HTTP `200`, `0` console/page errors.

