// SPDX-License-Identifier: GPL-3.0-only
//! Keep the designated complete expansion from being packaged at a partial
//! checkpoint. Dev snapshots remain buildable for real game regression tests.
use crate::delve;

const NEW_RANGED: usize = crate::gun_catalog::GUNS.len() - crate::gun_catalog::LEGACY_GUN_COUNT;
const NEW_MELEE: usize = delve::melee::MeleeId::ALL.len();
const NEW_ARCHIVE: usize = delve::guardian_trials::TrialId::ALL.len()
    + delve::guardian_wave_b::GuardianB::ALL.len()
    + delve::guardian_wave_c::GuardianC::ALL.len()
    + delve::guardian_programs::COUNT;
const NEW_FORGE: usize = delve::supercraft_wave_a::RECIPES.len()
    + delve::supercraft_wave_b::Id::ALL.len()
    + delve::masterwork_c::Id::ALL.len()
    + delve::masterwork_d::Id::ALL.len()
    + delve::masterwork_e::Id::ALL.len()
    + delve::masterwork_f::Id::ALL.len()
    + delve::masterwork_g::Id::ALL.len()
    + delve::masterwork_h::Id::ALL.len()
    + delve::masterwork_i::Id::ALL.len()
    + delve::masterwork_j::Id::ALL.len();

const _: () = {
    if let Some(version) = option_env!("CARGO_PKG_VERSION")
        && matches!(version.as_bytes(), b"0.14.1" | b"0.14.1-hotfix.1" | b"0.14.1-hotfix.2" | b"0.14.1-hotfix.3")
    {
        assert!(NEW_RANGED == 280, "0.14.1 requires every one of the 280 new ranged models");
        assert!(NEW_MELEE == 80, "0.14.1 requires all 80 new melee models");
        assert!(NEW_ARCHIVE == 200, "0.14.1 requires all 200 new archive encounters");
        assert!(NEW_FORGE == 40, "0.14.1 requires all 40 new workshop recipes");
    }
};
