// SPDX-License-Identifier: GPL-3.0-only
//! Read-only field notebook; comparisons use the catalog rather than save data.
use sparkshaft::gun_catalog::{GUNS, GunSpec, Motion};

#[derive(Debug, Default)]
pub struct Guide {
    pub selected: usize,
    pinned: Option<usize>,
}
impl Guide {
    pub fn move_by(&mut self, change: i32) {
        self.selected = (self.selected as i32 + change).rem_euclid(GUNS.len() as i32) as usize;
    }

    pub fn pin(&mut self) {
        self.pinned = (self.pinned != Some(self.selected)).then_some(self.selected);
    }
}

fn motion_name(motion: Motion) -> &'static str {
    match motion {
        Motion::Normal => "ПРЯМОЙ",
        Motion::Swerve => "ВОЛНА",
        Motion::Seek => "ПОИСК",
        Motion::Return => "ВОЗВРАТ",
        Motion::Stall => "ПАУЗА",
        Motion::Pierce => "ПРОБИТИЕ",
        Motion::Reflect => "РИКОШЕТ",
        Motion::Burst => "ВЗРЫВ",
        Motion::Ghost => "СКВОЗЬ СТЕНЫ",
        Motion::Switchback => "РЕВЕРС",
        Motion::Dogleg => "СТУПЕНЬ",
        Motion::Ratchet => "РИТМ",
        Motion::TimedPulse => "ТАЙМЕР",
        Motion::FaultPulse => "ЗАРЯД У СТЕНЫ",
        Motion::Fracture => "СКОЛ",
        Motion::Skim => "ВДОЛЬ ГРАНИ",
        Motion::Glider => "ПЛАНЁР",
        Motion::Brace => "ЩИТОК",
        Motion::Signal => "ПО СИГНАЛУ",
        Motion::Guide => "ВЕДЕНИЕ",
        Motion::Intercept => "ПЕРЕХВАТ",
        Motion::Seam => "НАСЕЧКА",
        Motion::Lantern => "КАПСУЛА",
        Motion::Relay => "ПЕРЕВОД",
        Motion::Jam => "СБИВАЕТ ЗАМАХ",
        Motion::Counterweight => "ОТХОД",
        Motion::Sidecar => "ОБХОД",
        Motion::Stay => "СТОЙКА",
        Motion::Traverse => "СМЕНА УГЛА",
        Motion::Glance => "КАСАТЕЛЬНАЯ",
        Motion::Trip => "НИТЬ",
        Motion::Arc => "ДУГА",
        Motion::Dock => "ЯКОРЬ",
        Motion::Exposure => "ДВИЖЕНИЕ",
        Motion::Trolley => "ПЕРЕСТАНОВКА",
        Motion::Shadow => "ВИДИМОСТЬ",
        Motion::Beacon => "ОТСРОЧКА",
        Motion::Leash => "ТРОС",
        Motion::Braced => "УПОР",
        Motion::Crosswind => "ОТКЛОНЕНИЕ",
        Motion::Wye => "ВЕНТИЛЬ",
        Motion::Overtone => "ПЕРЕНОС МЕТКИ",
        Motion::Countervoice => "ЭХО СПЕЛЛА",
        Motion::VentCall => "ЗОВ ВЕНТИЛЯ",
        Motion::Beat => "ПОВТОР ПО ТАКТУ",
        Motion::Dampen => "ЗАДЕРЖКА ПУЛИ",
        Motion::Conductor => "СМЕНА ЗАМАХА",
        Motion::Disarm => "РАЗМЫКАНИЕ",
        Motion::Unison => "СВЯЗЬ ЛУЧЕЙ",
        Motion::Released => "ОТПУЩЕН",
        Motion::United => "СВЯЗАН",
        Motion::Insulate => "ИЗОЛЯЦИЯ",
        Motion::Retort => "ОТВЕТ НА УРОН",
        Motion::Shunt => "РЫВОК-СПУСК",
        Motion::RecoveryMark => "ПЕРЕУЧЁТ",
        Motion::ScreenBearer => "ПОДВИЖНЫЙ ЩИТ",
        Motion::FanLane => "ПОТОК",
        Motion::SkipLead => "ПРОПУСК ЦЕЛИ",
        Motion::ReleaseShot => "ПО ОТПУСКАНИЮ",
        Motion::Hub => "КОНЕЦ РЫВКА",
        Motion::GuardOffer => "ОТДАТЬ ЩИТ",
        Motion::PairNode => "СЛЕД СВЯЗКИ",
        Motion::FuseLoan => "ПЕРЕНОС ПРОГРЕВА",
        Motion::BreachKey => "ОТМЫЧКА БРОНИ",
        Motion::Curtain => "ОДНОСТОРОННИЙ ЭКРАН",
        Motion::Lure => "ПО СТАРОМУ СЛЕДУ",
        Motion::SideNotch => "УСТУП НА СТЕНЕ",
        Motion::Mover => "СДВИГ БОЧКИ",
        Motion::FuseWire => "ПОДПИТКА ВЗРЫВОМ",
        Motion::Pilot => "РУЧНОЙ ПОВОРОТ",
        Motion::RecoveryTrade => "ОБМЕН ВОССТАНОВЛЕНИЯ",
        Motion::RecoilStep => "ОТХОД ОТ СТЕНЫ",
        Motion::LungeHarness => "ПО КУРСУ РЫВКА",
        Motion::CarryBack => "ПОДБОР КЛЮЧА",
        Motion::CurtainSalvage => "РАЗБОР ШТОРКИ",
        Motion::TetherAnchor => "ТЯГА К СТЕНЕ",
        Motion::Listen => "СЛЕД СТРЕЛКА",
        Motion::LifeRelay => "ПЕРЕДАЧА СРОКА",
        Motion::EarlyDraw => "РАЗРЯД ПО СМЕНЕ",
        Motion::SpellDebt => "ОБМЕН ИСКРЫ",
        Motion::LeadLine => "КУРС НАПЕРЁД",
        Motion::DriftFire => "КУРС ОТ ШАГА",
        Motion::BarrelCone => "КОНУС ВЗРЫВА",
        Motion::SplayGap => "РАСПОР ТЕЛ",
        Motion::WarningShift => "СДВИГ ПРЕДУПРЕЖДЕНИЯ",
        Motion::LureUpdate => "ШТРИХ К ПРИВЯЗИ",
        Motion::DashPad => "СКОЛЬЖЕНИЕ РЫВКА",
        Motion::ParryLoad => "ЗАРЯД АМОРТИЗАТОРА",
        Motion::RewindBolt | Motion::Rewound => "НАЗАД ПО СЛЕДУ",
        Motion::TurnCock => "ПОВЕРНИ В ОКНЕ",
        Motion::ConvertBolt | Motion::Converted => "СМЕНА СТОРОНЫ",
        Motion::VentLift => "ПОДХВАТ ВОЗДУХОМ",
        Motion::RollingCart => "КАТУЧАЯ ПЛИТА",
        Motion::BootTrace => "НАЗАД ПО ШАГАМ",
        Motion::SiblingLeft | Motion::SiblingRight => "ПАРА ВЕТВЕЙ",
        Motion::BorrowLining => "ВКЛАДЫШ СМЕНЫ",
        Motion::ParallelRail => "СТОЙКА ПАРАЛЛЕЛЕЙ",
        Motion::BackDrive => "ПОЛЁТ ПРИ ОТХОДЕ",
        Motion::EnemyPincers => "ДВА ПЕРЕСЕЧЕНИЯ",
        Motion::SignalBrace => "ВСТРЕЧНЫЙ РЫВОК",
        Motion::SignalRetreat => "МЕТКА НА ОТХОДЕ",
        Motion::SignalGate => "ЗАПЕРЕТЬ ВЫСТРЕЛ",
        Motion::SignalFeint => "ЗАМАХ И ОТКЛИК",
        Motion::SignalNet => "ДВА СОСЕДА",
        Motion::SignalReappear => "ВЫХОД ИЗ ТЕНИ",
        Motion::SignalCross => "ДВА СОСТОЯНИЯ",
        Motion::SignalLesson => "ОСЬ НАМЕРЕНИЯ",
        Motion::ThreadPort | Motion::ThreadStar => "СВЯЗАННЫЕ ИГЛЫ",
        Motion::ThreadSpool => "БОКОВОЙ СДВИГ",
        Motion::ThreadShear => "ПЕРЕСЕЧЬ В РЫВКЕ",
        Motion::ThreadSquare => "СТУПЕНИ",
        Motion::ThreadReel | Motion::ThreadRetracted => "ВОЗВРАТ СО СМЕНОЙ",
        Motion::ThreadWingL | Motion::ThreadWingR => "БОКОВОЙ ВЫХОД",
        Motion::ThreadAnchor | Motion::ThreadHeld => "ТЯНУТЬ ОТ СТЕНЫ",
        Motion::ThreadComb => "ПОПЕРЕЧНЫЕ ЗУБЬЯ",
        Motion::ClearanceNotch => "ИМЕННАЯ ЗАСЕЧКА",
        Motion::ClearanceTangent | Motion::ClearanceArcLeft | Motion::ClearanceArcRight => "КАНТ ТЕЛА",
        Motion::ClearancePress => "ПОПЕРЕЧНЫЙ СДВИГ",
        Motion::ClearanceShell => "ОБХОД ПАНЦИРЯ",
        Motion::ClearanceStroke => "СЛЕД ПОД НОГАМИ",
        Motion::ClearanceTail => "ВХОД В ХВОСТ",

        Motion::ScissorPort | Motion::ScissorStar => "СХОД ДВУХ СТВОРОК",
        Motion::RibbonArc => "СПЛОШНАЯ ДУГА",
        Motion::AxisPair => "ДВЕ ОСИ",
        Motion::MirrorSeam => "ЗЕРКАЛЬНЫЙ ВЫХОД",
        Motion::TriangleNail => "ТРИ ЖИВЫХ УЗЛА",
        Motion::MarkedDetour => "ПОВОРОТ ОТ МЕТКИ",
        Motion::CatchFlight => "ЛОВЛЯ СВОЕЙ ПУЛИ",
        Motion::SteamSample => "РАСХОД ПАРА",
        Motion::BroadPlate => "РЕБРО И ПЛАШМЯ",
        Motion::GrowingKernel => "РАСТУЩИЙ ГАБАРИТ",
        Motion::CornerKey | Motion::CornerTaggedX | Motion::CornerTaggedY => "ДВЕ ГРАНИ",
        Motion::WarningVeer => "ОБХОД ПРЕДУПРЕЖДЕНИЯ",
        Motion::DecoyLamp => "ЛОЖНЫЙ ОГОНЬ",
        Motion::GuardMemory => "ПАМЯТЬ ЗАЩИТЫ",
        Motion::CartJunction => "ПЕРЕВОД КАТКА",
        Motion::ReversalRelay => "ПРОТИВ СТОРОНЫ",
        Motion::FreezeFrame => "ПАУЗА ПОЛЁТА",
        Motion::OppositeSeal | Motion::OrbitSpent => "ДВЕ СТОРОНЫ ЦЕЛИ",
        Motion::ThawShard => "ОБМЕН ЛЬДА",
        Motion::DashBrake => "СТОПОР РЫВКА",
        Motion::ValveBraid => "СВЯЗЬ КЛАПАНА",
        Motion::RecipePunch => "ДОНОР ПОПАДАНИЯ",
        Motion::SchoolLens => "ТРАЕКТОРИЯ ШКОЛЫ",
        Motion::FatigueRails => "РИТМ ИСТОЩЕНИЯ",
        Motion::CoalCarrier | Motion::LiveCoal => "ПЕРЕНОС ГОРЕНИЯ",
        Motion::SweepReply => "СЛЕД ОЧИСТКИ",
        Motion::FlankEcho => "ЭХО С ДРУГОЙ ТОЧКИ",
        Motion::PerimeterArmed | Motion::PerimeterRunning => "ОБХОД РАМКИ",
        Motion::ChokeGate => "РЕШЁТКА ЩЕЛИ",
        Motion::ThreatHunter | Motion::ThreatStamped => "ПРИЗ ОТ СТЕНЫ",
        Motion::RearBoss => "ЗАХОД С ТЫЛА",
        Motion::ReloadTurn => "ПОВОРОТ ПО ГОТОВНОСТИ",
        Motion::DistrictLens => "РИСУНОК РАЙОНА",
        Motion::LineRake => "СТУПЕНИ ПОЛОСЫ",
        Motion::DeadZone => "ТУСКЛОЕ НАЧАЛО",
        Motion::HollowFrame | Motion::FrameLeft | Motion::FrameRight => "ПУСТАЯ РАМКА",
        Motion::HollowRing => "ПУСТОЙ ЦЕНТР",
        Motion::BodyRebound => "ВОЗВРАТ ПО ПОПАДАНИЮ",
        Motion::CornerGuide => "ВИДИМЫЙ ОБХОД",
        Motion::CenterTurn => "КАСАТЕЛЬНАЯ ЦЕНТРА",
        Motion::CycleTriplet => "ТРИ ТАКТА",
        Motion::StrideSwitch => "ПЕРЕЙДИ СЛЕД ПУЛИ",
        Motion::FigureEightExit => "ВЫХОДНАЯ ВОСЬМЁРКА",
        Motion::TrailingWake => "БОЕВОЙ ХВОСТ",
        Motion::ImpactFan => "ВЕЕР КАСАНИЯ",
        Motion::CrossCurrent => "ПЕРЕСЕЧЕНИЕ",
        Motion::SpeedSwap => "ОБМЕН СКОРОСТИ",
        Motion::SightOnly => "ВИДИМЫЙ ЗАРЯД",
        Motion::SpeedTagged => "ОБМЕН ЗАКРЫТ",
        Motion::CopperCross => "ПОПЕРЁК С ШАГОМ",
        Motion::TriageLens => "ПО РАНЕНОЙ ЦЕЛИ",
        Motion::RoofPin => "ВЕРНИСЬ К ДУЛУ",
        Motion::FoldJoint => "ПОПЕРЕЧНОЕ КОЛЕНО",
        Motion::LandingGate => "ПРОСВЕТЫ ЗАТВОРА",
        Motion::PagingWheel => "ДВЕ БОЕВЫЕ ПАУЗЫ",
        Motion::SplitVein => "ДВЕ ЖИЛЫ У ТЕЛА",
        Motion::SlipstreamCut => "ОДИН ДИАГОНАЛЬНЫЙ СКОС",
        Motion::PairedStaple => "ДВЕ РАЗНЫЕ ЦЕЛИ",
        Motion::LethalSplice => "ДОБИТЬ И ПРОДОЛЖИТЬ",
        Motion::TunnelRibs => "СТЕНЫ ПО БОКАМ",
        Motion::CoverDuplex => "ДВА ОБХОДНЫХ ДУЛА",
        Motion::SnapRail => "ПРИВЯЗКА К ОСИ",
        Motion::CounterWeight => "ОБРАТНОЕ ЗЕРКАЛО",
        Motion::TellTrap => "КОНЕЦ ЗАМАХА",
        Motion::RecoveryLatch => "УЯЗВИМОЕ ВОССТАНОВЛЕНИЕ",
        Motion::AuxTwoCount => "МЕТКА, ЗАТЕМ УДАР",
        Motion::AuxExposeSiphon => "РАСХОД ПРОСВЕТА",
        Motion::AuxEdgeBrush => "КАСАТЕЛЬНЫЙ ХОЛОД",
        Motion::AuxShiftSeats => "ОБМЕН ПОЗИЦИЙ",
        Motion::AuxStillBore => "ДАЛЬНИЙ УДАР",
        Motion::AuxFalseReload | Motion::AuxWaitLatched | Motion::AuxWaitReleased => "ОЖИДАНИЕ ВРАГА",
        Motion::AuxCrossedRails | Motion::AuxChargedRail => "ПЕРЕКРЁСТНЫЙ ЗАРЯД",
        Motion::AuxLastEcho => "ОСКОЛОК НАЗАД",
        Motion::AuxBrickStitch | Motion::AuxBrickPinned | Motion::AuxBrickSkim=>"ШОВ В СТЕНЕ",
        Motion::AuxShortBelt=>"КОРОТКИЙ РЫВОК",
        Motion::AuxRubbleBrake=>"ОТБОЙ ОБВАЛА",
        Motion::AuxQuietStamp=>"МЕТКА В ПАУЗУ",
        Motion::AuxThinGlass | Motion::AuxThinSpent=>"ТОНКИЙ ПРОБОЙ",
        Motion::AuxTwinLead | Motion::AuxTwinCatch | Motion::AuxTwinned=>"ПОДХВАТ ИГЛЫ",
        Motion::AuxCrown | Motion::AuxCrownSpent=>"ОТГОЛОСОК ОТДАЧИ",
        Motion::AuxSpentCapsule=>"БОКОВОЙ ОСКОЛОК",
        Motion::ConduitFlare => "ФОКУС ОГНЕННЫХ ЧАР",
        Motion::ConduitIce | Motion::ConduitLatched => "ВЫСТРЕЛ ПОСЛЕ ОТТЕПЕЛИ",
        Motion::ConduitCounter => "ОТБОЙ ОПЛАЧЕННОЙ ЯРОСТЬЮ",
        Motion::ConduitCrook => "ОБРАТНЫЙ ХОД ОТ МЕТКИ",
        Motion::ConduitReleased => "ПЕРЕНАПРАВЛЕННЫЙ СНАРЯД",
        Motion::AuxSlotLatch | Motion::AuxSlotZero | Motion::AuxSlotOne => "ПАУЗА СЛОТОМ",
        Motion::AuxOrbitSwap | Motion::AuxSwapped => "ОБМЕН КУРСАМИ",
        Motion::AuxBorrowSpare | Motion::AuxBorrowed => "РЕЗЕРВНАЯ КАЛИБРОВКА",
        Motion::AuxTapSplit | Motion::AuxSplitOut => "РУЧНОЙ РАЗЪЁМ",
        Motion::AuxManualNock | Motion::AuxManualArmed => "РУЧНОЙ ВЗВОД",
        Motion::AuxQueuedShift | Motion::AuxQueueMoved => "ПЕРЕНОС ТОЧКИ ВЫСТРЕЛА",
        Motion::AuxRelayPickup | Motion::AuxPickupPark | Motion::AuxPickupOut => "ПОДХВАТ С ПОЛА",
        Motion::AuxReceiptPath | Motion::AuxReceiptOut => "КУРС НА ПАРНУЮ ЦЕЛЬ",
        Motion::StormLamp => "КРОМКА СВЕТА",
        Motion::StormDrip => "ЛУЖА КОНДЕНСАТА",
        Motion::StormRail => "КРАЙ ЭЛЕКТРОПОЛОСЫ",
        Motion::StormSteam => "КРАЙ ОБЛАКА",
        Motion::StormOrbit => "ДУГА ТЯГИ",
        Motion::StormSpan => "ДВЕ СТЕНКИ",
        Motion::StormWait => "ПЕРЕЖДАТЬ КАМНЕПАД",
        Motion::StormGate => "РАЗВОРОТ У КАРНИЗА",
        Motion::ConNextWard | Motion::ConNextScreen => "ОДНОРАЗОВАЯ СТАВНЯ",
        Motion::ConNextBlink => "СНАРЯД УХОДИТ ЗА ТОБОЙ",
        Motion::ConNextPush => "ОТДАЧА ОТ ЧАР",
        Motion::ConNextPull => "ПОВОРОТ ВРАЖЕСКОЙ ПУЛИ",
        Motion::ConNextMend => "ЗАЩИТА ПОСЛЕ ЛЕЧЕНИЯ",
        Motion::ConNextHaste => "СМЕНА ТЕМПА",
        Motion::ConNextDrain => "ОТВОД ЖИВОЙ ЦЕЛИ",
        Motion::ConNextEcho => "ДВА КРАЯ ВЕЕРА",
        Motion::ConNextReleased => "СНАРЯД ПОСЛЕ ЧАР",
        Motion::TechRackDecoy => "ПЕРЕНОС ОБМАНКИ",
        Motion::TechRackCover => "РЕМОНТ ЩИТА ПУЛЕЙ",
        Motion::TechRackBackflow => "ПОВОРОТ ЗА ПОЙМАННУЮ ЭНЕРГИЮ",
        Motion::TechRackBrake | Motion::TechRackCrossed => "ОБМЕН КУРСАМИ ПУЛЬ",
        Motion::TechRackClamp => "СНОС РЯДОМ С ЦЕЛЬЮ",
        Motion::TechRackMine => "РАННИЙ ПОДРЫВ",
        Motion::TechRackFront => "ЗАХОД ПОСЛЕ ФРОНТА",
        Motion::TechRackMech => "ПЛАСТИНА ЗА ПРОБИТИЕ",
        Motion::TechRackSpent => "СНАРЯД ПОСЛЕ СДЕЛКИ",
        Motion::TriggerBuffer => "ОДИН РАННИЙ ТАП",
        Motion::TriggerRecall => "ОТЗЫВ ЛЕТЯЩЕГО ВЫСТРЕЛА",
        Motion::TriggerSafety => "БОЧКА НЕ ПОДОЖЖЁТСЯ ПРИ УДЕРЖАНИИ",
        Motion::TriggerRelay => "ПЕРЕДАЧА ПОСЛЕ ПОПАДАНИЯ",
        Motion::PrimerAlternate => "ПОПЕРЕМЕННЫЕ ДУЛА",
        Motion::PrimerCrossL | Motion::PrimerCrossR => "КРЕСТ ДВУХ ПУЛЬ",
        Motion::PrimerLoop => "ДУГА ИЗ-ЗА СПИНЫ",
        Motion::PrimerBeam => "КОРОТКАЯ ШИРОКАЯ ПЛАНКА",
        Motion::ApprenticeSweep => "КОРОТКАЯ ДУГА",
        Motion::ApprenticeSaw => "ЗУБЧАТЫЙ ХОД",
        Motion::ApprenticeTwinL | Motion::ApprenticeTwinR | Motion::ApprenticeShiftL | Motion::ApprenticeShiftR => "СМЕНА СВОБОДНОЙ ПОЛОСЫ",
        Motion::ApprenticeGraze | Motion::ApprenticeTurn => "ОДИН ПОВОРОТ С КРАЯ",
        Motion::ApprenticeRotor => "ВРАЩЕНИЕ ПЛАНКИ",
        Motion::ApprenticeLoft => "КОРОТКИЙ ПЕРЕЛЁТ НАД БОЧКОЙ",
        Motion::AuxSoloYoke | Motion::AuxSoloBranch => "СВОБОДНАЯ РУКА",
        Motion::AuxDonorCoil | Motion::AuxDonorLeft | Motion::AuxDonorRight => "ДОНОРНАЯ ДУГА",
        Motion::AuxBladeBend | Motion::AuxBladeAfter => "ОТВОД ВЗМАХОМ",
        Motion::AuxGearTempo | Motion::AuxTempoZero | Motion::AuxTempoOne | Motion::AuxTempoDone => "ТАКТ ВТОРОЙ РУКИ",
        Motion::AuxQuietCoil => "ХОДОВАЯ СКОРОСТЬ",
        Motion::AuxMuzzleTether | Motion::AuxMuzzleOut => "ЗАЖИМ У ДУЛА",
        Motion::AuxShuttleLeft | Motion::AuxShuttleRight => "ДВА ПОПАДАНИЯ",
        Motion::AuxFadingGuide | Motion::AuxGuideFollow => "СЛЕД ПРОБЫ",
        Motion::AuxElliptic => "ЗАМКНУТАЯ ПЕТЛЯ",
        Motion::AuxPulseRow => "ТРИ ИМПУЛЬСА",
        Motion::AuxAccelerant => "РАЗГОН",
        Motion::AuxExpanding => "ШИРОКИЙ КРАЙ",
        Motion::AuxBodySkip => "ПЕРЕСКОК ТЕЛ",
        Motion::AuxQuarterWing | Motion::AuxWingDone => "БОКОВОЙ ЛУЧ",
        Motion::AuxBodyBank | Motion::AuxBodyBankSpent => "ОТСКОК ОТ ЦЕЛИ",
        Motion::AuxSenseNail | Motion::AuxSensorWait => "ШТИФТ-ДАТЧИК",
        Motion::RescueBeacon => "ПОВОРОТ К ВХОДУ",
        Motion::RescueInterlock => "РОВНЫЙ ЧИСТЫЙ ПРИЦЕЛ",
        Motion::RescueSurvey => "БЛИЖНИЙ ЗАМЕР",
        Motion::RescueSurveyExtended => "ЗАМЕР: ДАЛЬНИЙ ЗАРЯД",
        Motion::TreadSled => "КАРЕТКА ЗА ШАГОМ",
        Motion::TreadTripod => "ЗАМРИ И ОТСТУПИ",
        Motion::TreadChase => "ИДИ ПО СВОЕЙ ПОЛОСЕ",
        Motion::TreadFeint => "ШАГ В ОБЕ СТОРОНЫ",
        Motion::TreadCrossbar => "ПЕРЕЙДИ КУРС ЗАРЯДА",
        Motion::TreadRepose => "ОТСТУПИ И ПОПАДИ",
        Motion::RescueSpacing => "ДИСТАНЦИЯ ОТ ГЕРОЯ",
        Motion::AuxOpenSpiral => "РАСТУЩАЯ СПИРАЛЬ",
        Motion::AuxWaveNorth | Motion::AuxWaveSouth => "ДВЕ ВОЛНЫ",
        Motion::AuxCubicPath => "S-КРИВАЯ",
        Motion::AuxFlankArc | Motion::AuxFlankWrap | Motion::AuxFlankBite => "ОБХОД ТЕЛА",
        Motion::AuxImpactRecoil => "ОТКАТ ОТ ПОПАДАНИЯ",
        Motion::AuxCounterAim => "РУЧНОЙ ТОРМОЗ",
        Motion::AuxShearTips => "ВРАЩАЮЩИЕСЯ КРОМКИ",
        Motion::AuxFinitePierce | Motion::AuxFiniteSpent => "МЯГКИЙ ПРОБОЙ",
        Motion::AuxEngineCock => "КОРОТКИЙ ВЗВОД",
        Motion::AuxEngineDrop => "ТЯГОТЕНИЕ К ПОЛУ",
        Motion::AuxEnginePull => "ПОДТЯГИВАНИЕ",
        Motion::AuxEngineReturn | Motion::AuxEngineBackRay => "СЛЕДОМ",
        Motion::AuxEngineTrace | Motion::AuxEngineTraceAlt | Motion::AuxEnginePin | Motion::AuxEnginePinAlt | Motion::AuxEngineGuide => "КОПИР",
        Motion::AuxEngineSide => "БОКОВОЙ ТОЛЧОК",
    }
}

fn wrap(out: &mut [u8], s: &str, x: i32, mut y: i32, width: usize) {
    use crate::font::label;
    let mut line = String::new();
    for word in s.split_whitespace() {
        if !line.is_empty() && line.chars().count() + word.chars().count() + 1 > width {
            label(out, &line, x, y, 1, 0xf3dec5);
            y += 10;
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        label(out, &line, x, y, 1, 0xf3dec5);
    }
}

fn details(out: &mut [u8], gun: &GunSpec, x: i32, y: i32, accent: u32) {
    use crate::font::label;
    label(out, gun.name, x, y, 1, accent);
    let delay = gun
        .pattern
        .iter()
        .map(|shot| shot.delay)
        .max()
        .unwrap_or_default();
    label(
        out,
        &format!("ЗАРЯДЫ {}  ЦИКЛ {} Т", gun.pattern.len(), gun.cooldown),
        x,
        y + 11,
        1,
        0xf3dec5,
    );
    label(
        out,
        &format!("ПОСЛЕДНИЙ ЗАРЯД +{delay} Т"),
        x,
        y + 22,
        1,
        0xb1bfcc,
    );
    label(
        out,
        motion_name(gun.pattern[0].motion),
        x,
        y + 33,
        1,
        0x91ddd6,
    );
}

pub fn paint(out: &mut [u8], guide: &Guide) {
    use crate::font::{bolt, brushed_face, label, rect, seam};
    const PANEL: u32 = 0x202c3b;
    const PAPER: u32 = 0xf3dec5;
    const BRASS: u32 = 0xeab477;
    rect(out, 0, 0, 384, 216, 0x151d26);
    rect(out, 9, 11, 366, 194, 0x111b25);
    rect(out, 11, 13, 362, 190, PANEL);
    brushed_face(out, 12, 14, 360, 188, PANEL);
    seam(out, 9, 11, 366, 194, BRASS, 0x724d3b);
    for x in [15, 369] {
        for y in [17, 199] {
            bolt(out, x, y);
        }
    }
    label(out, "ПОЛЕВОЙ СПРАВОЧНИК", 23, 21, 2, BRASS);
    label(
        out,
        "СВОЙСТВА БАЗОВОЙ ПУШКИ БЕЗ МОДУЛЕЙ",
        23,
        42,
        1,
        0xadc2d2,
    );
    let first = guide.selected / 6 * 6;
    for (row, gun) in GUNS[first..(first + 6).min(GUNS.len())].iter().enumerate() {
        let i = first + row;
        let y = 59 + row as i32 * 17;
        if i == guide.selected {
            rect(out, 18, y - 3, 128, 15, 0x415664);
        }
        label(out, &format!("{:02}", i + 1), 23, y, 1, 0x91ddd6);
        label(out, gun.name, 42, y, 1, PAPER);
    }
    label(
        out,
        &format!("СТРАНИЦА {} / {}", first / 6 + 1, GUNS.len().div_ceil(6)),
        23,
        164,
        1,
        BRASS,
    );
    rect(out, 152, 55, 1, 120, 0x768084);
    let gun = &GUNS[guide.selected];
    details(out, gun, 165, 59, BRASS);
    if let Some(compare) = guide.pinned {
        rect(out, 164, 105, 194, 1, 0x768084);
        label(out, "ДЛЯ СРАВНЕНИЯ", 165, 112, 1, BRASS);
        details(out, &GUNS[compare], 165, 124, 0x91ddd6);
    } else {
        wrap(out, gun.desc, 165, 108, 31);
        let unlock = if gun.unlock == 0 {
            "СТАРТОВАЯ ПУШКА".into()
        } else {
            format!("ДОСТУПНА С ГЛУБИНЫ {}", gun.unlock)
        };
        label(out, &unlock, 165, 150, 1, 0x91ddd6);
    }
    label(
        out,
        "↑↓ ВЫБОР  ←→ СТРАНИЦА  ENTER СРАВНИТЬ  K / ESC ВЫХОД",
        22,
        186,
        1,
        PAPER,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages_wrap_and_pin_tracks_a_fixed_weapon() {
        let mut guide = Guide::default();
        guide.move_by(-1);
        assert_eq!(guide.selected, GUNS.len() - 1);
        guide.pin();
        guide.move_by(6);
        assert_eq!((guide.selected, guide.pinned), (5, Some(GUNS.len() - 1)));
        guide.move_by(-6);
        guide.pin();
        assert_eq!(guide.pinned, None);
    }

    #[test]
    fn all_catalog_entries_paint_native_with_a_fixed_margin() {
        let mut guide = Guide::default();
        let mut out = vec![0; 1536 * 864 * 4];
        for _ in GUNS {
            paint(&mut out, &guide);
            assert_eq!(&out[..4], &[0x15, 0x1d, 0x26, 255]);
            assert!(out.iter().any(|&byte| byte != 0));
            guide.move_by(1);
        }
    }
}
