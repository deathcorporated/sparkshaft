# Threadwork ranged tools

Threadwork adds eight original projectile profiles. None uses a second currency, changed case odds, a synthetic enemy event, a spell, or a new key. The ordinary workbench and case routes are available for every profile. Name, profile silhouette and visible threads indicate what a weapon does.

| Weapon | What it does |
| --- | --- |
| Двойной шов | The two authored needles separate. A cover-clipped link hits at most one live target between them, once per volley. |
| Подвижная шпуля | A live head follows the hero's perpendicular walk offset without changing its forward aim. Walking directly along its path does not shift it sideways. |
| Ножницы перехода | Actually dash across the open line between the muzzle origin and the live head: its original flight ends and two short perpendicular heads separate. An ordinary walk does not cut it. |
| Гранёное лекало | Three discrete lateral steps interleave with forward flight. Each segment collides with the actual room. |
| Обратный челнок | Truly switch away from this weapon to reel the most recent live head toward the hero. It stops safely on arrival; cover is still solid. |
| Боковой фартук | Two heads first move out to either side, then go forward in those two separate lanes. |
| Стяжной крюк | The first real cover impact anchors the head on the last safe position. Physically retreat at least 13 pixels farther from the anchor under clear LOS to release it toward the current hero position. Outer bounds do not anchor it. |
| Поперечная гребёнка | After a brief straight start, an alternating wider left/right tooth can contact a side target only if the connecting line is physically clear. It cannot damage through a wall. |

The alternate heads are explicit members of their primary authored volley. Donated patterns, echoed shots and bounced projectiles do not gain these geometry transitions. Existing save layout is unchanged; active threads are temporary and discarded on room change.

Integration: preserve all released indices. Append this contiguous band; THREADWORK_FIRST is found by the unique first live ThreadPort ray. The module, art and cue painter select by their relative index. Existing native Badge/cache and physical materials are unchanged.
