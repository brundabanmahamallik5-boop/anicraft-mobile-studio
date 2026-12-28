# AniCraft Mobile Studio

Mobile-friendly WebAssembly build of open-source **[AniCraft](https://github.com/storytold/anicraft)** (`MIT OR Apache-2.0`, upstream commit `d58e096`), customized with phone/landscape fixes and extra Adobe Animate-style workflow features.

## Live Deployment
- **App (v6, rev `anicraft-studio-00009-r89`):** https://anicraft-studio-603351717931.asia-south1.run.app
- **Mobile Tutorial Video (35s, 720p H.264):** https://anicraft-studio-603351717931.asia-south1.run.app/tutorial.mp4

## Repository Layout
- `anicraft/` — Full Rust/egui/WebAssembly source (upstream `storytold/anicraft` + Batch 1 & Batch 2 features + mobile/landscape fixes). Preserves `LICENSE-MIT` and `LICENSE-APACHE`.
- `anicraft-web/` — Ready-to-deploy Node.js 22 Cloud Run wrapper (`server.js`, `public/index.html`, pre-compressed `anicraft_bg.wasm.gz` v6, `tutorial.mp4`).
- `HANDOFF.md` — Complete resume guide (build steps, Cloud Run deploy command, completed features, Batch 3+ roadmap, critical gotchas).

## Quick Resume on Another Account
Open [`HANDOFF.md`](HANDOFF.md) — it contains the exact WASM rebuild command, Cloud Run deploy command, cache-busting rule (`BUILD_VER`), and next feature batches.
