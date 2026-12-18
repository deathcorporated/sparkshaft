# Wave A: available masterworks

This private integration targets the dispatcher branch, not the public 0.13/0.14 builds. It adds four selectable mechanisms, not four replacement guns, and leaves the original three masterworks intact.

1. Complete optional dispatcher trials on pages I and II. The first victory over each boss (IDs 0–7) grants 12 blueprint marks. IDs 0–3 each prove one separate material; IDs 4–7 each prove one complete set. A replay, a loss, or a later alternate finish of the same boss grants nothing extra. Page III and the existing campaign do not pay these marks.
2. Go to Grig (Механик, top centre-right) with other menus closed and press P (the sign shows the currently unused fallback if remapped). Up/Down picks one of four blueprints and Enter twice pays or toggles an owned mechanism; Esc cancels the preview. Costs are 15, 18, 23 and 27 marks. The old town token balance is unchanged.
3. At a working physical shaft forge, use F as before, then P to view the masterwork plans. The panel names the needed module pairs and depth. An actual craft consumes one of each material and exactly one of the original shared three charges. No change occurs if an anchor is missing, a bench is spent, old fusion input is staged, or a save fails.
4. The crafted mechanism is equipped automatically and can later be switched or removed at Grig. It does not replace a gun, melee tool or Q/E spell.
   - Разрядник: use the Амортизатор to parry an actual hostile projectile; the brief grounded shield absorbs one ordinary base hit.
   - Интерферометр: a real piercing hit on a marked enemy can move the mark to the farthest visible unmarked target in range.
   - Обратный пресс: two real pushes using Отбойный молот trigger a delayed burst at the displaced enemy's previous point.
   - Звенящий маятник: a real melee hit followed by a real projectile hit on a different target triggers the delayed strike at the first contact point.

The versioned master-wave-a-v1.txt resides in the active gameplay generation. Its one atomic write commits ownership, selection, proof/cost data and a bounded charge journal. If the arena checkpoint is older after a crash, the maximum permitted debit is reapplied only to the same expedition seed and bench room. This cannot subtract the same charge twice, nor spend a charge in the next expedition. It uses no write when loading an old profile without Wave A actions. Corrupt Wave-A files are left untouched. Simultaneous independent game writers are not supported.

Bench logic and Bevy keyboard acceptance use disposable profiles. The real move/hit hooks ignore synthetic projectile fragments and do not forward synthetic area damage back through either combat adapter. Future pair hooks should observe only original confirmed events. No standalone keyboard shortcuts have been added to the fighting spell slots.
