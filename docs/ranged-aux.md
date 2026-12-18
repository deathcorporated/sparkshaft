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

## Second band (relative 8–15)

A separate earliest catalog marker starts the second group. Other tested
catalogs may go between the bands without moving any already published
first-band ID; place each individual eight-record band contiguously.

* **8 / Кирпичная нить:** an actual shot touching an interior plate fixes
  one short-lived seam. One nearby follow-up on that same plate consumes
  it and changes to a tangent. Arena rims and unrelated cover don't meet it.
* **9 / Короткий ремень:** a landed hit on an ordinary lunge limits the
  tail to two more ticks. It does not cancel a boss attack or stop a miss.
* **10 / Отбойник обвала:** a projectile through an already active rubble
  footprint shortens it by at most four ticks. An untouched warning never
  changes and there is no effect on other event families.
* **11 / Тихое клеймо:** instead of damage, sustained ordinary recovery
  earns a long mark. An active attack or boss does not become a free tag.
* **12 / Тонкое стекло:** the ray may leave one thin cover plate in its
  forward direction with reduced speed. It cannot tunnel through a thick
  plate, phase through the second one or jump the outer wall.
* **13 / Двойной подхват:** a real delayed faster needle can spend the
  slower needle of the same trigger to produce one stronger ray.
* **14 / Корона отдачи:** actual HP loss redirects one previously
  in-flight ray away from the hero, once. An absorbed hit doesn't count.
* **15 / Фитильная коробка:** a real spent barrel or valve is a deflector
  for one short perpendicular shard. It never restores the consumed prop.

## Four paid spell conduits
The four additional models remain an independent block, located by its own
motion marker. Fire (Burst/Burn) turns one already-fired ray toward the
actual unobstructed paid spell center. Frost (Chill/Freeze) pauses one shot
near a visibly chilled living ordinary target until its existing cold timer
expires. Losing line of sight or the target releases the original course.
Fury (Frenzy) interposes one close approaching enemy round without creating
a second friendly shot. Necromancy (Mark) consumes one visible marked
ordinary target's real mark/exposure and turns the nearby existing projectile
backwards; the consumed target cannot be hit by that projectile. No free
ammunition or spell proc on insufficient stamina or cooldown. Crafted model
identity persists in the existing gun-ID save; transient flight interactions
reset when leaving the room, like other projectiles.
