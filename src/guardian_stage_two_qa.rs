// SPDX-License-Identifier: GPL-3.0-only
//! End-to-end simulation of each additional optional Program (not a human balance run).
use super::melee::MeleeId;
use super::{
    Input, Mode,
    guardian_programs::{Desk, FIRST, PROGRAMS},
    guardian_trials::{Finish, GuardianDesk, Status},
};
use crate::{
    delve_layout::ROOM_COUNT,
    gun_catalog::{GUNS, LEGACY_GUN_COUNT, encode_slot, parse_slot},
};

#[test]
fn program_victories_cover_stage_two_and_stay_out_of_campaign() {
    const PUBLIC_014: (usize, usize, usize) = (38, 8, 48);
    assert_eq!(
        LEGACY_GUN_COUNT, 30,
        "legacy V1–V7 catalog ceiling must never rise"
    );
    assert_eq!(ROOM_COUNT, PUBLIC_014.2);
    assert!(GUNS.len() >= PUBLIC_014.0 + 32);
    assert!(MeleeId::ALL.len() >= PUBLIC_014.1 + 16);
    assert_eq!(FIRST, 14);
    assert!(PROGRAMS.len() >= 12);
    for (i, &id) in MeleeId::ALL.iter().enumerate() {
        assert_eq!(id as usize, i, "the m2 ordinal cannot drift");
    }
    for id in 0..GUNS.len() {
        let raw = encode_slot(Some(id as u16));
        assert_eq!(parse_slot(&raw, GUNS.len()), Some(Some(id as u16)));
    }
    let mut observed = Desk::default();
    let mut older = GuardianDesk::default();
    assert!(observed.launch(older, FIRST).is_none());
    assert!(older.recognize_prior_clear(true));
    for (offset, program) in PROGRAMS.iter().enumerate() {
        let key = program.key;
        assert_eq!(key, FIRST + offset as u16);
        let mut r = observed
            .launch(older, key)
            .expect("available from unlocked dispatcher");
        assert!(!r.is_campaign());
        assert_eq!(r.guardian_program_status(), Some(Status::Fighting));
        assert_eq!(observed.claim(&r), None, "no pre-award");
        assert_eq!(r.enemies.len(), 1);
        // Speed up the fixture; don't force victory, kill, receipt, or exit.
        r.enemies[0].hp = 1;
        (r.px, r.py) = (192., 182.);
        r.auto_aim = true;
        for _ in 0..75 {
            r.step(Input {
                fire: true,
                ..Input::default()
            });
            if r.mode == Mode::Won {
                break;
            }
        }
        assert_eq!(
            r.guardian_program_status(),
            Some(Status::Result(Finish::DefeatedGuardian)),
            "program {key}"
        );
        assert_eq!(observed.claim(&r), Some(key));
        r.step(Input {
            confirm: true,
            ..Input::default()
        });
        assert_eq!(
            r.guardian_program_status(),
            Some(Status::ExitTown(Finish::DefeatedGuardian))
        );
        assert_eq!(observed.claim(&r), None, "no award after exiting");
        observed = Desk::decode(&observed.encode()).expect("dispatcher roundtrip");
        assert!(observed.has(key));
    }
    eprintln!(
        "Range +{} / melee +{} since v0.14.0; optional 4+4+6+{}; campaign still {} rooms.",
        GUNS.len() - PUBLIC_014.0,
        MeleeId::ALL.len() - PUBLIC_014.1,
        PROGRAMS.len(),
        ROOM_COUNT
    );
}
