# Signal ranged band

Eight fictional instruments are available through ordinary mine workbenches and seeded case drops. The detectors observe real enemy movement and windup/recovery edges, never manufacture an enemy phase or a free player attack. The selected gun works with keyboard and optional pointer aim.

| Relative ID | Instrument | Real condition |
| --- | --- | --- |
| 0 | Встречный упор | A landed, direct shot can break a normal enemy's **active, approaching** lunge. Merely aiming during the windup is not enough. |
| 1 | Обратный знак | A normal close-range shooter must have genuinely backpedaled for consecutive ticks. The mark does not replace damage. |
| 2 | Смотровой створ | An opposed probe tags one ordinary ranged tell. It suppresses only that same foe's naturally spawned next shot matching the observed direction; other enemies are unaffected. |
| 3 | Ложный щелчок | First land outside the direction of a committed windup. Follow up during the same foe's actual recovery to cash in once. |
| 4 | Медленная сеть | A direct contact selects at most two visible normal neighbors; their next steps are damped, but already committed attacks are not canceled. |
| 5 | Размотчик | A still-flying projectile can turn once toward an enemy that actually became visible, within a narrow forward cone and a clear projectile-to-target line. |
| 6 | Два ритма | When a direct hit catches a live windup, it can also mark a close distinct visible opponent in recovery; it does not damage that second target. |
| 7 | Пробный свисток | A non-damaging probe records a neutral opponent and displays its next actual aimed windup, without changing its normal shot. |

Signal state is temporary and is cleared by room load. Existing checkpoint grammar, room selection, gear and other weapon behavior are not changed. Synthetic subshots, reflected shots and already-hit rays cannot trigger the band. The stationary cue remains present under reduced effects. The Observatory and Quarry systems, spells, terrain and boss progression are not changed.

Integration: append Signal as a contiguous tail band. The catalogue computes SIGNAL_FIRST from the unique first live Motion::SignalBrace. Append eight catalogue rows together after existing released IDs; no legacy-art table edits are needed. The renderer chooses Signal art by relative index, then applies existing relic overlays and native Badge machinery unchanged.
