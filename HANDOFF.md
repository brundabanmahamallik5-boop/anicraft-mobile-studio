# HANDOFF — AniCraft Mobile Studio

Use this guide to resume development seamlessly from another account or machine.

## 1. Live URLs & Cloud Setup
- **GCP Project:** `astral-quanta-wtpdm` (Starter Tier, region `asia-south1` / Mumbai)
- **Cloud Run Service:** `anicraft-studio` (current live revision: `anicraft-studio-00009-r89`, `Ready: True`)
- **Live URL:** https://anicraft-studio-603351717931.asia-south1.run.app
- **Tutorial Video:** https://anicraft-studio-603351717931.asia-south1.run.app/tutorial.mp4 (`358 KB`, `34.75s`, `1280×720` H.264 `yuv420p`)
- **Earlier Prototype (separate):** https://toonstage-603351717931.asia-south1.run.app (`toonstage-00001-qxk`)
- **Current Web Build Version:** `BUILD_VER = "6"` in `anicraft-web/public/index.html`

> **Important:** The user communicates in simple, friendly **Roman Hindi / Hinglish**. Be honest about feature scope (never claim all 49 missing + 58 partial Adobe Animate features can be built in one turn).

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

### Batch 2 Features (v6 — Current Live)
- **`P-021` Loop a Frame Range** (`anicraft/src/app.rs`, `anicraft/src/timeline.rs`): `Range` toggle + inline `1 – 12` `DragValue` inputs next to Loop icon, translucent blue highlight band on the Timeline ruler, right-click `Set Loop Start/End at Playhead` & `Clear Loop Range`. Honors range in both audio-clock and wall-clock playback.
- **`P-021` Duplicate Layer** (`anicraft/crates/engine/src/cmds_timeline.rs`, `anicraft/src/timeline.rs`): Undoable `layer.duplicate` reusing `anicraft_doc::library::fresh_ids` (handles folders + children, strips external `rig_parent` refs). Wired into layer right-click menu and `Modify → Timeline → Duplicate Layer`.
- **`P-050` File Info & Metadata** (`anicraft/crates/doc/src/lib.rs`, `crates/doc/src/sample.rs`, `crates/engine/src/history.rs`, `crates/engine/src/cmds_file.rs`, `src/file_info.rs`, `src/menus.rs`, `src/app.rs`): `Document.meta` (`title`, `author`, `description`, `tags`), undoable `doc.set_meta` command, `File → File Info…` dialog with editable metadata + live document stats.
- **`P-036` JPEG Image Export** (`anicraft/crates/render/src/lib.rs`, `crates/engine/src/cmds_file.rs`, `crates/engine/src/access.rs`, `src/platform.rs`, `src/dialogs.rs`, `src/app.rs`): `Pixmap::encode_jpeg` (alpha blended over white, `craft_image_codecs` `Format::Jpeg`), `file.export_jpeg` (`quality: 1..=100`, default `90`), wired under `File → Export → Export Frame as JPEG…`.

### Tests Verified
- `cargo test -p anicraft-audio --lib` → 36 passed, 0 failed
- `cargo test -p anicraft-engine --lib duplicate_tests` → 1 passed, 0 failed
- `cargo test -p anicraft-engine --lib export_jpeg_and_set_meta_work` → 1 passed, 0 failed
- Live browser checks: `0` console errors, `0` page errors.

## 4. Exact Rebuild & Deploy Commands

### Rebuild WebAssembly (from `anicraft/`)
> Always **bump `BUILD_VER`** in `anicraft-web/public/index.html` after rebuilding `.wasm` (next version: `"7"`).
> Skip `scripts/build-web.sh`'s trailing `anicraft-cli guide` step (can time out).

```bash
cd anicraft
cargo build -p anicraft --bin anicraft --target wasm32-unknown-unknown --profile web
wasm-bindgen --target web --out-dir web --out-name anicraft --no-typescript target/wasm32-unknown-unknown/web/anicraft.wasm
cp -f web/anicraft_bg.wasm web/anicraft.js ../anicraft-web/public/
rm -rf ../anicraft-web/public/snippets && cp -r web/snippets ../anicraft-web/public/
gzip -9 -c ../anicraft-web/public/anicraft_bg.wasm > ../anicraft-web/public/anicraft_bg.wasm.gz
```

*(Note: `anicraft/src/main.rs` enforces `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]` — never use `.unwrap()`, `.expect()`, or `panic!()` in `src/`. Also `tr!` is already in scope via `#[macro_use]`; do NOT write `use crate::tr;`.)*

### Deploy to Cloud Run (from `anicraft-web/`)
```bash
cd anicraft-web
CLOUDSDK_CORE_INTERACTIVE_UX_STYLE=OFF gcloud alpha run deploy anicraft-studio \
  --project=astral-quanta-wtpdm \
  --source . --no-build --base-image=nodejs22 --run-upload \
  --region=asia-south1 --allow-unauthenticated \
  --max=1 --no-cpu-boost --labels=managed-by=antigravity --quiet
```

## 5. Remaining Adobe Animate Parity Roadmap (from `anicraft/docs/parity.md`)
- **Batch 3 (recommended next, fast wins):**
  1. Copy / Cut / Paste Layers (`P-021`)
  2. Paste and Overwrite Frames (`P-041`)
  3. Test Scene / Test in a Browser (`P-035` — one-tap preview exported HTML Canvas in a new tab)
  4. Stage View Rotation / Time Scrub (`P-029`)
- **Larger future batches:**
  - Asset Warp mesh rigging / soft & hard bones (`P-042`)
  - Frame thumbnails in Timeline cells (`P-050`)
  - Gradient & bitmap strokes, ragged/stipple/hatched styles (`P-032`)
  - Live stage text editing (`P-019`)
  - `.fla` / XFL export (`P-043`)
  - Video export with audio in browser / alpha video (`P-045`)
  - 3D Rotation & Translation tools (`P-044`)
  - ActionScript 1.0/2.0 & JS frame scripting (`P-031`)
