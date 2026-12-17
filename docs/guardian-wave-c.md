# Dispatcher III

Six additional opt-in bosses, IDs 8 through 13. A/B IDs, arenas and campaign encounters are not replaced. Wire DeskC page after prior dispatcher pages, with ordinary first-clear unlock through the existing GuardianDesk. Keep gc1 separate and read absent field as default in a later town codec. Use GuardianC::ALL and DeskC::menu to render/route keyboard input. DeskC::claim accepts one terminal victory per ID; no replay, campaign medals, or expedition checkpoints. F on the Valve changes the environmental hazard and never bypasses killing the boss. This tranche has zero alternate terminal finishes.

Plan keeps each encounter's Tell/Live/Recovery durations in one table. The active frame shares authoritative coordinates with the painter. Clamp the painter to world pixel coordinates, use normal movement even if set to reduced flash. Use Run::guardian_wave_c_status instead of general campaign settlement for this route. Call guardian_wave_c_paint::desk for menu, telegraph and boss in world layers, objective as room overlay. No full-screen frames are allocated by the controller or painter; individual native primitives write directly to the borrowed framebuffer.

| Guardian | Actual counter | What does not work |
| --- | --- | --- |
| Буксировщик | Leave the locked chain path laterally or break its LOS | Standing on the target pin through both pulls |
| Обжигальщик | Route behind stone, before the two expanding heat fronts release | Camping the first vent or expecting heat to be blocked in open floor |
| Разметчик | Step perpendicular to the locked stripe | Walking lengthwise through the same line |
| Распределитель | Cross into the cool half, or F at the physical valve during the early tell | Remaining on the hot half; repeated F does not flip it back |
| Дробильщик | Move into a diagonal gap formed by the frame's open corners | Holding position in an arm of the shrinking frame |
| Времянщик | Pause movement for both marked beats; stationary firing still works | Sprinting or dodging at the marked beat |

Keyboard-driven simulation paths for all six. Native harness verifies silhouettes and reduced cue. No full Bevy run or human balancing is implied.
