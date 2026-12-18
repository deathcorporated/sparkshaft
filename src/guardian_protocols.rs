// SPDX-License-Identifier: GPL-3.0-only
//! Higher archive trials have two distinct obstacles and a witnessed lock.
//! Retrying a failed obstacle repeats it instead of silently moving the gate.
use super::{Mechanic as M, Pattern as P, Program};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Seal {
    Sequence,
    Brace,
    Bond,
    Swap,
    Withdraw,
    Aim,
}
impl Seal {
    pub fn hint(self) -> &'static str {
        match self {
            Self::Sequence => "ПРОЙДИ ОБЕ ФАЗЫ НЕ ЗАДЕВ УГРОЗУ",
            Self::Brace => "В ПЕРЕДЫШКУ: СТОЙ В ГНЕЗДЕ",
            Self::Bond => "В ПЕРЕДЫШКУ: F У ПЛОМБЫ",
            Self::Swap => "В ПЕРЕДЫШКУ: СМЕНИ ОРУЖИЕ",
            Self::Withdraw => "В ПЕРЕДЫШКУ: УЙДИ ОТ ПЛОМБЫ",
            Self::Aim => "В ПЕРЕДЫШКУ: ЦЕЛЬСЯ В ПЛОМБУ",
        }
    }
}
#[derive(Clone, Copy)]
pub struct Protocol {
    pub leading: Program,
    pub seal: Seal,
    pub lock: (f32, f32),
    pub third: Option<P>,
    pub geometry: u8,
}
const fn obs(mechanic: M) -> P {
    P {
        mechanic,
        tell: 64,
        active: 60,
        rest: 60,
    }
}
const fn item(
    key: u16,
    title: &'static str,
    zone: usize,
    first: M,
    second: M,
    seal: Seal,
    lock: (f32, f32),
) -> Protocol {
    Protocol {
        leading: Program {
            key,
            title,
            counter: "У СТРАЖА ЕСТЬ БРОНЯ. СНИМИ БЛОКИРОВКУ.",
            attacks: [obs(first), obs(second)],
            zone,
        },
        seal,
        lock,
        third: None,
        geometry: 0,
    }
}
use M::*;
use Seal::*;
pub const PROTOCOLS: [Protocol; 24] = [
    item(
        34,
        "СТРАЖ ПРОПУСКА",
        0,
        Brake,
        Noise,
        Sequence,
        (192., 150.),
    ),
    item(35, "ТИХИЙ ПОРТ", 1, Noise, WeaponScan, Brace, (203., 156.)),
    item(
        36,
        "ПРОВОДНИК СЪЁМА",
        2,
        Counterflow,
        Orientation,
        Bond,
        (212., 163.),
    ),
    item(
        37,
        "ИНСПЕКТОР РЕВЕРСА",
        3,
        Orientation,
        Airlock,
        Swap,
        (182., 155.),
    ),
    item(
        38,
        "ПРИБРЕЖНЫЙ ОБМЕР",
        0,
        Airlock,
        Dwell,
        Withdraw,
        (175., 145.),
    ),
    item(39, "ДИСК ПРЕДЕЛА", 1, Dwell, WeaponScan, Aim, (231., 144.)),
    item(40, "СТАРШИЙ НАСОСА", 2, Sump, Brake, Sequence, (192., 143.)),
    item(
        41,
        "СТРАЖ ПЕРЕПУСКА",
        3,
        WeaponScan,
        Counterflow,
        Brace,
        (171., 157.),
    ),
    item(
        42,
        "ШУМОВОЙ ЗАМОК",
        0,
        Noise,
        Orientation,
        Bond,
        (228., 147.),
    ),
    item(
        43,
        "МЕДНЫЙ БЛОК",
        1,
        Counterflow,
        Airlock,
        Swap,
        (206., 150.),
    ),
    item(
        44,
        "НЕПОДВИЖНЫЙ ВЗВОД",
        2,
        Brake,
        Dwell,
        Withdraw,
        (196., 165.),
    ),
    item(45, "СТОРОЖ РЕЛЕ", 3, Orientation, Sump, Aim, (225., 148.)),
    item(
        46,
        "ДВЕРЬ ОПУСА",
        0,
        Airlock,
        WeaponScan,
        Sequence,
        (202., 151.),
    ),
    item(47, "ПЛОМБА ПЕПЛА", 1, WeaponScan, Noise, Bond, (158., 151.)),
    item(48, "ШЕСТЕРНЯ РЕЗЕРВА", 2, Dwell, Brake, Swap, (192., 149.)),
    item(
        49,
        "ОТСЕЧКА ВЕТРА",
        3,
        Counterflow,
        Noise,
        Withdraw,
        (223., 161.),
    ),
    item(50, "КОЛОКОЛ ВЕСА", 0, Sump, Dwell, Brace, (197., 147.)),
    item(51, "ПАМЯТЬ ВЫХОДА", 1, Noise, Airlock, Aim, (165., 157.)),
    item(
        52,
        "ОСЕВОЙ ВЕЧЕР",
        2,
        Orientation,
        Brake,
        Sequence,
        (199., 147.),
    ),
    item(53, "РЫЧАГ ТИШИНЫ", 3, Airlock, Noise, Swap, (218., 150.)),
    item(
        54,
        "РЕЗЕРВНЫЙ СЕРДЕЧНИК",
        0,
        WeaponScan,
        Dwell,
        Withdraw,
        (236., 143.),
    ),
    item(
        55,
        "РУКОЯТЬ ГЛУБИНЫ",
        1,
        Sump,
        Orientation,
        Bond,
        (166., 167.),
    ),
    item(
        56,
        "КЛАПАН ПОЗДНЕЙ СМЕНЫ",
        2,
        Brake,
        Sump,
        Aim,
        (217., 146.),
    ),
    item(
        57,
        "ОПОРНЫЙ ФЛАНЕЦ",
        3,
        Dwell,
        Counterflow,
        Brace,
        (187., 165.),
    ),
];
#[path = "guardian_protocol_catalog.rs"]
mod guardian_protocol_catalog;
pub use guardian_protocol_catalog::EXTENDED;

impl Protocol {
    pub fn stages(self) -> usize {
        if self.third.is_some() { 3 } else { 2 }
    }
    pub fn pattern(self, turn: usize) -> P {
        let stage = turn % self.stages();
        if stage == 2 {
            self.third.unwrap()
        } else {
            self.leading.attacks[stage]
        }
    }
    pub fn mask(self) -> u8 {
        (1 << self.stages()) - 1
    }
}
pub fn protocol(id: u16) -> Option<&'static Protocol> {
    let i = usize::from(id.checked_sub(34)?);
    if i < PROTOCOLS.len() {
        PROTOCOLS.get(i)
    } else {
        EXTENDED.get(i - PROTOCOLS.len())
    }
    .filter(|p| p.leading.key == id)
}
