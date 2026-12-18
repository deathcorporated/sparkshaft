# Auxiliary ranged block

Eight independent models authored on the 110-entry integration stage. Move
the **entire** block to the tail of the integrated catalog before public
IDs are assigned; its only numeric registration is the existing array
length plus `ranged_aux_catalog::COUNT`. Public IDs, the visual stamp and
the HUD icon are computed from the same `FIRST` plus index, with no modulo
wrap, magic catalog capacity or special case drops.

* **0 / Два счёта.** The first true contact marks rather than injures and
  leaves that target in the projectile hit mask. Only a different next foe
  receives the additional damage.
* **1 / Мера просвета.** A landed hit consumes an existing spell-applied
  exposure and converts it to a damage bonus. Failed hits do not consume it.
* **2 / Касательная.** A true close miss slows one visible regular foe using
  the existing chill clock. The shot does not get a fictitious hit or a
  second chill on a later pass.
* **3 / Перемена мест.** Two visible ordinary bodies can exchange positions
  only on an open path with empty landings. This spends the ray without
  damage; a blocked exchange remains an ordinary contact.
* **4 / Дальний помол.** The first landed impact after 24 simulation frames
  of flight gains a bounded damage bonus. A close hit does not.
* **5 / Ожидание залпа.** One shot waits before a short, visible, committed
  attack, then continues in the same direction when that threat fires, dies
  or becomes occluded. The original lifetime still ticks while waiting.
* **6 / Переплёт.** A true timed crossing with a normally flying friendly
  projectile from another chassis moves one damage point to that projectile.
  The donor disappears; the receiver can accept only once.
* **7 / Последний отзвук.** A direct lethal impact produces one
  counter-direction fragment lasting at most 15 frames, with no pair
  event of its own. Ordinary nonlethal contact creates nothing.

The ordinary workbench eligibility/debit, natural blue case pool, codec and
slot selection are unchanged. The sprites are native originals in
`ranged_aux_art.rs`; physical relic appliques remain identical regardless of
variant. The browser can show truthful behavior groups using
`ranged_aux_catalog::browser_tag` before falling back to its future-motion
category. No changes to save schema, drop-category odds or existing IDs.
