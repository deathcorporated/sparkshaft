# Second melee rack page (prototype)

Stable catalog IDs local to melee: 8 Anchor, 9 Eave Spear, 10 Retreat Stake, 11 Twin Vice, 12 Mirror Stamp, 13 Echo Anvil, 14 Counter Lever, 15 Ratchet Loop. Continue using the separate melee namespace when mapping catalog IDs to inventory IDs. The original local IDs 0–7 and their combat logic stay intact.

Suggested attainable unlocks without affecting existing first-page play: grant Anchor/Eave at a working garage supercargo board, Stake/Vice after the first two optional dispatch clear flags, Mirror/Anvil after the next two, Lever/Ratchet at the veteran rack challenge. For build testing, use a straight selector seeded from all sixteen entries before any UI availability gating. Catalogue access is a compositor decision and not hardcoded into saves here.

- Anchor: locate a nearby face in the original aim, then discharge along the near face. Misses open ground and does not travel through rock to a far side.
- Eave: leverage a nearby sidewall at activation to attack down a narrow channel. An open-floor swing cannot hit.
- Retreat Stake: lock a forward stake during windup, then pass a minimum retreat threshold. The blast stays at the old world point; the hero has to create distance rather than advancing automatically.
- Vice: both targets must be visible and on opposite sides of the aim axis. Two on one side cannot close the circuit.
- Mirror: turns a single incoming front-facing bolt into a real neutral-profile friendly projectile. It forwards neither firearm modifiers nor recursive procs.
- Anvil: strike on a late active beat at the anchor, even after moving off it.
- Lever: aim away from the target and use the rear tooth; requires actual lateral displacement against walls for normal enemies, never repositions a guardian.
- Ratchet: step laterally during the windup; the release cuts back across the movement, not toward an arbitrary auto-target.

Continue calling Run::melee_frame once per Fight frame with ordinary walking and aim from the real controller. Render via melee_paint::draw; Wave B does not use the original generic arc. For a Wave B pose, obtain Run::melee_wave_b_cue and call melee_paint::wave_b_cue using the phase of Run::melee.pose. A dimmed outline means the location or movement condition has not yet been met; the active outline stays fixed. Rendering uses no timing-critical flashes, and tests use real movement and projectile updates with the shared melee controller. Bevy and the actual rack unlock still need product integration checks.

Open the town rack with **L** (or the configured binding). **PgUp/PgDn**,
clicks on the page arrows, or horizontal movement past a rack edge switch
pages. The last cell clears the selected slot on either page. Switch slots
with the existing configurable **Tab** action and commit with **Enter**.
In the mine, **Y** toggles melee and the existing weapon-cycle action
switches between equipped melee tools. Original wire IDs remain 0–7;
the new IDs are 8–15.

Fitted pairs use the actual resolved events, not just tool names: the
mirror parries one genuine incoming bolt; the counterlever opens a push
window only after measurable target displacement; anchor/eave/vice hits
are Link tools; stake/anvil/ratchet resolve a committed Tempo hit.
The reflected shot is not another primary pair trigger.
