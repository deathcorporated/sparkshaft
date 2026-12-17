# Melee prototype

Eight tools, frozen facing between press and recovery. The table in `melee.rs` is at a fixed 60 ticks per second. Startup indicates the blind spots; recovery is intentionally non-interruptible by your next strike. The hook needs distance; the flywheel hits behind, but misses its inner ring. The two events in Fan Tooth can both connect in the overlapping front sector.

Integration:
- Decode the melee namespace independently of ranged IDs. `MeleeId::from_index` is a *local* index; map the selected inventory ID to that index. Do not reinterpret ranged save values 0–29.
- Call `Run::melee_frame(selected, original_input)` once in Fight after keyboard aim and movement and prior to standard gun fire. When it returns true, skip firearm fire. On a ranged frame call with None; this cancels the old swing but honors its attack lock. A single press starts a swing; holding J does not pay repeated stamina.
- While a melee tool is equipped, do not use a firearm-only reach to compute lock-on. Manual aim should take priority. Keep contact tests in simulation, where cover and phase checks live.
- For visuals, declare `mod melee_paint` from the binary and use the same world origin and `run.melee.pose()` values for `telegraph` and `draw`. On idle use the run aim instead. Draw below text and above ground. No screen-wide flash is used.
- Use events only on successful HP loss, a banked projectile, or confirmed displacement. A strike with no targets, blocked by cover, or negated by a defense is not a successful hit. HP damage reuses the shared damage pipeline; Clamp consumes mark, Quencher stops a normal windup, and pull/push respect hard cover. Bosses preserve phase/position integrity.
- No loadout, save-format or release change is part of this patch. A later integration should add cross-class event and player input smoke tests.
