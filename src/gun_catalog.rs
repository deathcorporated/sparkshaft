// SPDX-License-Identifier: GPL-3.0-only
//! Authored fantasy weapon blueprints. Relics and run modules are not
//! weapons and never affect this count. A donated pattern combines with a
//! blueprint's own volley; chips/relics layer independently through combat.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Motion {
    Normal,
    /// Turns periodically, creating a wave around the firing vector.
    Swerve,
    /// Nudges its heading toward a living target.
    Seek,
    /// Swings back toward the shooter once it has travelled outward.
    Return,
    /// Pauses during flight, then continues along its path.
    Stall,
    /// Starts with native enemy penetration.
    Pierce,
    /// Starts with a native ricochet.
    Reflect,
    /// Detonates on impact.
    Burst,
    /// Passes through cover independently of run upgrades.
    Ghost,
    /// Pauses, reverses along its original direction and travels past the shooter.
    Switchback,
    /// A short perpendicular leg changes the offset without teleporting.
    Dogleg,
    /// Repeated fast/slow steps, unlike a single Stall.
    Ratchet,
    /// Detonates after a fixed flight time, not when it hits something.
    TimedPulse,
    /// Discharges only against actual arena cover, never the outside rim.
    FaultPulse,
    /// Leaves two reflected paths after making contact with arena cover.
    Fracture,
    /// Continues parallel to the first cover it brushes.
    Skim,
    /// Loses forward speed and arcs down in screen-space, without chasing a target.
    Glider,
    Brace,
    Signal,
    Guide,
    Intercept,
    Seam,
    Lantern,
    Relay,
    Jam,
    Counterweight,
    Sidecar,
    Stay,
    Traverse,
    Glance,
    Trip,
    Arc,
    Dock,
    Exposure,
    Trolley,
    Shadow,
    Beacon,
    Leash,
    Braced,
    Crosswind,
    Wye,
    Overtone,
    Countervoice,
    VentCall,
    Beat,
    Dampen,
    Conductor,
    Disarm,
    Unison,
    /// Internal collision stamps, never craftable or emitted by the player.
    Released,
    United,
    Insulate,
    Retort,
    Shunt,
    RecoveryMark,
    ScreenBearer,
    FanLane,
    SkipLead,
    ReleaseShot,
    Hub,
    GuardOffer,
    PairNode,
    FuseLoan,
    BreachKey,
    Curtain,
    Lure,
    SideNotch,
    Mover,
    FuseWire,
    Pilot,
    RecoveryTrade,
    RecoilStep,
    LungeHarness,
    CarryBack,
    AuxTwoCount,
    AuxExposeSiphon,
    AuxEdgeBrush,
    AuxShiftSeats,
    AuxStillBore,
    AuxFalseReload,
    AuxCrossedRails,
    AuxLastEcho,
    /// Derived flight states for the auxiliary weapons (never catalog entries).
    AuxWaitLatched,
    AuxWaitReleased,
    AuxChargedRail,
    AuxBrickStitch,
    AuxShortBelt,
    AuxRubbleBrake,
    AuxQuietStamp,
    AuxThinGlass,
    AuxTwinLead,
    AuxTwinCatch,
    AuxCrown,
    AuxSpentCapsule,
    AuxBrickPinned,
    AuxBrickSkim,
    AuxThinSpent,
    AuxTwinned,
    AuxCrownSpent,
    AuxSlotLatch,
    AuxOrbitSwap,
    AuxBorrowSpare,
    AuxTapSplit,
    AuxManualNock,
    AuxQueuedShift,
    AuxRelayPickup,
    AuxReceiptPath,
    AuxSlotZero,
    AuxSlotOne,
    AuxSwapped,
    AuxBorrowed,
    AuxSplitOut,
    AuxManualArmed,
    AuxQueueMoved,
    AuxPickupPark,
    AuxPickupOut,
    AuxReceiptOut,
    AuxSoloYoke,
    AuxDonorCoil,
    AuxBladeBend,
    AuxGearTempo,
    AuxQuietCoil,
    AuxMuzzleTether,
    AuxShuttleLeft,
    AuxFadingGuide,
    AuxSoloBranch,
    AuxDonorLeft,
    AuxDonorRight,
    AuxBladeAfter,
    AuxTempoZero,
    AuxTempoOne,
    AuxTempoDone,
    AuxMuzzleOut,
    AuxShuttleRight,
    AuxGuideFollow,
    AuxElliptic,
    AuxPulseRow,
    AuxAccelerant,
    AuxExpanding,
    AuxBodySkip,
    AuxQuarterWing,
    AuxBodyBank,
    AuxSenseNail,
    AuxWingDone,
    AuxBodyBankSpent,
    AuxSensorWait,
    AuxOpenSpiral,
    AuxWaveNorth,
    AuxCubicPath,
    AuxFlankArc,
    AuxImpactRecoil,
    AuxCounterAim,
    AuxShearTips,
    AuxFinitePierce,
    AuxWaveSouth,
    AuxFlankWrap,
    AuxFlankBite,
    AuxFiniteSpent,
    AuxEngineCock,
    AuxEngineDrop,
    AuxEnginePull,
    AuxEngineReturn,
    AuxEngineBackRay,
    AuxEngineTrace,
    AuxEngineTraceAlt,
    AuxEnginePin,
    AuxEnginePinAlt,
    AuxEngineGuide,
    AuxEngineSide,




    ConduitFlare, ConduitIce, ConduitLatched, ConduitCounter, ConduitCrook, ConduitReleased,
    ConNextWard, ConNextScreen, ConNextBlink, ConNextPush, ConNextPull, ConNextMend,
    ConNextHaste, ConNextDrain, ConNextEcho, ConNextReleased,
    TechRackDecoy, TechRackCover, TechRackBackflow, TechRackBrake, TechRackClamp,
    TechRackMine, TechRackFront, TechRackMech, TechRackSpent, TechRackCrossed,
    TriggerBuffer, TriggerRecall, TriggerSafety, TriggerRelay,
    PrimerAlternate, PrimerCrossL, PrimerCrossR, PrimerLoop, PrimerBeam,
    ApprenticeSweep, ApprenticeSaw, ApprenticeTwinL, ApprenticeTwinR,
    ApprenticeShiftL, ApprenticeShiftR, ApprenticeGraze, ApprenticeTurn,
    ApprenticeRotor, ApprenticeLoft,
    CurtainSalvage,
    TetherAnchor,
    Listen,
    LifeRelay,
    EarlyDraw,
    SpellDebt,
    LeadLine,
    DriftFire,
    BarrelCone,
    SplayGap,
    WarningShift,
    LureUpdate,
    DashPad,
    ParryLoad,
    RewindBolt,
    TurnCock,
    ConvertBolt,
    /// Terminal one-shot hostile reactions. Not available in blueprints.
    Rewound,
    Converted,
    VentLift,
    RollingCart,
    BootTrace,
    SiblingLeft,
    SiblingRight,
    BorrowLining,
    ParallelRail,
    BackDrive,
    EnemyPincers,
    ScissorPort,
    ScissorStar,
    RibbonArc,
    AxisPair,
    MirrorSeam,
    TriangleNail,
    MarkedDetour,
    CatchFlight,
    SteamSample,
    BroadPlate,
    GrowingKernel,
    CornerKey,
    WarningVeer,
    DecoyLamp,
    GuardMemory,
    CartJunction,
    ReversalRelay,
    /// Internal state after the first normal-axis cover impact.
    CornerTaggedX,
    CornerTaggedY,
    FreezeFrame,
    OppositeSeal,
    ThawShard,
    DashBrake,
    ValveBraid,
    RecipePunch,
    SchoolLens,
    FatigueRails,
    OrbitSpent,
    CoalCarrier,
    SweepReply,
    FlankEcho,
    PerimeterArmed,
    ChokeGate,
    ThreatHunter,
    RearBoss,
    ReloadTurn,
    LiveCoal,
    PerimeterRunning,
    ThreatStamped,
    DistrictLens,
    LineRake,
    DeadZone,
    HollowFrame,
    HollowRing,
    BodyRebound,
    CornerGuide,
    CenterTurn,
    FrameLeft,
    FrameRight,
    CycleTriplet,
    StrideSwitch,
    FigureEightExit,
    TrailingWake,
    ImpactFan,
    CrossCurrent,
    SpeedSwap,
    SightOnly,
    SpeedTagged,
    CopperCross,
    TriageLens,
    RoofPin,
    FoldJoint,
    LandingGate,
    PagingWheel,
    SplitVein,
    SlipstreamCut,
    PairedStaple,
    LethalSplice,
    TunnelRibs,
    CoverDuplex,
    SnapRail,
    CounterWeight,
    TellTrap,
    RecoveryLatch,
    SignalBrace,
    SignalRetreat,
    SignalGate,
    SignalFeint,
    SignalNet,
    SignalReappear,
    SignalCross,
    SignalLesson,
    ThreadPort,
    ThreadStar,
    ThreadSpool,
    ThreadShear,
    ThreadSquare,
    ThreadReel,
    ThreadRetracted,
    ThreadWingL,
    ThreadWingR,
    ThreadAnchor,
    ThreadHeld,
    ThreadComb,
    ClearanceNotch,
    ClearanceTangent,
    ClearanceArcLeft,
    ClearanceArcRight,
    ClearancePress,
    ClearanceShell,
    ClearanceStroke,
    ClearanceTail,



    StormLamp,
    RescueBeacon,
    RescueInterlock,
    RescueSurvey,
    RescueSurveyExtended,
    RescueSpacing,
    TreadSled, TreadTripod, TreadChase, TreadFeint, TreadCrossbar, TreadRepose,
    StormDrip,
    StormRail,
    StormSteam,
    StormOrbit,
    StormSpan,
    StormWait,
    StormGate,
}

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    /// Offset in radians from the player's aim.
    pub angle: f32,
    /// Fixed 60 Hz simulation ticks after the trigger pull.
    pub delay: u8,
    pub motion: Motion,
    /// Multiplier of the baseline arcade projectile speed.
    pub speed: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct GunSpec {
    pub name: &'static str,
    pub desc: &'static str,
    /// Earliest eligible cleared depth; zero means a starting chassis.
    pub unlock: usize,
    pub chassis: usize,
    pub cooldown: u16,
    pub pattern: &'static [Ray],
}

use Motion::*;
const fn ray(angle: f32, delay: u8, motion: Motion, speed: f32) -> Ray {
    Ray {
        angle,
        delay,
        motion,
        speed,
    }
}

macro_rules! gun {
    ($name:literal,$desc:literal,$unlock:literal,$chassis:literal,$cooldown:literal; $($ray:expr),+ $(,)?) => {
        GunSpec {name:$name,desc:$desc,unlock:$unlock,chassis:$chassis,cooldown:$cooldown,pattern:&[$($ray),+]}
    };
}

/// Stable ordinal in the ranged-weapon catalog. Not a chassis or masterwork ID.
pub type GunId = u16;

/// Versions 1–7 could write only the catalog shipped with those formats.
pub const LEGACY_GUN_COUNT: usize = 30;

pub fn parse_id(token: &str, catalog_len: usize) -> Option<GunId> {
    let id: GunId = token.parse().ok()?;
    (usize::from(id) < catalog_len).then_some(id)
}

/// Only v8 and newer use '-' for the empty value; every u16 can be a model.
pub fn parse_slot(token: &str, catalog_len: usize) -> Option<Option<GunId>> {
    if token == "-" {
        return Some(None);
    }
    let id = parse_id(token, catalog_len)?;
    (id.to_string() == token).then_some(Some(id))
}

pub fn encode_slot(id: Option<GunId>) -> String {
    id.map_or_else(|| "-".into(), |id| id.to_string())
}

pub const GUNS: [GunSpec; 182 + crate::ranged_aux_catalog::COUNT + crate::ranged_spell_conduit::COUNT + crate::ranged_signal_catalog::COUNT + crate::delve::ranged_stormwork::COUNT + crate::ranged_conduit_next::COUNT + crate::ranged_tech_rack::COUNT + crate::ranged_threadwork_catalog::COUNT + crate::delve::ranged_rescue::COUNT + crate::ranged_guardrails::COUNT + crate::ranged_clearance_catalog::COUNT + crate::ranged_foundry_primer::COUNT + crate::ranged_apprentice::COUNT + crate::ranged_treadwork_catalog::COUNT] = [
    gun!("ИМПУЛЬС","Быстрый прямой одиночный выстрел.",0,0,13;
        ray(0.,0,Normal,1.0)),
    gun!("ВЕЕР","Прямой заряд и два боковых луча.",0,1,18;
        ray(0.,0,Normal,0.90),ray(-0.28,0,Normal,0.90),ray(0.28,0,Normal,0.90)),
    gun!("БУР","Прямой заряд проходит сквозь врага.",0,2,24;
        ray(0.,0,Pierce,1.23)),
    gun!("УЖ","Один заряд петляет и заходит сбоку.",3,0,16;
        ray(0.,0,Swerve,1.0)),
    gun!("СТРУНА","Одиночный выстрел повторяется с паузой.",5,0,17;
        ray(0.,0,Normal,1.10),ray(0.,8,Normal,1.10)),
    gun!("СКОБА","Два боковых заряда отражаются от стен.",6,1,22;
        ray(-0.40,0,Reflect,0.94),ray(0.40,0,Reflect,0.94)),
    gun!("ИЩЕЙКА","Заряд отклоняется к ближайшей цели.",8,0,21;
        ray(0.,0,Seek,0.93)),
    gun!("ЗАСЛОН","Медленные заряды замирают и перекрывают подход.",9,1,25;
        ray(-0.31,0,Stall,0.82),ray(0.31,0,Stall,0.82)),
    gun!("КРЮК","Ушедший вперёд заряд возвращается к тебе.",11,2,23;
        ray(0.,0,Return,1.04)),
    gun!("КАПЛЯ","Тяжёлый заряд лопается при попадании.",12,2,25;
        ray(0.,0,Burst,0.84)),
    gun!("ПРОСВЕТ","Быстрый заряд проходит сквозь укрытия.",13,2,27;
        ray(0.,0,Ghost,1.25)),
    gun!("ПРИБОЙ","Два петляющих заряда выходят навстречу друг другу.",14,1,25;
        ray(-0.24,0,Swerve,0.98),ray(0.31,8,Swerve,1.08)),
    gun!("МАЯТНИК","Первый луч отскакивает, следом идёт ищущий.",15,1,26;
        ray(-0.42,0,Reflect,1.06),ray(0.16,7,Seek,0.92)),
    gun!("ШПАЛА","Пробой по центру, задержанные заряды по бокам.",17,2,27;
        ray(0.,0,Pierce,1.18),ray(-0.38,6,Stall,0.78),ray(0.38,6,Stall,0.78)),
    gun!("ВИЛКА","Два расходящихся заряда сходятся на обратном пути.",18,1,28;
        ray(-0.42,0,Return,1.06),ray(0.42,0,Return,1.06)),
    gun!("ГРОЗДЬ","Две лопающиеся капли с разной задержкой.",19,0,28;
        ray(-0.11,0,Burst,0.78),ray(0.16,10,Burst,0.92)),
    gun!("ЩЕЛЬ","Фазовый центр и обычный широкий веер.",20,1,28;
        ray(0.,0,Ghost,1.14),ray(-0.55,0,Normal,0.9),ray(0.55,0,Normal,0.9)),
    gun!("ГНЕЗДО","Три ищущих заряда выходят по очереди.",21,0,28;
        ray(-0.35,0,Seek,0.82),ray(0.35,6,Seek,0.9),ray(0.,12,Seek,1.0)),
    gun!("ЗУБЕЦ","Два рикошета расходятся, петля идёт центром.",22,1,30;
        ray(-0.55,0,Reflect,0.94),ray(0.55,0,Reflect,0.94),ray(0.,0,Swerve,1.12)),
    gun!("ЗАВЕСА","Два заряда тормозят, фазовая игла догоняет их.",23,2,30;
        ray(-0.30,0,Stall,0.86),ray(0.30,0,Stall,0.86),ray(0.,8,Ghost,1.02)),
    gun!("ОРБИТА","Четыре расходящихся заряда возвращаются с разных сторон.",24,1,34;
        ray(0.,0,Return,0.95),ray(1.5708,0,Return,0.95),
        ray(-1.5708,0,Return,0.95),ray(3.14159,0,Return,0.95)),
    gun!("ЛОМАНЫЙ СВОД","Две волны отскоков образуют перекрёстные линии.",26,1,34;
        ray(-0.66,0,Reflect,0.92),ray(0.66,0,Reflect,0.92),
        ray(-0.25,8,Reflect,1.05),ray(0.25,8,Reflect,1.05)),
    gun!("ЛЕСТНИЦА","Три пробойные иглы прошивают зал по диагонали.",27,2,33;
        ray(-0.24,0,Pierce,0.94),ray(0.,7,Pierce,1.09),ray(0.24,14,Pierce,1.22)),
    gun!("РАЗВЕДЧИК","Лопающийся центр и два ищущих фланга.",29,0,34;
        ray(0.,0,Burst,0.83),ray(-0.52,6,Seek,1.01),ray(0.52,6,Seek,1.01)),
    gun!("ПРОТИВОТОК","Пробивает врагов спереди и проходит сквозь стену сзади.",30,2,32;
        ray(0.,0,Pierce,1.2),ray(3.14159,0,Ghost,1.1)),
    gun!("ПЕРЕХВАТ","Тормозящие заряды удерживают проход, за ними идёт ищущий залп.",32,0,37;
        ray(-0.44,0,Stall,0.76),ray(0.44,0,Stall,0.76),
        ray(-0.18,13,Seek,1.12),ray(0.18,13,Seek,1.12)),
    gun!("ЧЕТЫРЕ ТАКТА","Пробой, петля, отскок и разрыв в разном ритме.",34,2,39;
        ray(0.,0,Pierce,1.07),ray(-0.33,5,Swerve,0.93),
        ray(0.43,11,Reflect,0.94),ray(0.,17,Burst,1.10)),
    gun!("ЗЕРКАЛЬНЫЙ ХОР","Три отражения открывают путь двум фазовым зарядам.",36,1,40;
        ray(-0.63,0,Reflect,0.96),ray(0.,0,Reflect,0.96),ray(0.63,0,Reflect,0.96),
        ray(-0.2,12,Ghost,1.1),ray(0.2,12,Ghost,1.1)),
    gun!("ЗАТМЕНИЕ","Лопающийся заряд и четыре поздних возврата.",40,0,42;
        ray(0.,0,Burst,0.80),ray(-0.55,8,Return,1.01),ray(0.55,8,Return,1.01),
        ray(-1.19,16,Return,0.94),ray(1.19,16,Return,0.94)),
    gun!("ХОД ПЕЧИ","Пробивает центр, отражается по краям, ищет и возвращает остаточный залп.",43,2,45;
        ray(0.,0,Pierce,1.20),ray(-0.52,0,Reflect,1.),ray(0.52,0,Reflect,1.),
        ray(-0.24,9,Seek,1.04),ray(0.24,9,Seek,1.04),
        ray(-0.85,18,Return,0.94),ray(0.85,18,Return,0.94)),
    // Wave A begins after the original IDs. Unlocks interleave with those older
    // models so the new mechanics arrive during a run, not only after its finale.
    gun!("КОНТРХОД","Замирает, разворачивается и простреливает путь позади точки выстрела.",7,0,26;
        ray(0.,0,Switchback,1.0)),
    gun!("КОЛЕНО","Заряд делает поперечный шаг и уходит по параллельной линии.",12,0,23;
        ray(0.,0,Dogleg,1.04)),
    gun!("ХРАПОВИК","Две дорожки ускоряются короткими рывками в разном такте.",16,1,29;
        ray(-0.15,0,Ratchet,0.90),ray(0.13,5,Ratchet,0.90)),
    gun!("СВЕЧА","Импульс разрывается по таймеру в воздухе; удар о стену его гасит.",20,0,31;
        ray(0.,0,TimedPulse,0.93)),
    gun!("ПЛИТА","Удар об укрытие даёт всплеск перед стеной; край комнаты его не запускает.",24,2,32;
        ray(0.,0,FaultPulse,1.02)),
    gun!("СКОЛЬЩИК","Укрытие откалывает два отражённых осколка по разным углам.",29,1,34;
        ray(0.,0,Fracture,1.07)),
    gun!("РЕБРО","Первое касание укрытия переводит заряд вдоль грани.",35,1,29;
        ray(0.,0,Skim,1.01)),
    gun!("ПАРУС","Заряды замедляются и спускаются по дуге без самонаведения.",41,2,36;
        ray(-0.34,0,Glider,0.96),ray(-0.51,8,Glider,1.12)),
    // Wave B: deploy, command and support. IDs are appended, never recycled.
    gun!("КОНТРФОРС","В упор к укрытию ставит щиток на одну пулю.",9,0,27;
        ray(0.,0,Brace,0.94)),
    gun!("СИГНАЛЬЩИК","Ставит заряд. После перезарядки снова нажми огонь.",13,2,34;
        ray(0.,0,Signal,0.88)),
    gun!("ШТУРВАЛ","Держи огонь и веди заряд стрелками. Отпустил — летит прямо.",17,0,28;
        ray(0.,0,Guide,0.95)),
    gun!("ПРОТИВОФАЗА","Перехватывает одну встречную вражескую пулю.",22,0,26;
        ray(0.,0,Intercept,1.06)),
    gun!("ЧЕРТИЛКА","Насечка усиливает один следующий удар ближнего оружия.",27,1,28;
        ray(0.,0,Seam,1.05)),
    gun!("ЗАПАСНОЙ СВЕТ","Оставляет одну подбираемую капсулу выносливости за комнату.",31,0,30;
        ray(0.,0,Lantern,0.88)),
    gun!("ПЕРЕКЛЮЧАТЕЛЬ","После попадания уводит заряд к другой видимой отмеченной цели.",36,1,30;
        ray(0.,0,Relay,0.97)),
    gun!("ГЛУШАК","Сбивает настоящий замах обычного врага, но не босса.",40,0,31;
        ray(0.,0,Jam,1.09)),
    // Wave C. Stable existing IDs and previous waves keep their original behavior.
    gun!("ПРОТИВОВЕС","Выстрел отводит назад и тратит выносливость.",8,0,26;
        ray(0.,0,Counterweight,1.02)),
    gun!("ОБХОДЧИК","Движение вбок открывает левый или правый угол выстрела.",12,1,24;
        ray(0.,0,Sidecar,0.96)),
    gun!("КЛЕПСИДРА","Не уходи с точки, чтобы выпустить второй импульс.",17,0,31;
        ray(0.,0,Normal,0.97),ray(0.05,16,Stay,0.97)),
    gun!("ЛЕБЁДКА","Сместись вбок: второй луч стартует с твоей новой позиции.",23,1,32;
        ray(0.,0,Normal,0.93),ray(0.,16,Traverse,1.01)),
    gun!("ВАТЕРПАС","Отражается лишь при первом касательном ударе об укрытие.",27,0,27;
        ray(0.,0,Glance,0.97)),
    gun!("ВЕХА","Ставит нить, срывающую первое пересечение обычного врага.",32,1,34;
        ray(0.,0,Trip,0.91)),
    gun!("ЦИРКУЛЬ","Заряд описывает дугу вокруг исходной позиции.",37,1,33;
        ray(0.,0,Arc,0.90)),
    gun!("ПРИЧАЛ","Якорь направляет один нейтральный рывок при видимости.",41,0,30;
        ray(0.,0,Dock,0.88)),
    gun!("ЭКСПОНОМЕТР","Нужна движущаяся цель. Неподвижная останавливает луч.",9,0,24;
        ray(0.,0,Exposure,1.00)),
    gun!("ШТАНГА","Сдвигает незажжённую бочку, не взрывая её.",13,1,27;
        ray(0.,0,Trolley,0.90)),
    gun!("ПОЛУТЕНЬ","Луч ждёт, потеряв прямую видимость от стрелка.",18,0,27;
        ray(0.,0,Shadow,1.02)),
    gun!("ФАРА","Один раз отодвигает срабатывание предупреждающего контура.",24,0,32;
        ray(0.,0,Beacon,0.98)),
    gun!("ПОВОДЫРЬ","Цепляется к врагу. Заряд срабатывает, если он сдвинется.",29,1,31;
        ray(0.,0,Leash,0.94)),
    gun!("РАСПОР","Только у укрытия: два параллельных луча с разнесённых точек.",34,1,30;
        ray(0.,0,Braced,0.92),ray(0.,0,Braced,0.92)),
    gun!("СНОС","Сворачивает один раз рядом со встречной вражеской пулей.",38,0,26;
        ray(0.,0,Crosswind,0.95)),
    gun!("ТРОЙНИК","Живой вентиль перенаправляет луч к видимой цели под углом.",42,0,36;
        ray(0.,0,Wye,0.90)),
    gun!("ОБЕРТОН","Переносит имеющуюся метку с цели на одного видимого соседа.",10,0,25;
        ray(0.,0,Overtone,0.98)),
    gun!("КОНТРГОЛОС","Один выстрел повторяет направление действительно сработавшего заклинания.",14,0,28;
        ray(0.,0,Countervoice,1.00)),
    gun!("ДАЛЬНИЙ ЗОВ","Видимый вентилятор запускается от попадания.",19,1,29;
        ray(0.,0,VentCall,0.91)),
    gun!("ВТОРОЙ ТАКТ","Отойди и нажми в окно: луч стартует с прежней позиции.",24,0,25;
        ray(0.,0,Beat,0.98)),
    gun!("ЗАТУХАНИЕ","На миг задерживает встречную пулю, не уничтожая её.",28,1,29;
        ray(0.,0,Dampen,0.92)),
    gun!("ДИРИЖЁР","Уводит настоящий замах обычного врага в сторону.",33,0,32;
        ray(0.,0,Conductor,1.01)),
    gun!("РАЗМЫКАТЕЛЬ","Обрывает взвод бочки или клапана. Устройство выводится из строя.",37,1,32;
        ray(0.,0,Disarm,0.95)),
    gun!("УНИСОН","При пересечении один свой луч меняет маршрут, второй гаснет.",41,0,31;
        ray(0.,0,Unison,1.03)),
    gun!("ИЗОЛЯТОР","На активной опасности ставит малое укрытие только от неё.",10,0,35;
        ray(0.,0,Insulate,0.93)),
    gun!("ОТВЕТЧИК","Один летящий заряд поворачивает назад, если ты реально потерял здоровье.",14,0,28;
        ray(0.,0,Retort,0.90)),
    gun!("ШУНТ","Ставит метку: пересечь её рывком — выпустить сохранённый заряд.",19,0,30;
        ray(0.,0,Shunt,0.95)),
    gun!("ПЕРЕУЧЁТ","Ставит метку без урона ценой досрочного восстановления врага.",23,0,26;
        ray(0.,0,RecoveryMark,0.99)),
    gun!("ЩИТОНОС","Обычный враг несёт щит до первого вражеского снаряда.",28,0,30;
        ray(0.,0,ScreenBearer,0.96)),
    gun!("СТРУГ","Работающий вентилятор направляет заряд вдоль потока.",32,0,31;
        ray(0.,0,FanLane,0.94)),
    gun!("ЧЕРЕЗ ОДНОГО","Не бьёт первого встреченного врага. Вторая цель получает обычный удар.",37,0,25;
        ray(0.,0,SkipLead,1.01)),
    gun!("ОТПУСК","Удержи ровный заряд, отпусти в окне. Прицел фиксируется в начале.",42,0,26;
        ray(0.,0,ReleaseShot,1.00)),
    gun!("СТУПИЦА","Нажми огонь в рывке. Заряд выходит в конце рывка по прежнему прицелу.",12,0,30;
        ray(0.,0,Hub,1.02)),
    gun!("ОТСТУПНОЕ","Отдаёт твой оставшийся щит, чтобы принять пулю у отмеченного врага.",16,0,30;
        ray(0.,0,GuardOffer,0.96)),
    gun!("ГАРМОНИКА","После удачной синергии следующий луч выходит с позиции её живой видимой цели.",20,0,31;
        ray(0.,0,PairNode,0.99)),
    gun!("ЧУЖОЙ ФИТИЛЬ","Переносит остаток взвода в ближайший видимый незаведённый аналог.",21,0,28;
        ray(0.,0,FuseLoan,0.92)),
    gun!("ДОЛОТО","Ключ на бронированном замахе: другая прямая пуля разово пройдёт защиту.",26,0,29;
        ray(0.,0,BreachKey,0.96)),
    gun!("ШТОРКА","Ставит экран; первую встречную пулю поглощает без разбора стороны.",34,0,32;
        ray(0.,0,Curtain,0.95)),
    gun!("ПРИВЯЗЬ","Отмечает свободного врага: цель идёт к месту выстрела, пока видит путь.",38,0,31;
        ray(0.,0,Lure,0.96)),
    gun!("УСТУП","У стены сворачивает к твоей стороне, если ты успел сместиться.",42,0,30;
        ray(0.,0,SideNotch,0.94)),
    gun!("ДОМКРАТ","Сдвигает холодную бочку на свободное место вместо взвода.",15,0,29;
        ray(0.,0,Mover,0.98)),
    gun!("ГРОМООТВОД","Соединяется с заведённым устройством, даёт один луч при его реальном срабатывании.",18,0,31;
        ray(0.,0,FuseWire,0.96)),
    gun!("РУЛЕВОЙ","Пока луч летит, направляй его вручную. Второй луч одновременно не выпускается.",22,0,29;
        ray(0.,0,Pilot,0.74)),
    gun!("ДВУХХОДКА","Перекладывает оставшееся восстановление на другого свободного врага.",26,0,31;
        ray(0.,0,RecoveryTrade,0.98)),
    gun!("УПОР","Контакт с настоящей стеной сдвигает тебя назад, если туда можно шагнуть.",30,0,35;
        ray(0.,0,RecoilStep,0.91)),
    gun!("ПОДХВАТ","Подхватывает курс настоящего рывка врага и пропускает самого бегущего.",32,0,29;
        ray(0.,0,LungeHarness,0.98)),
    gun!("ВОЗВРАТНЫЙ КЛЮЧ","Сходи за выбитым ключом: он сокращает уже идущую перезарядку.",35,0,69;
        ray(0.,0,CarryBack,0.90)),
    gun!("СБОРОЧНИК","Разбирает твою действующую шторку. Взамен возвращает часть выносливости.",42,1,30;
        ray(0.,0,CurtainSalvage,0.95)),
    gun!("АНКЕР","Крепится к стене. Нажми ещё раз: 20 выносливости за короткую тягу без неуязвимости.",17,0,34;
        ray(0.,0,TetherAnchor,1.01)),
    gun!("ПРОСЛУШКА","Во встречном заряде находит точку его исходного выстрела, сам заряд не гасит.",20,1,29;
        ray(0.,0,Listen,0.93)),
    gun!("РЕЛЕ СРОКА","При встрече отдаёт срок полёта своей обычной пуле, не меняя курс.",23,0,31;
        ray(0.,0,LifeRelay,0.88)),
    gun!("РАННИЙ СПУСК","При переключении на него выпускает один уже заведённый отложенный луч раньше.",26,1,26;
        ray(0.,0,EarlyDraw,1.02)),
    gun!("ИСКРОПРЯД","Пока искра видна, настоящее прицельное заклинание забирает её ради восстановления.",30,0,30;
        ray(0.,0,SpellDebt,0.82)),
    gun!("УПРЕЖДЕНИЕ","Берёт курс перед видимой движущейся целью, дальше летит прямо.",33,0,27;
        ray(0.,0,LeadLine,1.00)),
    gun!("ХОДОВОЙ ЛУЧ","Уходит вбок от прицела по твоему фактическому сдвигу при выстреле.",39,2,31;
        ray(0.,0,DriftFire,0.97)),
    gun!("КОНУСНИК","Сужает будущий взрыв горящей бочки до конуса в сторону выстрела.",43,0,33;
        ray(0.,0,BarrelCone,0.93)),
    gun!("РАСПОРКА","Проведи заряд в просвете между двумя врагами: разводит их в стороны без урона.",12,0,32;
        ray(0.,0,SplayGap,1.00)),
    gun!("ПЛИТА ОТВОДА","Сдвигает предупреждение об обвале (сложность 4+). Отсчёт не меняется.",18,0,31;
        ray(0.,0,WarningShift,0.97)),
    gun!("УКАЗАТЕЛЬ","Двигает уже действующую метку Привязи. Остаток её времени не растёт.",22,1,26;
        ray(0.,0,LureUpdate,0.94)),
    gun!("ПОДУШКА","Поставь упор на стене. Ударься о него в рывке, прицелься вдоль стены для скольжения.",26,0,31;
        ray(0.,0,DashPad,0.96)),
    gun!("КВИТАНЦИЯ","Забирает один пойманный Амортизатором снаряд из его ответа. Стреляет только с этим долгом.",30,0,29;
        ray(0.,0,ParryLoad,1.00)),
    gun!("ОТМОТКА","Один раз возвращает вражескую пулю назад по уже пройденному пути. Курс прежний.",34,0,30;
        ray(0.,0,RewindBolt,0.95)),
    gun!("ПОВОРОТНЫЙ ЗАТВОР","Удерживает искру: через миг задай новый курс под прямым углом, иначе погаснет.",37,0,29;
        ray(0.,0,TurnCock,0.93)),
    gun!("ПЕРЕВЕРБОВКА","Во встречной пуле меняет только сторону. Стоит 16 выносливости, курс неизменен.",42,1,36;
        ray(0.,0,ConvertBolt,0.93)),
    gun!("ЛИФТ","Отметь уже работающий вентилятор; подойди, нажми взаимодействие и вверх или вниз.",14,0,30;
        ray(0.,0,VentLift,0.97)),
    gun!("КАТУЧИЙ УПОР","Пускает низкий каток. Он толкает встречных и останавливается о стену.",18,0,35;
        ray(0.,0,RollingCart,0.90)),
    gun!("ОБРАТНЫЕ СЛЕДЫ","Заряд повторяет твои последние реальные шаги назад, потом летит по исходному прицелу.",23,0,31;
        ray(0.,0,BootTrace,0.96)),
    gun!("ПОЛУОСЬ","Если одна из двух ветвей упрётся в стену, вторая отклонится в открытую сторону.",27,0,36;
        ray(-0.27,0,SiblingLeft,0.99),ray(0.27,0,SiblingRight,0.99)),
    gun!("ВКЛАДЫШ","После переключения берёт отражение или метку с прежней пушки на один свой залп.",30,1,32;
        ray(0.,0,BorrowLining,0.98)),
    gun!("ДВЕ РЕЙКИ","Постой, чтобы выстрелить из двух разнесённых параллельных точек.",33,0,31;
        ray(0.,0,ParallelRail,1.0)),
    gun!("ПРОТИВОХОД","Заряд движется лишь пока ты отходишь против его направления.",39,0,29;
        ray(0.,0,BackDrive,1.02)),
    gun!("ТИСКИ","Встреть две разные вражеские траектории: вторая раскрывает заряд на два луча.",43,0,37;
        ray(0.,0,EnemyPincers,0.97)),
    gun!("СХОД","Две безопасные створки должны сойтись. Стрела выйдет, только если доберутся обе.",15,0,30;
        ray(-0.30,0,ScissorPort,0.98),ray(0.30,0,ScissorStar,0.98)),
    gun!("ДУГОВАЯ ЛЕНТА","Лента идёт вперёд, затем одним движением метёт по дуге вправо.",19,0,29;
        ray(0.,0,RibbonArc,1.00)),
    gun!("УГОЛЬНИК","Диагональный выстрел делится строго на горизонталь и вертикаль. Прямой остаётся одним.",23,0,28;
        ray(0.,0,AxisPair,1.00)),
    gun!("ЗЕРКАЛЬНЫЙ ШОВ","Удар о стену выпускает живой луч с зеркальной стороны, если та открыта.",28,0,33;
        ray(-0.38,0,MirrorSeam,0.97)),
    gun!("ТРЕУГОЛЬНИК","Три разные живые цели оставляют узлы. Замкнувшийся контур один раз уводит вражескую пулю.",31,0,23;
        ray(0.,0,TriangleNail,1.00)),
    gun!("ВОРОНКА","Тратит метку первой цели, чтобы живой заряд свернул к ближайшему немеченому врагу.",35,0,27;
        ray(0.,0,MarkedDetour,0.99)),
    gun!("ПОДХВАТ НА ХОДУ","Догони медленный заряд и задай ему другое направление вручную. Только один поворот.",39,0,32;
        ray(0.,0,CatchFlight,0.69)),
    gun!("МЕТЕОЗОНД","В действующем паре (сложность 7+) крадёт часть его времени и выпускает два боковых луча.",43,0,35;
        ray(0.,0,SteamSample,0.96)),
    gun!("ПЛАСТИНА","В полёте поворачивается ребром и плашмя. Широкий удар задевает сбоку, но цепляет стены.",12,0,31;
        ray(0.,0,BroadPlate,0.99)),
    gun!("РАСТУЩЕЕ ЗЕРНО","Ядро физически растёт: достаёт дальше от оси, хуже проходит узкие места.",17,0,34;
        ray(0.,0,GrowingKernel,0.95)),
    gun!("ПАЗОВЫЙ КЛЮЧ","Два касания стен разных направлений открывают боковые осколки.",21,0,32;
        ray(0.,0,CornerKey,1.00)),
    gun!("СУХОХОД","Перед предупреждением об обвале или паре сам сворачивает в безопасную сторону.",23,0,29;
        ray(0.,0,WarningVeer,0.96)),
    gun!("ПОДСТАВНОЙ ОГОНЬ","Фонарь отвлекает одного обычного стрелка в момент его настоящего замаха.",27,0,35;
        ray(0.,0,DecoyLamp,0.94)),
    gun!("ПАМЯТЬ ЩИТА","Если щит героя действительно отбил пулю, следующий выстрел идёт назад по её курсу.",32,0,30;
        ray(0.,0,GuardMemory,1.00)),
    gun!("СТРЕЛКА КАТКА","Встречный удар сбоку поворачивает уже движущийся твой каток. Ход не продлевается.",38,1,28;
        ray(0.,0,CartJunction,0.99)),
    gun!("ОБРАТНАЯ РОЗЕТКА","Поставь розетку и зайди с другой стороны: второй встречный луч раскрывается веером.",43,0,34;
        ray(0.,0,ReversalRelay,0.92)),
    gun!("СТОП-КАДР","Удержание паркует уже летящий заряд. Отпусти огонь, чтобы он продолжил путь.",13,0,32;
        ray(0.,0,FreezeFrame,0.98)),
    gun!("КОЛЬЦО СТОРОН","Два попадания по живой цели с противоположных сторон: кольцо повернёт одну твою пулю.",17,0,24;
        ray(0.,0,OppositeSeal,0.98)),
    gun!("ХОЛОДНЫЙ ОТКУП","Снимает действующую заморозку с обычного врага ради одного ледяного перехвата.",24,0,31;
        ray(0.,0,ThawShard,0.97)),
    gun!("ЯКОРНЫЙ ТОРМОЗ","Положи тормоз; пройди через него настоящим рывком, чтобы обрезать рывок.",28,0,32;
        ray(0.,0,DashBrake,0.94)),
    gun!("ВТОРОЙ КЛАПАН","Связывает клапан и соседнее предупреждение. При реальном сбросе зона сместится к клапану.",32,0,34;
        ray(0.,0,ValveBraid,0.92)),
    gun!("ЧЕКАНКА","Переносит один действительно привитый донорский узор с дула на точку первого попадания.",36,0,36;
        ray(0.,0,RecipePunch,1.01)),
    gun!("ЛИНЗА ШКОЛЫ","Настоящее заклинание из книги меняет траекторию одного следующего выстрела по своей школе.",39,0,33;
        ray(0.,0,SchoolLens,0.98)),
    gun!("СДВОЕННЫЙ ПРИВОД","Когда выносливости меньше 35, выпускает две разнесённые по времени параллели.",43,0,31;
        ray(0.,0,FatigueRails,0.98)),
    gun!("КУРЬЕР УГЛЯ","Тратит настоящее горение одного врага. Уцелевшая искра вручает остаток следующему.",13,0,30;
        ray(0.,0,CoalCarrier,0.98)),
    gun!("ОТМЕТ ИСКРЫ","После того как артефакт очистил пули рывком, следующий заряд бьёт поперёк его следа.",26,0,35;
        ray(0.,0,SweepReply,1.00)),
    gun!("БОКОВОЕ ЭХО","Переносит подлинное эхо артефакта туда, где сменил оружие, если успел отойти.",28,1,30;
        ray(0.,0,FlankEcho,0.99)),
    gun!("РАМКА ПЕРИМЕТРА","По наружному краю идёт до следующего настоящего угла, затем поворачивает в зал.",31,0,33;
        ray(0.,0,PerimeterArmed,1.04)),
    gun!("АВАРИЙНАЯ ЩЕЛЬ","Между двумя реальными стенами ставит решётку, отменяющую один шаг обычного врага.",34,0,31;
        ray(0.,0,ChokeGate,0.97)),
    gun!("ЛОВЕЦ КРОМКИ","Метит живую вражескую пулю; если она сама ударится о стену, на месте останется заряд бодрости.",37,0,30;
        ray(0.,0,ThreatHunter,0.95)),
    gun!("ЗАДНИЙ ПОДХВАТ","Зайди с тыла во время замаха во второй фазе босса: заряд разойдётся у него перед носом.",42,0,31;
        ray(0.,0,RearBoss,0.98)),
    gun!("ГОТОВОСТЬ","При настоящем окончании перезарядки ещё летящий заряд один раз повернёт по ручному прицелу.",43,0,35;
        ray(0.,0,ReloadTurn,0.68)),
    gun!("ШАХТНАЯ ЛИНЗА","Четыре района шахты меняют рисунок залпа: повтор, веер, ступени, возврат.",13,0,31;
        ray(0.,0,DistrictLens,0.98)),
    gun!("ГРЕБЕНЬ ЛИНИИ","Прочёсывает прямую полосу короткими шагами. Цели за препятствием не задевает.",17,0,31;
        ray(0.,0,LineRake,1.00)),
    gun!("ПУСТОЕ ДУЛО","Заряд не ранит никого в первых 31 шагах пути от дула, дальше действует обычно.",22,0,28;
        ray(0.,0,DeadZone,1.03)),
    gun!("РАМКА ЩЕЛИ","Удар идёт двумя боковыми кромками с пустой серединой. Стена может обрезать одну кромку.",28,0,33;
        ray(0.,0,HollowFrame,0.92)),
    gun!("ПУСТОЙ КРУГ","Короткий бросок оставляет расходящуюся окружность. В самом центре урона нет.",32,0,32;
        ray(0.,0,HollowRing,0.96)),
    gun!("ОТСКОК ОТ ТЕЛА","После первого реального попадания возвращается назад, не бьёт ту же цель второй раз.",36,0,30;
        ray(0.,0,BodyRebound,1.02)),
    gun!("ВИДИМЫЙ УГОЛ","Захваченную видимую цель берет через безопасный угол стены, если такой путь есть.",40,0,29;
        ray(0.,0,CornerGuide,0.98)),
    gun!("ЦЕНТРАЛЬНАЯ КАСАТЕЛЬНАЯ","При подходе к открытому центру зала один раз переводит заряд на касательную.",43,0,30;
        ray(0.,0,CenterTurn,0.98)),
    gun!("ТРИ ТАКТА","Последовательно выдаёт пробивной луч, отражённую пару, затем импульс с задержанной пулей.",13,0,30;
        ray(0.,0,CycleTriplet,1.00)),
    gun!("ШАГОВЫЙ ПЕРЕВОД","Перейди через видимый след ещё летящего заряда. Тот же заряд один раз повернёт по направлению твоего шага.",16,0,30;
        ray(0.,0,StrideSwitch,1.00)),
    gun!("ВЫХОДНАЯ ВОСЬМЁРКА","Заряд проходит две пересекающиеся петли: дальнюю и ближнюю. Если путь открыт, из узла выходит прямо.",22,0,35;
        ray(0.,0,FigureEightExit,0.95)),
    gun!("СЛЕД В ЖЕЛОБЕ","Сам передний маяк безвреден. Задевает только короткий хвост по пройденному маршруту.",28,0,33;
        ray(0.,0,TrailingWake,0.96)),
    gun!("ПОВОРОТНЫЙ ВЕЕР","Прямой заряд не бьёт цель, а раскрывается веером по ручному прицелу в момент касания.",31,0,32;
        ray(0.,0,ImpactFan,0.98)),
    gun!("ПОПЕРЕЧНЫЙ ПОТОК","Один раз сворачивает к живой цели, фактически пересекшей путь впереди, не коснувшись заряда.",36,0,31;
        ray(0.,0,CrossCurrent,1.00)),
    gun!("ДОРОЖНЫЙ ОБМЕН","При близкой встрече обменивает скорости с обычным лучом другого корпуса. Направления прежние.",40,1,33;
        ray(0.,0,SpeedSwap,0.72)),
    gun!("ВИДИМЫЙ РИКОШЕТ","Может рикошетить, но ранит только там, где ты действительно видишь сам заряд.",43,0,34;
        ray(0.,0,SightOnly,0.98)),
    gun!("МЕДНЫЙ КРЕСТ","Стреляй на ходу поперёк шага: второе короткое дуло стреляет по направлению движения.",12,0,30;
        ray(0.,0,CopperCross,1.00)),
    gun!("ЛИНЗА СКОЛА","Слегка тянется к ближайшей раненой видимой цели внутри выбранного тобой сектора.",17,0,32;
        ray(0.,0,TriageLens,1.00)),
    gun!("ВОЗВРАТНЫЙ ШТИФТ","Упрись в реальное укрытие, затем вернись к месту выстрела: штифт даст две короткие обратные спицы.",22,0,108;
        ray(0.,0,RoofPin,1.00)),
    gun!("СКЛАДНОЙ ШАРНИР","Проводит цельный зигзаг: середина маршрута идёт строго поперёк, затем снова прямо.",28,0,36;
        ray(0.,0,FoldJoint,1.00)),
    gun!("ПРОСВЕТ ЗАТВОРА","Чередует открытый и закрытый режим удара на лету. Закрытый просвет проходит мимо тел.",33,0,32;
        ray(0.,0,LandingGate,1.00)),
    gun!("КОЛЕСО ПАУЗ","Дважды задерживает заряд прямо в его физическом следе. Задевает только во время стоянок.",36,0,35;
        ray(0.,0,PagingWheel,1.00)),
    gun!("ДВОЙНАЯ ЖИЛА","Первое тело не получает урона: удар превращается в два независимых параллельных пути по обеим его сторонам.",39,0,32;
        ray(0.,0,SplitVein,1.00)),
    gun!("СКОС СТРУИ","На восьмом такте делает резкий диагональный переход к центру комнаты; не проходит сквозь стену.",44,0,33;
        ray(0.,0,SlipstreamCut,1.00)),
    gun!("СДВОЕННАЯ СКОБА","Обе боковые лапки должны одновременно найти разные цели. Одна лапка и середина безвредны.",14,0,30;
        ray(0.,0,PairedStaple,1.00)),
    gun!("ПОСЛЕДНИЙ СТЫК","Только если первый удар добивает противника, из места контакта выходит один короткий прямой заряд.",19,0,30;
        ray(0.,0,LethalSplice,1.00)),
    gun!("РЁБРА ТОННЕЛЯ","Две близкие стенки и свободный центр превращают залп в три коротких прохода через щель.",24,0,34;
        ray(0.,0,TunnelRibs,1.00)),
    gun!("ОБХОДНОЙ ДУПЛЕКС","Если центр закрыт, а две боковые линии честно свободны, стреляет по ним вместо центрального пути.",28,0,32;
        ray(0.,0,CoverDuplex,1.00)),
    gun!("ВЫРАВНИВАТЕЛЬ","Косой заряд выравнивается по ближайшей оси, при равной диагонали выбирает ось ближе к центру.",31,0,32;
        ray(0.,0,SnapRail,1.00)),
    gun!("ЗЕРКАЛЬНЫЙ ОТВОД","Твоё реальное поперечное движение зеркально отводит ещё летящий заряд в пределах узкого коридора.",37,0,34;
        ray(0.,0,CounterWeight,1.00)),
    gun!("ЛОВУШКА ЗАМАХА","Кладёт датчик; выстрелит разок лишь после завершения замеченного замаха той же видимой цели.",41,0,85;
        ray(0.,0,TellTrap,1.00)),
    gun!("ЗАСОВ ВОССТАНОВЛЕНИЯ","Пролетает мимо тел, пока противник не закончит удар и не окажется в настоящем восстановлении.",44,0,33;
        ray(0.,0,RecoveryLatch,1.00)),
    crate::ranged_aux_catalog::AUX[0],
    crate::ranged_aux_catalog::AUX[1],
    crate::ranged_aux_catalog::AUX[2],
    crate::ranged_aux_catalog::AUX[3],
    crate::ranged_aux_catalog::AUX[4],
    crate::ranged_aux_catalog::AUX[5],
    crate::ranged_aux_catalog::AUX[6],
    crate::ranged_aux_catalog::AUX[7],
    crate::ranged_aux_catalog::AUX[8],
    crate::ranged_aux_catalog::AUX[9],
    crate::ranged_aux_catalog::AUX[10],
    crate::ranged_aux_catalog::AUX[11],
    crate::ranged_aux_catalog::AUX[12],
    crate::ranged_aux_catalog::AUX[13],
    crate::ranged_aux_catalog::AUX[14],
    crate::ranged_aux_catalog::AUX[15],
    crate::ranged_aux_catalog::AUX[16],
    crate::ranged_aux_catalog::AUX[17],
    crate::ranged_aux_catalog::AUX[18],
    crate::ranged_aux_catalog::AUX[19],
    crate::ranged_aux_catalog::AUX[20],
    crate::ranged_aux_catalog::AUX[21],
    crate::ranged_aux_catalog::AUX[22],
    crate::ranged_aux_catalog::AUX[23],
    crate::ranged_spell_conduit::CATALOG[0],
    crate::ranged_spell_conduit::CATALOG[1],
    crate::ranged_spell_conduit::CATALOG[2],
    crate::ranged_spell_conduit::CATALOG[3],
    crate::ranged_signal_catalog::CATALOG[0],
    crate::ranged_signal_catalog::CATALOG[1],
    crate::ranged_signal_catalog::CATALOG[2],
    crate::ranged_signal_catalog::CATALOG[3],
    crate::ranged_signal_catalog::CATALOG[4],
    crate::ranged_signal_catalog::CATALOG[5],
    crate::ranged_signal_catalog::CATALOG[6],
    crate::ranged_signal_catalog::CATALOG[7],
    gun!("АБАЖУР","В свете уже стоящего фонаря заряд отражается от кромки света; без фонаря летит прямо.",16,2,24;
        ray(0.,0,StormLamp,0.95)),
    gun!("КАПЕЛЬ","После выпуска пара у использованного вентиля остаётся лужа. Заряд проходит её змейкой.",19,0,21;
        ray(0.,0,StormDrip,1.02)),
    gun!("ШИНА","Живая электрополоса на миг ведёт заряд вдоль кромки и отпускает в прежнюю сторону.",23,1,27;
        ray(0.,0,StormRail,1.04)),
    gun!("ПАРОРЕЗ","Край настоящего облака пара срезает траекторию вбок, не расходуя пар.",27,0,28;
        ray(0.,0,StormSteam,0.96)),
    gun!("ВОДОВОРОТ","Край действующей тяги втягивает заряд в короткую дугу вокруг центра.",31,2,31;
        ray(0.,0,StormOrbit,1.10)),
    gun!("КРЕЙЦЕР","Две реальные стенки короткого просвета выравнивают полёт вдоль коридора без пробоя.",35,0,22;
        ray(0.,0,StormSpan,1.13)),
    gun!("ОСЫПЬ","У самого края предупреждения заряд ждёт, когда осыпь стихнет, и летит дальше.",39,1,34;
        ray(0.,0,StormWait,0.94)),
    gun!("КАРНИЗ","У закрытых верхних ворот заряд описывает дугу обратно в открытую камеру.",43,2,30;
        ray(0.,0,StormGate,0.94)),
    crate::ranged_conduit_next::CATALOG[0],
    crate::ranged_conduit_next::CATALOG[1],
    crate::ranged_conduit_next::CATALOG[2],
    crate::ranged_conduit_next::CATALOG[3],
    crate::ranged_conduit_next::CATALOG[4],
    crate::ranged_conduit_next::CATALOG[5],
    crate::ranged_conduit_next::CATALOG[6],
    crate::ranged_conduit_next::CATALOG[7],
    crate::ranged_aux_catalog::AUX[24],
    crate::ranged_aux_catalog::AUX[25],
    crate::ranged_aux_catalog::AUX[26],
    crate::ranged_aux_catalog::AUX[27],
    crate::ranged_aux_catalog::AUX[28],
    crate::ranged_aux_catalog::AUX[29],
    crate::ranged_aux_catalog::AUX[30],
    crate::ranged_aux_catalog::AUX[31],
    crate::ranged_tech_rack::CATALOG[0],
    crate::ranged_tech_rack::CATALOG[1],
    crate::ranged_tech_rack::CATALOG[2],
    crate::ranged_tech_rack::CATALOG[3],
    crate::ranged_tech_rack::CATALOG[4],
    crate::ranged_tech_rack::CATALOG[5],
    crate::ranged_tech_rack::CATALOG[6],
    crate::ranged_tech_rack::CATALOG[7],
    crate::ranged_threadwork_catalog::CATALOG[0],
    crate::ranged_threadwork_catalog::CATALOG[1],
    crate::ranged_threadwork_catalog::CATALOG[2],
    crate::ranged_threadwork_catalog::CATALOG[3],
    crate::ranged_threadwork_catalog::CATALOG[4],
    crate::ranged_threadwork_catalog::CATALOG[5],
    crate::ranged_threadwork_catalog::CATALOG[6],
    crate::ranged_threadwork_catalog::CATALOG[7],
    crate::ranged_aux_catalog::AUX[32],
    crate::ranged_aux_catalog::AUX[33],
    crate::ranged_aux_catalog::AUX[34],
    crate::ranged_aux_catalog::AUX[35],
    crate::ranged_aux_catalog::AUX[36],
    crate::ranged_aux_catalog::AUX[37],
    crate::ranged_aux_catalog::AUX[38],
    crate::ranged_aux_catalog::AUX[39],
    gun!("БАКЕН","Заряд поворачивает к входу, если изначально направлен туда и ему виден весь путь; гаснет, дойдя до входа.",18,0,25;
        ray(0.,0,RescueBeacon,1.0)),
    gun!("ШЛЮЗ","Удерживайте огонь и ровное направление: после трёх тактов чистой линии вылетит один быстрый заряд. Нужен новый нажим.",22,1,22;
        ray(0.,0,RescueInterlock,1.25)),
    gun!("МЕРНИК","Первая пуля гаснет вблизи. Подтверждённое попадание из неё даёт следующий дальний выстрел; дальний не пополняет запас.",29,0,17;
        ray(0.,0,RescueSurvey,1.12)),
    gun!("ДИСТАНЦИЯ","Бьёт только с расстояния 24–58 от героя до цели. Пропускает одного ближнего малого врага, но не стену.",35,0,21;
        ray(0.,0,RescueSpacing,1.09)),
    crate::ranged_guardrails::CATALOG[0],
    crate::ranged_guardrails::CATALOG[1],
    crate::ranged_guardrails::CATALOG[2],
    crate::ranged_guardrails::CATALOG[3],
    crate::ranged_aux_catalog::AUX[40],
    crate::ranged_aux_catalog::AUX[41],
    crate::ranged_aux_catalog::AUX[42],
    crate::ranged_aux_catalog::AUX[43],
    crate::ranged_aux_catalog::AUX[44],
    crate::ranged_aux_catalog::AUX[45],
    crate::ranged_aux_catalog::AUX[46],
    crate::ranged_aux_catalog::AUX[47],
    crate::ranged_clearance_catalog::CATALOG[0],
    crate::ranged_clearance_catalog::CATALOG[1],
    crate::ranged_clearance_catalog::CATALOG[2],
    crate::ranged_clearance_catalog::CATALOG[3],
    crate::ranged_clearance_catalog::CATALOG[4],
    crate::ranged_clearance_catalog::CATALOG[5],
    crate::ranged_foundry_primer::CATALOG[0],
    crate::ranged_foundry_primer::CATALOG[1],
    crate::ranged_foundry_primer::CATALOG[2],
    crate::ranged_foundry_primer::CATALOG[3],
    crate::ranged_aux_catalog::AUX[48],
    crate::ranged_aux_catalog::AUX[49],
    crate::ranged_aux_catalog::AUX[50],
    crate::ranged_aux_catalog::AUX[51],
    crate::ranged_aux_catalog::AUX[52],
    crate::ranged_aux_catalog::AUX[53],
    crate::ranged_apprentice::CATALOG[0],
    crate::ranged_apprentice::CATALOG[1],
    crate::ranged_apprentice::CATALOG[2],
    crate::ranged_apprentice::CATALOG[3],
    crate::ranged_apprentice::CATALOG[4],
    crate::ranged_apprentice::CATALOG[5],
    crate::ranged_treadwork_catalog::CATALOG[0],
    crate::ranged_treadwork_catalog::CATALOG[1],
    crate::ranged_treadwork_catalog::CATALOG[2],
    crate::ranged_treadwork_catalog::CATALOG[3],
    crate::ranged_treadwork_catalog::CATALOG[4],
    crate::ranged_treadwork_catalog::CATALOG[5],
];
pub const SIGNAL_FIRST: usize = crate::ranged_signal_catalog::first(&GUNS);
pub const TREADWORK_FIRST: usize = crate::ranged_treadwork_catalog::first(&GUNS);
pub const THREADWORK_FIRST: usize = crate::ranged_threadwork_catalog::first(&GUNS);
pub const CLEARANCE_FIRST: usize = crate::ranged_clearance_catalog::first(&GUNS);

/// Weapon choice after the unchanged case category has already rolled.
/// The eligible pool must be in ascending catalogue order. Preserve all
/// pre-38 seed identities and only fix pools that actually lose entire
/// residue classes by using the category roll as the item roll.
pub fn case_gun_from_roll(pool: &[GunId], rng: u64) -> Option<GunId> {
    const CATEGORY_CYCLE: usize = 100;
    const MAX_GUN_CATEGORY_REMAINDER: usize = 42;
    const FIRST_EXPANSION_GUN: GunId = 38;
    let len = pool.len();
    if len == 0 {return None;}
    let old = pool[(rng as usize) % len];
    if old < FIRST_EXPANSION_GUN {return Some(old);}
    let (mut a,mut b)=(CATEGORY_CYCLE,len);
    while b!=0 {(a,b)=(b,a%b);}
    if a <= MAX_GUN_CATEGORY_REMAINDER {return Some(old);}
    let unlocked_new = &pool[pool.partition_point(|&id| id < FIRST_EXPANSION_GUN)..];
    // Moving by one LCM block preserves both category and old item index.
    // Its independent quotient can therefore cover the entire expansion
    // slice without changing an earlier model or any category roll.
    let joint_cycle = (len/a) as u64 * CATEGORY_CYCLE as u64;
    let ticket = rng / joint_cycle;
    Some(unlocked_new[(ticket % unlocked_new.len() as u64) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn pathological_case_pool_recovers_all_expansion_slots_and_preserves_legacy() {
        use std::collections::BTreeSet;
        for len in [50,100,150,200,250,300] {
            let pool:Vec<GunId>=(3..3+len as u16).collect();
            let mut seen=BTreeSet::new();
            for q in 0..len*6 {
                for r in 1..=42 {
                    let rng=(100*q+r) as u64;
                    let old=pool[(rng as usize)%len];
                    let now=case_gun_from_roll(&pool,rng).unwrap();
                    if old<38 {assert_eq!(old,now);}
                    else {assert!(now>=38);}
                    seen.insert(now);
                }
            }
            assert!(pool.iter().filter(|&&id|id>=38).all(|id|seen.contains(id)),"pool {len}");
        }
    }

    #[test]
    fn healthy_case_pools_preserve_seeded_selection_including_high_ids() {
        for len in [14,97,112,193,307] {
            let pool:Vec<GunId>=(3..3+len as u16).collect();
            for rng in [1u64,35,42,100_040,18293_001_041,98653742_500_024] {
                assert_eq!(case_gun_from_roll(&pool,rng),Some(pool[(rng as usize)%len]));
            }
        }
        assert_eq!(case_gun_from_roll(&[],1),None);
    }

    #[test]
    fn directly_seeded_case_at_a_constrained_depth_can_award_previously_missing_high_ids() {
        use crate::delve::Run;
        let mut run=Run::new();
        let mut witnessed=None;
        for room in 3..47 {
            let pool:Vec<GunId>=GUNS.iter().enumerate().filter_map(|(i,g)|
                (i>=3&&g.unlock<=room+4).then_some(i as GunId)).collect();
            if pool.len()<50 || pool.len()%50!=0 {continue;}
            let g=if pool.len()%100==0 {100} else {50};
            for seed in 1..=4096 {
                run.resume_seeded(room,0,1,seed);
                let (category,rng)=run.chest_roll();
                if category!=1||!run.has_case(){continue;}
                let id=case_gun_from_roll(&pool,rng).unwrap();
                let index=pool.binary_search(&id).unwrap();
                if id>u8::MAX as GunId && !(1..=42).any(|r|r%g==index%g) {
                    witnessed=Some((room+1,seed,id));
                    break;
                }
            }
            if witnessed.is_some(){break;}
        }
        assert!(witnessed.is_some(),"expected an actual natural high-ID case witness in this 310-model catalogue");
        println!("former zero-support gun: {:?}",witnessed.unwrap());
    }

    #[test]
    fn blueprints_have_distinct_mechanical_signatures() {
        let mut names = HashSet::new();
        let mut patterns = HashSet::new();
        for (i, spec) in GUNS.iter().enumerate() {
            assert!(names.insert(spec.name), "duplicate gun name at ID {i}: {}", spec.name);
            // Ignore palette, chassis, labels, speed and angle: each spec still
            // has a different combination of attack motion and firing rhythm.
            let signature = spec
                .pattern
                .iter()
                .map(|r| (r.delay, r.motion))
                .collect::<Vec<_>>();
            assert!(patterns.insert(signature), "duplicate blueprint at {i}");
            assert!(spec.pattern.iter().all(|r| {
                r.angle.abs() <= std::f32::consts::PI
                    && (0.65..=1.35).contains(&r.speed)
                    && r.delay <= 30
            }));
            assert!(spec.chassis < 3);
            let deliberate_queue = spec.pattern.iter().any(|r|r.motion==Motion::AuxQueuedShift);
            assert!(deliberate_queue || spec.cooldown > u16::from(spec.pattern.iter().map(|r| r.delay).max().unwrap()));
            assert!(spec.pattern.len() <= 12);
            assert!(!spec.desc.is_empty());
            if i < 3 {
                assert_eq!(spec.unlock, 0);
                assert_eq!(spec.chassis, i);
            } else if i != LEGACY_GUN_COUNT
                && i != 38
                && i != 46
                && i != 54
                && i != 62
                && i != 70
                && i != 78
                && i != 86
                && i != 94
                && i != 102
                && i != 110
                && i != 118
                && i != 126
                && i != 134
                && i != 142
                && i != 150
                && i != 158
                && i != 166
                && i != 174
                && i != crate::ranged_aux_catalog::FIRST
                && i != crate::ranged_aux_catalog::FIRST_NEXT
                && i != crate::ranged_aux_catalog::FIRST_THIRD
                && i != crate::ranged_spell_conduit::FIRST
                && i != SIGNAL_FIRST
                && i != TREADWORK_FIRST
                && i != THREADWORK_FIRST
                && i != crate::ranged_foundry_primer::FIRST
                && i != CLEARANCE_FIRST
                && i != crate::delve::ranged_stormwork::FIRST
                && i != crate::ranged_conduit_next::FIRST
                && i != crate::ranged_tech_rack::FIRST
                && i != crate::ranged_guardrails::FIRST
                && i != crate::ranged_apprentice::FIRST
                && i != crate::ranged_aux_catalog::FIRST_FOURTH
                && i != crate::ranged_aux_catalog::FIRST_FIFTH
                && i != crate::ranged_aux_catalog::FIRST_SEVENTH
                && i != crate::ranged_aux_catalog::FIRST_SIXTH
                && i != crate::delve::ranged_rescue::FIRST
            {
                assert!(spec.unlock > GUNS[i - 1].unlock,"unlock order at {i}: {}",spec.name);
            }
        }
        assert_eq!(GUNS[LEGACY_GUN_COUNT - 1].unlock, 43);
    }
}

const _: () = assert!(GUNS.len() <= (GunId::MAX as usize) + 1);
