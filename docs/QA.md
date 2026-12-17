# Linux build and playability checks

## Run or package

- Source: `./play.sh` (Rust toolchain at least the `rust-version` in Cargo.toml, pkg-config, ALSA development headers, X11/XWayland, GPU driver).
- Build without audio if ALSA development files are unavailable: `cargo run --locked --no-default-features --features game`.
- Tests: `./tools/check-release.sh`. This checks Rust formatting, tests the headless/core configuration and the default feature set, executes a fixed-step input smoke, searches room routes with real game movement (combat disabled), and checks shell syntax.
- Package: `./package.sh`. This emits a stripped native Linux binary, assets, launcher and author notices into an architecture-named tar.xz plus a SHA-256 checksum. It does not install or embed system drivers, libraries, or credentials. A Linux desktop with X11 or XWayland, a working renderer and the system libraries listed by `ldd` is required. Compatibility with older glibc versions is not implied by the architecture name.
- Verify both package and tests: `./tools/check-release.sh --package`. Run `sha256sum -c sparkshaft-*.tar.xz.sha256` alongside the archive, then extract it and use the extracted `play.sh`. Start that launcher from a different working directory too; it must still find its assets. Use `./tools/check-release.sh --package-render` to also run the extracted binary’s offscreen smoke with isolated save/runtime directories and verify the resulting screenshots.
- Optional, for the matching offline workspace only: `source tools/cloud-env.sh`. Then run the same scripts. To validate a package using the cached dev build, set `SPARKSHAFT_PACKAGE_PROFILE=dev`; the result is named `-preview`, not a release build.

## Human playthrough gate

Use a fresh session with no mouse, no developer commands, and no explanation beyond the on-screen controls. Record the build, keyboard layout, display size/scale, whether audio was enabled, time to the first success, and the first unexpected obstacle.

| Check | Expected |
|---|---|
| Boot → start with keyboard | The highlighted action and keys are readable; Start works without clicking. |
| Move in both directions, reverse, tap vs hold Jump | Direction and acceleration feel controllable; landing and platform edges are predictable; holding Jump doesn't accidentally climb a wall or retrigger unprompted. |
| Move + jump + shoot simultaneously | Confirm common key combinations on a laptop keyboard; different keyboard layout/physical key choices shouldn't make a one-handed chord mandatory. Projectile direction should match facing. |
| Approach enemies and hazards from both sides | Silhouettes, hostile shots, hit feedback, and dangerous terrain are recognizable on first encounter. Contact does not deplete all health in a single overlap unless intentionally lethal. |
| Miss a jump; take lethal damage; retry twice | A recoverable route or clear retry appears, no soft lock. Retry resets stage-appropriate entities and timers, not stale projectiles, inputs or invulnerability. |
| Clear the first progression gate and transition | A new player can tell what opens the route; choose a different branch on retry, and confirm the next area appears once with correct spawn and HUD. Holding the transition key must not skip the following screen. |
| Try both expedition alternatives | On Pressure the second wave arrives visibly before the reward. On Cache identify what the new relic does, then check whether the next sector checkpoint restores it. |
| Buy a blueprint, exit and restart | Confirm the purchase is charged once, the armory remembers the selection, and a fresh run starts with the selected weapon. |
| Finish all stages; use Back/Exit; start again | Reach a legible ending; a complete second run begins from the intended initial state. Back/escape works where the game advertises it. |
| Minimize/lose focus while holding movement or fire, then return | No stuck input or unseen burst of movement. Test resize and non-integer desktop scaling as well. |
| Inspect the densest screen at baseline and smallest supported size | Crisp sprite pixels, separable player/enemy/hazard palettes, unclipped Russian glyphs and HUD, and pickups visible over effects. Decorative detail must not obscure platforms. |
| Listen on ordinary desktop audio | Music/SFX are audible without clipping; game remains usable muted and boots cleanly without a working output device. |

## Automation boundary
Run the integrated renderer smoke with `./play.sh --render-smoke` on a host with a working GPU driver. This is separate from tests and packaging; passing it does not demonstrate desktop window or physical keyboard behavior.

A locked build, tests, archive verification, or virtual-display input script is **not** a human playtest. A virtual-display smoke can catch startup, asset and menu/input regressions; it cannot establish readability at real scale, control feel, live audio quality, or whether the intended route is discoverable. Keep exact commands, build identity, and a log/screenshot for each claim.
