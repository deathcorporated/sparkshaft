# Blueprint catalog at a physical workbench

Interact with a workbench, choose the blueprint tile and press Enter. The page
opens focussed on the weapon list. Both pairs of remapped menu arrows can
move the selection. Press Up on the first result to enter the behavior tabs;
Up again enters the availability filters. Left/Right changes the focused
group or filter; Down returns. Enter on either tab strip only returns to the
list, without consuming a charge. The chips and result rows are clickable.

PageUp/PageDown move six records; Home/End jump to the first/last filtered
result. They are local fallbacks, ignored if already bound in the active
profile. The existing weapon-switch binding (Tab by default) still selects the
actual physical slot, shown to the right of the filters. Escape or the bench
interaction closes the catalog. Key bindings and player saves are unchanged.

Group tags come from projectile angles, delays and live motion variants, not
weapon names. A blueprint can appear in several groups. “Open” denotes the
same current-depth requirement the forge uses; it does not promise a charge
is available. Opening, filtering, selecting, changing the focus and cancelling
do not craft. Enter on a row or a completed click on “Собрать / 1” makes exactly
one craft request. A valid request spends one charge and updates the existing
active weapon without wiping its upgrades or relics. The “already active,”
insufficient depth and empty result cases do not spend a charge.
