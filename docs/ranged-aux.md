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

## Third band (relative 16–23)

These tools interact exclusively with real battlefield items, weapon slots
and sequences. No changes to saves, inventory amounts, controls or scoring.

* **16 / Муфта слота:** the original physical slot follows the existing
  launch. Other-slot selection parks the bolt; returning resumes it without
  restoring its elapsed time. Going to melee doesn't silently change its slot.
* **17 / Перекрёстная ось:** two friendly bolts of different chassis
  actually crossing exchange courses once. Both speeds and damage survive
  unchanged. Mere proximity or parallel travel isn't a crossing.
* **18 / Резервный калибр:** after a short straight segment, the first
  actual bag weapon selects a left curve, right curve or one extra penetration
  by chassis. It never equips or removes the reserve.
* **19 / Разъём двойного тапа:** release the trigger and press it again
  during cooldown while the original in-flight bolt is between frames
  4 and 17. Eight stamina pays for two weak non-piercing branches; each
  keeps no more flight time than the original remaining life.
* **20 / Ручной взвод:** briefly hold your real directional aim near the
  bolt's course after firing to arm contact. Aim assist alone cannot arm it.
  Unarmed contact does not wound a target.
* **21 / Переходная игла:** the short-cycle primary can leave at most one
  delayed needle in flight preparation. A real shot from the other physical
  hand may relocate that pending muzzle point along existing visible space,
  without bringing the release earlier.
* **22 / Карманный штырь:** waits at its actual stopping point. Walk through
  the parked projectile to let it continue along the current manual aim.
  It doesn't clone or refill its finite timer.
* **23 / Муфта квитанции:** one already-flying charge redirects toward the
  living visible target of a genuinely applied new pair receipt. It will not
  react to a mere armed opportunity or produce another pair receipt.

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

## Fourth band (relative 24–31)

Marker-based IDs and the original native artwork remain independent from
other catalog authors. These recipes work at the normal minimum rubric and
use exactly one ordinary charge. None of their ephemeral states are saved.

* **24 / Одиночная цапфа:** a physically empty second slot trades the
  single full round for two weak branching rounds. It never empties a slot.
* **25 / Донорная катушка:** the first real fused donor chooses which side
  its short sinusoidal segment takes. A plain primary remains straight.
* **26 / Клиновой отвод:** an actual active melee swing within reach and
  visibility turns one own in-flight charge to the real swing's direction.
* **27 / Такт второй руки:** successfully firing the other physical hand
  speeds one older visible charge once. Changing slots or tapping into
  cooldown does not count as a shot.
* **28 / Ходовая катушка:** while the hero really moves, its current
  projectile accelerates. A held arrow against cover gives no acceleration.
* **29 / Зажим у дула:** a real emitted charge stays by the moving muzzle
  while the trigger is held and leaves upon release with the current aim.
  Its short lifetime expires even while it is held.
* **30 / Два челнока:** both branches of one trigger have to damage
  different real targets; grants no more than seven stamina once.
* **31 / Затухающая линейка:** a short probe must reach natural expiry
  without hitting or bouncing. A later real shot can use that live,
  unobstructed waypoint exactly once. No aim through cover.

The native CPU atlas depicts the tested source positions, not assigned IDs for
a future integrated release.

## Fifth band (relative 32–39)

The theme is simple geometry visible on a first play, without a second gun,
rellic, dash charge, spell, upgrade or stateful prerequisite. The range,
earliest crafting rubric and cooldown are the actual values used by the game.

* **32 / Эллипс:** a fixed closed elliptical course relative to the launch
  direction. It returns to its physical point of launch and expires.
  Ordinary body and wall contact remain physical.
* **33 / Ряд импульсов:** three short pulses travel along the central ray;
  an exact segment/rectangle test shields bodies behind even narrow cover.
* **34 / Разгонник:** straight travel continuously speeds up within a
  bounded range, without multiplying the impact damage.
* **35 / Капля ширины:** its expanding envelope can graze a lateral body,
  never stealing the stronger contact from a target on the main line.
* **36 / Перескок:** briefly clears enemy bodies in mid-flight. Actual walls
  still stop it; later normal contact is not suppressed.
* **37 / Боковой луч:** releases exactly one short perpendicular ray at
  frame eleven, without damaging through a wall beside the projectile.
* **38 / Отскок от тела:** a qualifying grazing impact reflects from the
  enemy's local normal. It can't reflect back into the same body or bank
  from a purely frontal impact.
* **39 / Чуткий штифт:** after its straight flight, remains parked at its
  reached location. A real enemy in the marked circle and in line of sight
  triggers one hit, or the finite timer expires.
