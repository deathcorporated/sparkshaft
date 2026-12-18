# Development verification

- `bash tools/check-release.sh` runs the format gate, both Cargo test suites and the pure drivers.
  A formatting failure is reported and remains a nonzero result, but does not stop other checks.
  `--fmt` checks only format; `--skip-fmt` explicitly skips only that gate.
- `bash tools/check-release.sh --tools-only` runs the isolated, headless drivers linked to the
  game's no-feature Rust library; no GPU, Bevy build, installer or player profile is needed.
  The keyboard and geometry drivers target archived **Classic**; delve, town, bestiary, grimoire,
  save and weapon drivers exercise **arena** or town simulation with injected `Input`/`Keys`.
  The weapon driver's unconditional held-trigger comparison is for the original 30.
  Later conditional weapon activation has dedicated mechanism tests in the Cargo suite.
- `--classic-package-render` (older alias `--package-render`) verifies packaged Classic;
  `--arena-package-render`, `--town-package-render` and `--aim-package-render` exercise their
  respective packaged render routes. Driver input is scripted, not manual keyboard play.
- To produce a raw 335-frame forge reel, use
  `cargo run --locked --no-default-features --features game --example forge-reel > forge.rgba`.
  The reel uses the production arena CPU painter and a compact 384×216 buffer at 60 fps:
  `ffplay -f rawvideo -pixel_format rgba -video_size 384x216 -framerate 60 forge.rgba`.
  The reel drives old low-level forge inputs and is not a smoke of the current keyboard UI.
