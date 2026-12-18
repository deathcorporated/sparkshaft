// SPDX-License-Identifier: GPL-3.0-only
//! Timing-based mining tools with fixed commitment, reach, and recovery.
use super::*;
#[path = "melee_wave_b.rs"]
mod melee_wave_b;
pub use melee_wave_b::WaveCue;
#[path = "melee_wave_c.rs"]
mod melee_wave_c;
pub use melee_wave_c::WorkshopCue;
#[path = "melee_wave_d.rs"]
mod melee_wave_d;
#[path = "melee_wave_e.rs"]
mod melee_wave_e;
#[path = "melee_wave_f.rs"]
mod melee_wave_f;
#[path = "melee_wave_i.rs"]
mod melee_wave_i;
#[path = "melee_wave_j.rs"]
mod melee_wave_j;
pub use melee_wave_f::FieldView;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum MeleeId {
    RushDrill,
    Damper,
    ChainHook,
    Flywheel,
    Clamp,
    Quencher,
    Ram,
    FanTooth,
    GroundAnchor,
    EaveSpear,
    RetreatStake,
    TwinVice,
    MirrorStamp,
    EchoAnvil,
    CounterLever,
    RatchetLoop,
    FerrulePin,
    BracketJaw,
    CableWinch,
    SootSpreader,
    BaffleRake,
    OrbitCutter,
    BoilerBrake,
    RivetDismantler,
    TallyBlade,
    Tailcomb,
    AxialComb,
    SafetyFork,
    TorqueSling,
    HallmarkCompass,
    DodgeCleaver,
    VentWick,
    MarkFerry,
    GroundPlate,
    SnapTether,
    ShotTurner,
    CorridorGauge,
    CrownShear,
    PortFitter,
    ChainPress,
    TripwireFork,
    RivetDrum,
    FluxVaner,
    ReturnReel,
    FootCounter,
    GuardianMeter,
    ShotLens,
    VoltmeterSeal,
    ManaDynamo,
    GearLedger,
    AfterglowClamp,
    FalseNeedle,
    AftershockProbe,
    DashDynamo,
    PairTribunal,
    KillAbacus,
    WardRoot,
    SwapCam,
    SpringJaw,
    FuseTong,
    VentLoom,
    CoverLatch,
    TwinForging,
    CrownCounter,
    BackstopPiston,
    CrossBrace,
    FinishGauge,
    ColdChisel,
    PropSkates,
    ReversalSpanner,
    CorpseCradle,
    KnockoutSeal,
    ClockLoom,
    EmberWick,
    RelicGasket,
    VentRail,
    LongBell,
    WardScribe,
    PressureRule,
    ScrapFuse,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Windup,
    Active,
    Recovery,
}

#[derive(Clone, Copy, Debug)]
pub struct MeleeSpec {
    pub name: &'static str,
    pub hint: &'static str,
    pub windup: u8,
    pub active: u8,
    pub recovery: u8,
    pub stamina: f32,
    pub inner: f32,
    pub outer: f32,
    /// Minimum cosine between the attack and enemy direction, -1 for a ring.
    pub cone: f32,
}

pub const MELEE: [MeleeSpec; 80] = [
    MeleeSpec {
        name: "РЫВКОВЫЙ БУР",
        hint: "ВВИНЧИВАЕТСЯ ВПЕРЁД. НЕ БЬЁТ СБОКУ.",
        windup: 7,
        active: 6,
        recovery: 15,
        stamina: 18.,
        inner: 2.,
        outer: 30.,
        cone: 0.91,
    },
    MeleeSpec {
        name: "АМОРТИЗАТОР",
        hint: "ЛОВИТ СНАРЯДЫ СПЕРЕДИ И ОТВЕЧАЕТ.",
        windup: 4,
        active: 7,
        recovery: 18,
        stamina: 15.,
        inner: 0.,
        outer: 24.,
        cone: 0.48,
    },
    MeleeSpec {
        name: "ЦЕПНОЙ КРЮК",
        hint: "ТЯНЕТ ОДНУ ЦЕЛЬ. ВПЛОТНУЮ БЕСПОЛЕЗЕН.",
        windup: 10,
        active: 3,
        recovery: 18,
        stamina: 15.,
        inner: 20.,
        outer: 63.,
        cone: 0.96,
    },
    MeleeSpec {
        name: "МАХОВИК",
        hint: "РАСКРУЧИВАЕТСЯ И БЬЁТ ПО КОЛЬЦУ.",
        windup: 17,
        active: 7,
        recovery: 18,
        stamina: 23.,
        inner: 11.,
        outer: 31.,
        cone: -1.,
    },
    MeleeSpec {
        name: "СКОБА",
        hint: "ДВА ЗУБЦА ПО КРАЯМ. СИЛЬНЕЕ ПО МЕТКЕ.",
        windup: 8,
        active: 4,
        recovery: 12,
        stamina: 12.,
        inner: 2.,
        outer: 28.,
        cone: 0.38,
    },
    MeleeSpec {
        name: "ГАСИТЕЛЬ",
        hint: "ПРОСЕКАЕТ ЗАМАХ, НО НЕ ТРОГАЕТ ПУЛИ.",
        windup: 5,
        active: 4,
        recovery: 11,
        stamina: 12.,
        inner: 0.,
        outer: 22.,
        cone: 0.72,
    },
    MeleeSpec {
        name: "ОТБОЙНЫЙ МОЛОТ",
        hint: "УДАР В ЗЕМЛЮ ТОЛКАЕТ ТОЛПУ.",
        windup: 15,
        active: 3,
        recovery: 22,
        stamina: 20.,
        inner: 0.,
        outer: 24.,
        cone: -1.,
    },
    MeleeSpec {
        name: "ВЕЕРНЫЙ ЗУБ",
        hint: "ДВА ВЗМАХА, СНАЧАЛА СЛЕВА, ЗАТЕМ СПРАВА.",
        windup: 8,
        active: 10,
        recovery: 15,
        stamina: 19.,
        inner: 0.,
        outer: 27.,
        cone: 0.6,
    },
    MeleeSpec {
        name: "ЯКОРЬ ШВА",
        hint: "ОТ БЛИЖНЕГО КАМНЯ ИДЁТ БОКОВОЙ РАЗРЯД",
        windup: 12,
        active: 3,
        recovery: 16,
        stamina: 16.,
        inner: 0.,
        outer: 25.,
        cone: -1.,
    },
    MeleeSpec {
        name: "КАРНИЗНАЯ ОГЛОБЛЯ",
        hint: "ДЛИННЫЙ УДАР ТОЛЬКО ВДОЛЬ БЛИЖНЕЙ СТЕНЫ",
        windup: 9,
        active: 3,
        recovery: 17,
        stamina: 14.,
        inner: 9.,
        outer: 45.,
        cone: 0.98,
    },
    MeleeSpec {
        name: "ОТСТУПНОЙ КОЛ",
        hint: "ЗАБЕЙ КОЛ, ОТОЙДИ НАЗАД ДО УДАРА",
        windup: 13,
        active: 3,
        recovery: 18,
        stamina: 16.,
        inner: 0.,
        outer: 23.,
        cone: -1.,
    },
    MeleeSpec {
        name: "ДВОЙНАЯ КЛЕММА",
        hint: "ЛОВИТ ДВЕ ВИДИМЫЕ ЦЕЛИ ПО РАЗНЫЕ СТОРОНЫ",
        windup: 10,
        active: 4,
        recovery: 18,
        stamina: 18.,
        inner: 8.,
        outer: 46.,
        cone: 0.55,
    },
    MeleeSpec {
        name: "ЗЕРКАЛЬНЫЙ ШТАМП",
        hint: "РАЗВОРАЧИВАЕТ ОДИН ВХОДЯЩИЙ СНАРЯД",
        windup: 5,
        active: 9,
        recovery: 17,
        stamina: 17.,
        inner: 8.,
        outer: 30.,
        cone: 0.78,
    },
    MeleeSpec {
        name: "ПОЗДНЯЯ НАКОВАЛЬНЯ",
        hint: "УДАРИТ ПО ПРЕЖНЕЙ ТОЧКЕ, ДАЖЕ ЕСЛИ УЙТИ",
        windup: 10,
        active: 9,
        recovery: 20,
        stamina: 18.,
        inner: 0.,
        outer: 19.,
        cone: -1.,
    },
    MeleeSpec {
        name: "ИЗНАНОЧНЫЙ РЫЧАГ",
        hint: "ЗАЦЕПЛЯЕТ СЗАДИ И СДВИГАЕТ ПО КАСАТЕЛЬНОЙ",
        windup: 8,
        active: 4,
        recovery: 18,
        stamina: 15.,
        inner: 0.,
        outer: 24.,
        cone: 0.61,
    },
    MeleeSpec {
        name: "ХРАПОВАЯ ПЕТЛЯ",
        hint: "ШАГНИ ВБОК И ЗАТЯНИ УДАР В ОБРАТНУЮ СТОРОНУ",
        windup: 14,
        active: 3,
        recovery: 15,
        stamina: 16.,
        inner: 0.,
        outer: 37.,
        cone: 0.9,
    },
    MeleeSpec {
        name: "КЛЕЙМЯЩИЙ ШТИФТ",
        hint: "ЗАЦЕПИ ЦЕЛЬ И УДЕРЖИ ЕЁ ДО ВТОРОГО ТАКТА",
        windup: 7,
        active: 8,
        recovery: 15,
        stamina: 16.0,
        inner: 0.,
        outer: 30.0,
        cone: 0.780,
    },
    MeleeSpec {
        name: "ПРЕРЫВАЮЩИЕ КЛЕЩИ",
        hint: "КЛЕЩИ БЬЮТ ТОЛЬКО ПО ЧУЖОМУ ЗАМАХУ",
        windup: 9,
        active: 3,
        recovery: 18,
        stamina: 16.0,
        inner: 0.,
        outer: 35.0,
        cone: 0.760,
    },
    MeleeSpec {
        name: "ТРОСОВАЯ ЛЕБЁДКА",
        hint: "ТРОС ПОДТЯНЕТ ТЕБЯ К ВИДИМОЙ ЦЕЛИ",
        windup: 7,
        active: 3,
        recovery: 19,
        stamina: 18.0,
        inner: 0.,
        outer: 56.0,
        cone: 0.820,
    },
    MeleeSpec {
        name: "САЖЕВЫЙ РАСПЫЛИТЕЛЬ",
        hint: "СНИМАЕТ МЕТКУ И БЬЁТ ПО СОСЕДНИМ ЦЕЛЯМ",
        windup: 12,
        active: 3,
        recovery: 17,
        stamina: 20.0,
        inner: 0.,
        outer: 36.0,
        cone: 0.570,
    },
    MeleeSpec {
        name: "ГРЕБЁНКА ТОРМОЗА",
        hint: "ЗАМЕДЛЯЕТ ДО ТРЁХ ВХОДЯЩИХ СНАРЯДОВ",
        windup: 8,
        active: 3,
        recovery: 17,
        stamina: 16.0,
        inner: 0.,
        outer: 42.0,
        cone: 0.580,
    },
    MeleeSpec {
        name: "ПЕРЕКРЁСТНЫЕ КОЛЬЦА",
        hint: "СМЕСТИСЬ: УДАР В ПЕРЕСЕЧЕНИИ ДВУХ КОЛЕЦ",
        windup: 13,
        active: 3,
        recovery: 17,
        stamina: 15.0,
        inner: 0.,
        outer: 27.0,
        cone: -1.00,
    },
    MeleeSpec {
        name: "КОТЛОВОЙ УПОР",
        hint: "НЕ ДВИГАЙСЯ В ЗАМАХЕ: ТОЛЧОК УПОРОМ",
        windup: 12,
        active: 3,
        recovery: 19,
        stamina: 17.0,
        inner: 0.,
        outer: 27.0,
        cone: 0.560,
    },
    MeleeSpec {
        name: "ЗАКЛЁПОЧНЫЙ КЛЮЧ",
        hint: "ЗАЖИГАЕТ ФИТИЛЬ ВИДИМОЙ БОЧКИ ИЛИ КЛАПАНА",
        windup: 10,
        active: 3,
        recovery: 18,
        stamina: 15.0,
        inner: 0.,
        outer: 34.0,
        cone: 0.740,
    },
    MeleeSpec {
        name: "КЛИНОК СЧЁТЧИКА",
        hint: "БЬЁТ ПО ЦЕЛЯМ С МЕНЬШЕ ТРЕТИ ЗДОРОВЬЯ",
        windup: 12,
        active: 3,
        recovery: 20,
        stamina: 17.0,
        inner: 0.,
        outer: 42.0,
        cone: 0.8,
    },
    MeleeSpec {
        name: "ХВОСТОВОЙ ГРЕБЕНЬ",
        hint: "ЛОВИТ КОРОТКОЕ ВОССТАНОВЛЕНИЕ ВРАГА",
        windup: 10,
        active: 3,
        recovery: 17,
        stamina: 14.0,
        inner: 0.,
        outer: 34.0,
        cone: 0.68,
    },
    MeleeSpec {
        name: "ОСЕВОЙ КОМБАЙН",
        hint: "ТРЕБУЕТ ЦЕЛЬ СПЕРЕДИ И СЗАДИ",
        windup: 12,
        active: 3,
        recovery: 18,
        stamina: 18.0,
        inner: 0.,
        outer: 35.0,
        cone: -1.0,
    },
    MeleeSpec {
        name: "ВИЛКА ЗАДЕРЖКИ",
        hint: "ЗАДЕРЖИВАЕТ ГОРЯЩИЙ ФИТИЛЬ",
        windup: 9,
        active: 3,
        recovery: 19,
        stamina: 15.0,
        inner: 0.,
        outer: 38.0,
        cone: 0.62,
    },
    MeleeSpec {
        name: "ПРУЖИННАЯ КОСА",
        hint: "ПОСЛЕ ПОПАДАНИЯ ОТБРАСЫВАЕТ ТЕБЯ",
        windup: 8,
        active: 3,
        recovery: 17,
        stamina: 15.0,
        inner: 0.,
        outer: 36.0,
        cone: 0.73,
    },
    MeleeSpec {
        name: "УГЛОВОЙ ЦИРКУЛЬ",
        hint: "ИЩЕТ СВОБОДНЫЙ ЗАГИБ ВОКРУГ УКРЫТИЯ",
        windup: 13,
        active: 3,
        recovery: 16,
        stamina: 19.0,
        inner: 0.,
        outer: 47.0,
        cone: 0.55,
    },
    MeleeSpec {
        name: "ТЕСАК УКЛОНЕНИЯ",
        hint: "СДЕЛАЙ РЫВОК В СЕРЕДИНЕ ДЛИННОГО ЗАМАХА",
        windup: 30,
        active: 4,
        recovery: 17,
        stamina: 16.0,
        inner: 0.,
        outer: 33.0,
        cone: 0.62,
    },
    MeleeSpec {
        name: "ФИТИЛЬ ПАРОВОЙ ЗАВЕСЫ",
        hint: "РЕЖЕТ ВДОЛЬ УЖЕ АКТИВНОЙ ЗАВЕСЫ",
        windup: 11,
        active: 3,
        recovery: 17,
        stamina: 17.0,
        inner: 0.,
        outer: 45.0,
        cone: 0.62,
    },
    MeleeSpec {
        name: "ПЕРЕНОСЧИК МЕТКИ",
        hint: "ПЕРЕНОСИТ МЕТКУ НА НОВУЮ ЦЕЛЬ",
        windup: 9,
        active: 3,
        recovery: 17,
        stamina: 16.0,
        inner: 0.0,
        outer: 42.0,
        cone: 0.7,
    },
    MeleeSpec {
        name: "ЗАЗЕМЛЯЮЩАЯ ПЛИТА",
        hint: "ГАСИТ БЛИЖНИЙ АКТИВНЫЙ ПАР ИЛИ СЕТКУ",
        windup: 12,
        active: 3,
        recovery: 19,
        stamina: 21.0,
        inner: 0.0,
        outer: 43.0,
        cone: 0.55,
    },
    MeleeSpec {
        name: "РЫВКОВОЙ СТОПОР",
        hint: "ПРЕРЫВАЕТ НЕ ЗАМАХ, А САМ РЫВОК ВРАГА",
        windup: 9,
        active: 3,
        recovery: 20,
        stamina: 17.0,
        inner: 0.0,
        outer: 36.0,
        cone: 0.68,
    },
    MeleeSpec {
        name: "ПОВОРОТНАЯ ГРАНЬ",
        hint: "ОТВОДИТ ОДИН СВОЙ ПРЯМОЙ СНАРЯД",
        windup: 8,
        active: 3,
        recovery: 17,
        stamina: 16.0,
        inner: 0.0,
        outer: 35.0,
        cone: 0.76,
    },
    MeleeSpec {
        name: "РАСПОРНАЯ МЕРКА",
        hint: "ПРОДВИГАЕТ В УЗКОМ ХОДУ МЕЖДУ СТЕНАМИ",
        windup: 13,
        active: 3,
        recovery: 19,
        stamina: 19.0,
        inner: 0.0,
        outer: 34.0,
        cone: 0.72,
    },
    MeleeSpec {
        name: "СТРАЖНЫЕ НОЖНИЦЫ",
        hint: "РЕЖЕТ СТРАЖА И СНИМАЕТ БЛИЖНИЙ БОЛТ",
        windup: 12,
        active: 3,
        recovery: 21,
        stamina: 20.0,
        inner: 0.0,
        outer: 30.0,
        cone: 0.76,
    },
    MeleeSpec {
        name: "ПЕРЕСТАВНОЕ ГНЕЗДО",
        hint: "ПЕРЕНОСИТ ФИТИЛЬ НА ТАКОЙ ЖЕ СОСЕДНИЙ БАК",
        windup: 11,
        active: 3,
        recovery: 18,
        stamina: 18.0,
        inner: 0.0,
        outer: 39.0,
        cone: 0.66,
    },
    MeleeSpec {
        name: "ЦЕПНОЙ ПРЕСС",
        hint: "СВОДИТ ДВЕ ЦЕЛИ В КОЛЛИЗИИ",
        windup: 14,
        active: 3,
        recovery: 21,
        stamina: 21.0,
        inner: 0.0,
        outer: 44.0,
        cone: 0.57,
    },
    MeleeSpec {
        name: "РАСКЛАДНАЯ РАСТЯЖКА",
        hint: "КЛАДЁТ ЛИНИЮ: ИЩИ, КТО ЕЁ ПЕРЕСЕЧЁТ",
        windup: 10,
        active: 3,
        recovery: 17,
        stamina: 16.0,
        inner: 0.0,
        outer: 25.0,
        cone: 0.64,
    },
    MeleeSpec {
        name: "ТАКТОВЫЙ БАРАБАН",
        hint: "ДВА КОЛЬЦА УДАРА С ПАУЗОЙ МЕЖДУ НИМИ",
        windup: 12,
        active: 3,
        recovery: 18,
        stamina: 20.0,
        inner: 0.0,
        outer: 30.0,
        cone: -1.00,
    },
    MeleeSpec {
        name: "ОТКЛОНЯЮЩИЙ ФЛЮГЕР",
        hint: "ОТВЕДЁТ ОДИН ВРАЖЕСКИЙ БОЛТ",
        windup: 10,
        active: 3,
        recovery: 17,
        stamina: 17.0,
        inner: 0.0,
        outer: 28.0,
        cone: 0.80,
    },
    MeleeSpec {
        name: "ВОЗВРАТНАЯ КАТУШКА",
        hint: "ВТОРОЕ НАЖАТИЕ ВОЗВРАЩАЕТ К ЯКОРЮ",
        windup: 8,
        active: 3,
        recovery: 16,
        stamina: 18.0,
        inner: 0.0,
        outer: 26.0,
        cone: 0.70,
    },
    MeleeSpec {
        name: "ШАГОВЫЙ СЧЁТЧИК",
        hint: "ВЫЙДИ И ВЕРНИСЬ: СРАБОТАЮТ ДВА ШТИФТА",
        windup: 11,
        active: 3,
        recovery: 15,
        stamina: 18.0,
        inner: 0.0,
        outer: 24.0,
        cone: 0.64,
    },
    MeleeSpec {
        name: "СЧЁТЧИК СТРАЖА",
        hint: "ЛОВИТ МОМЕНТ ЗАВЕРШЕНИЯ АТАКИ СТРАЖА",
        windup: 13,
        active: 3,
        recovery: 19,
        stamina: 19.0,
        inner: 0.0,
        outer: 44.0,
        cone: 0.74,
    },
    MeleeSpec {
        name: "ЛИНЗА МЕЧЕНОГО ВЫСТРЕЛА",
        hint: "НАПРАВИТ ОДИН СВОЙ БОЛТ К МЕТКЕ",
        windup: 12,
        active: 3,
        recovery: 15,
        stamina: 17.0,
        inner: 0.0,
        outer: 34.0,
        cone: 0.76,
    },
    MeleeSpec {
        name: "ВОЛЬТМЕТР-ПЕЧАТЬ",
        hint: "СНИМАЕТ МЕТКУ ПОД ЯКОРЕМ ЗА ВЫНОСЛИВОСТЬ",
        windup: 12,
        active: 3,
        recovery: 19,
        stamina: 20.0,
        inner: 0.0,
        outer: 29.0,
        cone: 0.60,
    },
    MeleeSpec {
        name: "ДИНАМО ЧАР",
        hint: "ПОСЛЕ СВОЕГО ЗАКЛИНАНИЯ ВЫПУСКАЕТ ТРИ ИГЛЫ",
        windup: 10,
        active: 3,
        recovery: 18,
        stamina: 17.0,
        inner: 0.,
        outer: 30.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "КНИГА ЗАЛПОВ",
        hint: "ПЕРВЫЙ ВЫСТРЕЛ ИЗ РУК В ПОЛЕ ДАЁТ ИМПУЛЬС",
        windup: 11,
        active: 3,
        recovery: 18,
        stamina: 18.0,
        inner: 0.,
        outer: 30.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "ЗАЖИМ ОТДАЧИ",
        hint: "ПОЛУЧИЛ УРОН У ПЕЧАТИ — ОТТОЛКНИ ВОЛНУ",
        windup: 12,
        active: 3,
        recovery: 18,
        stamina: 19.0,
        inner: 0.,
        outer: 30.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "ИГЛА-ОБМАНКА",
        hint: "ПОВОРАЧИВАЕТ ОДИН НОВЫЙ ЗАМАХ К СЕБЕ",
        windup: 13,
        active: 3,
        recovery: 18,
        stamina: 20.0,
        inner: 0.,
        outer: 30.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "ЩУП ОТГОЛОСКА",
        hint: "ПОВТОРЯЕТ ЭХО ОДНОГО СРАБОТАВШЕГО БАКА",
        windup: 10,
        active: 3,
        recovery: 18,
        stamina: 21.0,
        inner: 0.,
        outer: 30.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "ЯКОРЬ РЫВКА",
        hint: "ВЕРНЁТ 9 СИЛ ЗА ФИНИШ РЫВКА У ЯКОРЯ",
        windup: 11,
        active: 3,
        recovery: 18,
        stamina: 17.0,
        inner: 0.,
        outer: 30.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "ГЕРБ СВЯЗКИ",
        hint: "СРАБОТАВШАЯ СВЯЗКА ОТТЕСНИТ ДРУГУЮ ЦЕЛЬ",
        windup: 12,
        active: 3,
        recovery: 18,
        stamina: 18.0,
        inner: 0.,
        outer: 30.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "СЧЁТЫ ШАХТЁРА",
        hint: "ДВА ПОБЕЖДЁННЫХ ВРАГА ЗАРЯДЯТ ОДНО КОЛЬЦО",
        windup: 13,
        active: 3,
        recovery: 18,
        stamina: 19.0,
        inner: 0.,
        outer: 30.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "ПРЕДОХРАНИТЕЛЬ КУПОЛА",
        hint: "КОЛЬЦО СРАБАТЫВАЕТ, ЕСЛИ ЩИТ СОХРАНИЛ ХП",
        windup: 10,
        active: 3,
        recovery: 16,
        stamina: 18.0,
        inner: 0.,
        outer: 32.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "КУЛАЧОК СМЕНЫ",
        hint: "ДВЕ СМЕНЫ РАЗНЫХ ПУШЕК ПОМЕТЯТ ВРАГА",
        windup: 11,
        active: 3,
        recovery: 16,
        stamina: 19.0,
        inner: 0.,
        outer: 32.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "ПРУЖИНА РИКОШЕТА",
        hint: "ОДИН СВОЙ РИКОШЕТ ПОЛУЧИТ ПРОБИТИЕ",
        windup: 12,
        active: 3,
        recovery: 16,
        stamina: 20.0,
        inner: 0.,
        outer: 32.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "АВАРИЙНЫЕ ЩИПЦЫ",
        hint: "ГАСИТ ОДИН ПОЧТИ ДОГОРЕВШИЙ ФИТИЛЬ",
        windup: 13,
        active: 3,
        recovery: 16,
        stamina: 21.0,
        inner: 0.,
        outer: 32.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "ТКАЦКИЙ ПАРОКЛАПАН",
        hint: "АКТИВНЫЙ ПАР УСКОРИТ ОДИН СВОЙ БОЛТ",
        windup: 14,
        active: 3,
        recovery: 16,
        stamina: 22.0,
        inner: 0.,
        outer: 32.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "ЗАЩЁЛКА УКРЫТИЯ",
        hint: "ВЫХОД ИЗ УКРЫТИЯ ЗАДЕРЖИТ СВОБОДНОГО ВРАГА",
        windup: 10,
        active: 3,
        recovery: 16,
        stamina: 18.0,
        inner: 0.,
        outer: 32.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "ДВОЙНАЯ НАКОВАЛЬНЯ",
        hint: "УДАРЬ ДРУГИМ БЛИЖНИМ У НАКОВАЛЬНИ",
        windup: 11,
        active: 3,
        recovery: 16,
        stamina: 19.0,
        inner: 0.,
        outer: 32.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "УПОР ВТОРОЙ ФАЗЫ",
        hint: "ПОЛОВИНА ХП СТРАЖА ДАСТ СИЛУ ДЛЯ РЫВКА",
        windup: 12,
        active: 3,
        recovery: 16,
        stamina: 20.0,
        inner: 0.,
        outer: 32.,
        cone: 0.68,
    },
    MeleeSpec {
        name: "УПОРНЫЙ ПОРШЕНЬ",
        hint: "У СТЕНЫ ЧАСТЬ ТОЛЧКА СТАНОВИТСЯ УДАРОМ",
        windup: 11,
        active: 3,
        recovery: 18,
        stamina: 15.0,
        inner: 3.,
        outer: 33.0,
        cone: 0.62,
    },
    MeleeSpec {
        name: "КРЕСТОВАЯ СКОБА",
        hint: "ДВЕ ЦЕЛИ ПО РАЗНЫЕ СТОРОНЫ СКОБЫ",
        windup: 12,
        active: 3,
        recovery: 19,
        stamina: 16.0,
        inner: 3.,
        outer: 34.0,
        cone: 0.62,
    },
    MeleeSpec {
        name: "КАЛИБР ПРОСВЕТА",
        hint: "ПОПАДАНИЕ ПО ПРОБИТОЙ ЗАЩИТЕ УСКОРИТ ВЗМАХ",
        windup: 13,
        active: 3,
        recovery: 20,
        stamina: 17.0,
        inner: 3.,
        outer: 35.0,
        cone: 0.62,
    },
    MeleeSpec {
        name: "МОРОЗНОЕ ЗУБИЛО",
        hint: "ЛОМАЕТ МОРОЗ РАДИ СИЛЬНОГО УДАРА",
        windup: 14,
        active: 3,
        recovery: 18,
        stamina: 18.0,
        inner: 3.,
        outer: 36.0,
        cone: 0.62,
    },
    MeleeSpec {
        name: "САЛАЗКИ БАКА",
        hint: "ПЕРЕДВИГАЮТ ТОЛЬКО НЕЗАЖЖЁННЫЙ БАК",
        windup: 11,
        active: 3,
        recovery: 19,
        stamina: 19.0,
        inner: 3.,
        outer: 33.0,
        cone: 0.62,
    },
    MeleeSpec {
        name: "РЕВЕРСНЫЙ КЛЮЧ",
        hint: "РАЗВОРАЧИВАЕТ НАЗАД ОДИН СВОЙ БОЛТ",
        windup: 12,
        active: 3,
        recovery: 20,
        stamina: 15.0,
        inner: 3.,
        outer: 34.0,
        cone: 0.62,
    },
    MeleeSpec {
        name: "ПОДСТАВКА ЩИТА",
        hint: "ЩИТ У ПОВЕРЖЕННОГО ПОГЛОТИТ ОДИН БОЛТ",
        windup: 13,
        active: 3,
        recovery: 18,
        stamina: 16.0,
        inner: 3.,
        outer: 35.0,
        cone: 0.62,
    },
    MeleeSpec {
        name: "ПЕЧАТЬ ЗАВЕРШЕНИЯ",
        hint: "ПОБЕДА НА ОТДЫХЕ ЗАДЕРЖИТ СОСЕДА",
        windup: 14,
        active: 3,
        recovery: 19,
        stamina: 17.0,
        inner: 3.,
        outer: 36.0,
        cone: 0.62,
    },
    MeleeSpec {
        name: "СТАНОК СИНХРОНИЗАЦИИ",
        hint: "ЗАДЕРЖИВАЕТ БЫСТРЕЙШИЙ ИЗ ДВУХ ЗАМАХОВ",
        windup: 9,
        active: 3,
        recovery: 17,
        stamina: 14.0,
        inner: 3.,
        outer: 31.0,
        cone: 0.63,
    },
    MeleeSpec {
        name: "ФИТИЛЬ ТЛЕНИЯ",
        hint: "ПЕРЕНОСИТ ТЛЕНИЕ С ЦЕЛИ НА БЛИЖНЕГО",
        windup: 10,
        active: 3,
        recovery: 18,
        stamina: 15.0,
        inner: 3.,
        outer: 32.0,
        cone: 0.63,
    },
    MeleeSpec {
        name: "МАСЛЯНАЯ ПРОКЛАДКА",
        hint: "ТОЧНЫЙ УДАР УСКОРИТ ОСТАТОК ПЕРЕЗАРЯДКИ",
        windup: 11,
        active: 3,
        recovery: 19,
        stamina: 16.0,
        inner: 3.,
        outer: 33.0,
        cone: 0.63,
    },
    MeleeSpec {
        name: "ПАРОВЫЕ ПОЛОЗЬЯ",
        hint: "ВЕДУТ СКВОЗЬ АКТИВНЫЙ ПАР ПО ПРЯМОЙ",
        windup: 12,
        active: 3,
        recovery: 17,
        stamina: 17.0,
        inner: 3.,
        outer: 34.0,
        cone: 0.63,
    },
    MeleeSpec {
        name: "ЗАТЫЛЬНЫЙ КОЛОКОЛ",
        hint: "ПРИ ЗАМАХЕ ВПЕРЁД БЬЁТ ЗА СПИНОЙ",
        windup: 9,
        active: 3,
        recovery: 18,
        stamina: 18.0,
        inner: 3.,
        outer: 35.0,
        cone: 0.63,
    },
    MeleeSpec {
        name: "ЛИНОВКА КУПОЛА",
        hint: "МЕТИТ ЦЕЛЬ ЦЕНОЙ ЧАСТИ АКТИВНОГО ЩИТА",
        windup: 10,
        active: 3,
        recovery: 19,
        stamina: 14.0,
        inner: 3.,
        outer: 31.0,
        cone: 0.63,
    },
    MeleeSpec {
        name: "РАСПОРКА ПРОХОДА",
        hint: "СТАЛКИВАЕТСЯ С РЫВКОМ ТОЛЬКО В ПРОХОДЕ",
        windup: 11,
        active: 3,
        recovery: 17,
        stamina: 15.0,
        inner: 3.,
        outer: 32.0,
        cone: 0.63,
    },
    MeleeSpec {
        name: "ЧАСЫ УТИЛИЗАЦИИ",
        hint: "ПОСЛЕ ПОБЕДЫ УКОРАЧИВАЮТ ФИТИЛЬ РЯДОМ",
        windup: 12,
        active: 3,
        recovery: 18,
        stamina: 16.0,
        inner: 3.,
        outer: 33.0,
        cone: 0.63,
    },
];

impl MeleeId {
    pub const ALL: [Self; 80] = [
        Self::RushDrill,
        Self::Damper,
        Self::ChainHook,
        Self::Flywheel,
        Self::Clamp,
        Self::Quencher,
        Self::Ram,
        Self::FanTooth,
        Self::GroundAnchor,
        Self::EaveSpear,
        Self::RetreatStake,
        Self::TwinVice,
        Self::MirrorStamp,
        Self::EchoAnvil,
        Self::CounterLever,
        Self::RatchetLoop,
        Self::FerrulePin,
        Self::BracketJaw,
        Self::CableWinch,
        Self::SootSpreader,
        Self::BaffleRake,
        Self::OrbitCutter,
        Self::BoilerBrake,
        Self::RivetDismantler,
        Self::TallyBlade,
        Self::Tailcomb,
        Self::AxialComb,
        Self::SafetyFork,
        Self::TorqueSling,
        Self::HallmarkCompass,
        Self::DodgeCleaver,
        Self::VentWick,
        Self::MarkFerry,
        Self::GroundPlate,
        Self::SnapTether,
        Self::ShotTurner,
        Self::CorridorGauge,
        Self::CrownShear,
        Self::PortFitter,
        Self::ChainPress,
        Self::TripwireFork,
        Self::RivetDrum,
        Self::FluxVaner,
        Self::ReturnReel,
        Self::FootCounter,
        Self::GuardianMeter,
        Self::ShotLens,
        Self::VoltmeterSeal,
        Self::ManaDynamo,
        Self::GearLedger,
        Self::AfterglowClamp,
        Self::FalseNeedle,
        Self::AftershockProbe,
        Self::DashDynamo,
        Self::PairTribunal,
        Self::KillAbacus,
        Self::WardRoot,
        Self::SwapCam,
        Self::SpringJaw,
        Self::FuseTong,
        Self::VentLoom,
        Self::CoverLatch,
        Self::TwinForging,
        Self::CrownCounter,
        Self::BackstopPiston,
        Self::CrossBrace,
        Self::FinishGauge,
        Self::ColdChisel,
        Self::PropSkates,
        Self::ReversalSpanner,
        Self::CorpseCradle,
        Self::KnockoutSeal,
        Self::ClockLoom,
        Self::EmberWick,
        Self::RelicGasket,
        Self::VentRail,
        Self::LongBell,
        Self::WardScribe,
        Self::PressureRule,
        Self::ScrapFuse,
    ];
    pub fn from_index(index: u16) -> Option<Self> {
        Self::ALL.get(index as usize).copied()
    }
    pub fn spec(self) -> &'static MeleeSpec {
        &MELEE[self as usize]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MeleePose {
    pub id: MeleeId,
    pub phase: Phase,
    pub tick: u8,
    pub aim: (f32, f32),
}
#[derive(Clone, Copy, Debug)]
struct Swing {
    id: MeleeId,
    aim: (f32, f32),
    time: u8,
    hit: u64,
    bank: u8,
    took_target: bool,
    pair: Option<super::weapon_profiles::Stamp>,
    wave_b: melee_wave_b::Windup,
    workshop: melee_wave_c::Charge,
}

#[derive(Default, Debug)]
pub struct MeleeState {
    fixture: Option<melee_wave_f::Fixture>,
    swing: Option<Swing>,
    lock: u8,
    held: bool,
}
impl MeleeState {
    pub fn pose(&self) -> Option<MeleePose> {
        let s = self.swing?;
        let spec = s.id.spec();
        let (phase, tick) = if s.time < spec.windup {
            (Phase::Windup, s.time)
        } else if s.time < spec.windup + spec.active {
            (Phase::Active, s.time - spec.windup)
        } else {
            (Phase::Recovery, s.time - spec.windup - spec.active)
        };
        Some(MeleePose {
            id: s.id,
            phase,
            tick,
            aim: if s.id == MeleeId::LongBell {
                (-s.aim.0, -s.aim.1)
            } else {
                s.aim
            },
        })
    }
}

impl Run {
    pub fn melee_wave_f_cue(&self) -> Option<WorkshopCue> {
        melee_wave_f::cue(self, self.melee.swing.as_ref()?)
    }

    pub fn melee_wave_f_field(&self) -> Option<FieldView> {
        melee_wave_f::inspect(self)
    }

    pub fn melee_wave_e_cue(&self) -> Option<WorkshopCue> {
        melee_wave_e::cue(self, self.melee.swing.as_ref()?)
    }

    pub fn melee_wave_d_cue(&self) -> Option<WorkshopCue> {
        melee_wave_d::cue(self, self.melee.swing.as_ref()?)
    }

    pub fn melee_wave_c_cue(&self) -> Option<WorkshopCue> {
        melee_wave_c::cue(self, self.melee.swing.as_ref()?)
    }

    pub fn melee_wave_b_cue(&self) -> Option<WaveCue> {
        melee_wave_b::cue(self, self.melee.swing.as_ref()?)
    }
    /// Call exactly once per fixed Fight tick after manual/assisted aim and
    /// walking. Returns true when equipped: J is then not a gun-fire input.
    /// Pass None on a non-melee selection; the old swing aborts but its timing
    /// remains locked until the former recovery would have ended.
    pub fn melee_frame(&mut self, selected: Option<MeleeId>, i: Input) -> bool {
        self.melee.lock = self.melee.lock.saturating_sub(1);
        melee_wave_f::tick(self);
        let trigger = i.fire && !self.melee.held;
        self.melee.held = i.fire;
        if trigger && self.dodge == 0 && melee_wave_f::recall(self, selected) {
            return true;
        }
        let Some(id) = selected else {
            self.melee.swing = None;
            return false;
        };
        if self.mode != Mode::Fight {
            self.melee.swing = None;
            return true;
        }
        if self.melee.swing.is_some_and(|s| s.id != id) {
            self.melee.swing = None;
        }
        if self.melee.swing.is_none()
            && trigger
            && self.melee.lock == 0
            && self.dodge == 0
            && self.stamina >= id.spec().stamina
        {
            let spec = id.spec();
            self.melee.lock = spec.windup + spec.active + spec.recovery;
            self.stamina -= spec.stamina;
            self.stamina_delay = self.stamina_delay.max(32);
            let aim = unit(self.aim.0, self.aim.1);
            let aim = if aim == (0., 0.) { (0., -1.) } else { aim };
            self.attack_count = self.attack_count.saturating_add(1);
            self.melee.swing = Some(Swing {
                id,
                aim,
                time: 0,
                hit: 0,
                bank: 0,
                took_target: false,
                pair: self.pair_stamp(super::weapon_profiles::WeaponUnit::Melee(id)),
                wave_b: melee_wave_b::Windup::at(self, id, aim),
                workshop: melee_wave_c::Charge::at(self),
            });
            return true;
        }
        if let Some(mut swing) = self.melee.swing.take() {
            swing.workshop.track(self);
            swing.time += 1;
            let spec = swing.id.spec();
            if (spec.windup..spec.windup + spec.active).contains(&swing.time) && self.dodge == 0 {
                let before = melee_wave_f::capture_melee(self, swing.id);
                self.melee_active(&mut swing);
                if let Some(before) = before {
                    melee_wave_f::finish_melee(self, before);
                }
            }
            if swing.time < spec.windup + spec.active + spec.recovery {
                self.melee.swing = Some(swing);
            }
        }
        true
    }

    fn melee_active(&mut self, s: &mut Swing) {
        use MeleeId::*;
        let spec = s.id.spec();
        let elapsed = s.time - spec.windup;
        if melee_wave_j::active(self, s, elapsed)
            || melee_wave_i::active(self, s, elapsed)
            || melee_wave_f::active(self, s, elapsed)
            || melee_wave_e::active(self, s, elapsed)
            || melee_wave_d::active(self, s, elapsed)
            || melee_wave_c::active(self, s, elapsed)
            || melee_wave_b::active(self, s, elapsed)
        {
            return;
        }
        let dir = s.aim;
        // Lock facing through a swing: lateral movement doesn't redirect a
        // committed windup. Drill strides use normal solid-cover collision.
        if s.id == RushDrill {
            move_body(
                &self.layout.cover,
                &mut self.px,
                &mut self.py,
                dir.0 * 1.75,
                dir.1 * 1.75,
                PLAYER_R,
            );
        }
        if s.id == Damper && elapsed < 5 {
            let origin = (self.px, self.py);
            let mut bank = s.bank;
            self.shots.retain(|p| {
                let incoming = (p.x - origin.0) * p.vx + (p.y - origin.1) * p.vy < 0.;
                if p.hostile
                    && incoming
                    && bank < 3
                    && inside(origin, dir, (p.x, p.y), 0., 33., 0.45)
                    && line_clear(&self.layout.cover, origin, (p.x, p.y))
                {
                    bank += 1;
                    false
                } else {
                    true
                }
            });
            if bank != s.bank {
                if self.wave_j_bank(dir) {
                    bank -= 1;
                }
                self.wave_a_signal(super::supercraft_wave_a::Signal::Parried);
                self.effect(origin.0, origin.1, 22., 12, 5);
                if let Some(stamp) = s.pair {
                    self.pair_event(stamp, crate::synergy::EventKind::Parried, None);
                }
            }
            s.bank = bank;
            return;
        }
        if s.id == ChainHook && s.took_target {
            return;
        }
        if s.id == FanTooth && elapsed == 5 {
            s.hit = 0;
        }
        let aim = if s.id == FanTooth {
            rotate(dir, if elapsed < 5 { -0.72 } else { 0.72 })
        } else {
            dir
        };
        let origin = if s.id == Ram {
            (self.px + dir.0 * 17., self.py + dir.1 * 17.)
        } else {
            (self.px, self.py)
        };
        if s.id == Ram && !line_clear(&self.layout.cover, (self.px, self.py), origin) {
            return;
        }
        let mut hits: Vec<(usize, f32)> = Vec::new();
        for (n, e) in self.enemies.iter().take(64).enumerate() {
            if s.hit & (1 << n) != 0 || e.hp <= 0 {
                continue;
            }
            let target = (e.x, e.y);
            let delta = unit(e.x - origin.0, e.y - origin.1);
            let notch = delta.0 * aim.0 + delta.1 * aim.1;
            if s.id == Clamp && notch > 0.93 {
                continue;
            }
            if inside(origin, aim, target, spec.inner, spec.outer, spec.cone)
                && line_clear(&self.layout.cover, origin, target)
            {
                hits.push((n, dist2(e.x - origin.0, e.y - origin.1)));
            }
        }
        if s.id == ChainHook {
            hits.sort_by(|a, b| a.1.total_cmp(&b.1));
            hits.truncate(1);
        }
        for (n, _) in hits {
            let e = &self.enemies[n];
            let boss = guardian(e.kind);
            let marked = e.marked > 0;
            let winding = e.windup > 0;
            let damage = match s.id {
                RushDrill => 3,
                Damper => 1 + i16::from(s.bank),
                ChainHook => 1,
                Flywheel | FanTooth => 2,
                Clamp => {
                    if marked {
                        5
                    } else {
                        2
                    }
                }
                Quencher => {
                    if winding {
                        4
                    } else {
                        1
                    }
                }
                Ram => 3,
                _ => unreachable!("wave B has an independent controller"),
            };
            let before = e.hp;
            self.damage(n, damage);
            if self.enemies[n].hp >= before {
                continue;
            }
            s.hit |= 1 << n;
            self.workshop_d_melee(n);
            self.workshop_e_melee(n);
            self.wave_a_signal(super::supercraft_wave_a::Signal::MeleeLanded { target: n });
            let e = &mut self.enemies[n];
            let old_pos = (e.x, e.y);
            if s.id == ChainHook {
                s.took_target = true;
            }
            if e.hp == 0 {
                self.wave_b_consume_seam(n);
                continue;
            }
            if !boss {
                if s.id == Quencher && winding {
                    e.windup = 0;
                    e.recovery = e.recovery.max(18);
                }
                if s.id == Clamp && marked {
                    e.marked = 0;
                }
                if matches!(s.id, ChainHook | Ram) {
                    let v = unit(e.x - origin.0, e.y - origin.1);
                    let step = if s.id == ChainHook { -1.8 } else { 1.8 };
                    let radius = e.radius();
                    for _ in 0..5 {
                        move_body(
                            &self.layout.cover,
                            &mut e.x,
                            &mut e.y,
                            v.0 * step,
                            v.1 * step,
                            radius,
                        );
                    }
                }
            }
            let moved = old_pos != (e.x, e.y);
            if s.id == Ram && moved {
                self.wave_a_signal(super::supercraft_wave_a::Signal::Pushed {
                    target: n,
                    from: (old_pos.0 as i32, old_pos.1 as i32),
                });
            }
            self.wave_b_consume_seam(n);
            if let Some(stamp) = s.pair {
                use crate::synergy::EventKind::*;
                let observed = match s.id {
                    Ram if moved => Pushed,
                    ChainHook => LinkHit,
                    RushDrill | Flywheel | Quencher | FanTooth => TempoHit,
                    _ => Hit,
                };
                self.pair_event(stamp, observed, Some(n));
            }
        }
    }
}

fn inside(
    origin: (f32, f32),
    dir: (f32, f32),
    at: (f32, f32),
    low: f32,
    high: f32,
    cone: f32,
) -> bool {
    let v = (at.0 - origin.0, at.1 - origin.1);
    let d2 = dist2(v.0, v.1);
    d2 >= low * low
        && d2 <= high * high
        && (cone <= -1. || v.0 * dir.0 + v.1 * dir.1 >= d2.sqrt() * cone)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn enemy(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            hp: 40,
            max_hp: 40,
            kind: 0,
            windup: 0,
            recovery: 0,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 0,
            lunge: 0,
        }
    }
    fn ready() -> Run {
        let mut run = Run::new();
        run.mode = Mode::Fight;
        run.layout.cover.clear();
        run.enemies.clear();
        run.px = 175.;
        run.py = 120.;
        run.aim = (1., 0.);
        run
    }
    fn swing(run: &mut Run, id: MeleeId) {
        assert!(run.melee_frame(
            Some(id),
            Input {
                fire: true,
                ..Input::default()
            }
        ));
        assert_eq!(run.melee.pose().unwrap().phase, Phase::Windup);
        for _ in 0..id.spec().windup + id.spec().active {
            run.melee_frame(Some(id), Input::default());
        }
    }

    #[test]
    fn hook_misses_inner_and_cover_then_pulls_only_one_target() {
        let mut r = ready();
        r.enemies = vec![
            enemy(180., 120.),
            enemy(209., 120.),
            enemy(226., 120.),
            enemy(217., 128.),
        ];
        r.layout.cover.push(Rect {
            x: 223,
            y: 116,
            w: 4,
            h: 9,
        });
        swing(&mut r, MeleeId::ChainHook);
        assert_eq!(
            r.enemies.iter().map(|e| e.hp).collect::<Vec<_>>(),
            [40, 39, 40, 40]
        );
        assert!(r.enemies[1].x < 207.);
    }

    #[test]
    fn flywheel_hits_rear_but_not_inner_ring_and_cannot_multi_hit() {
        let mut r = ready();
        r.enemies = vec![enemy(182., 120.), enemy(151., 120.), enemy(198., 120.)];
        swing(&mut r, MeleeId::Flywheel);
        assert_eq!(
            r.enemies.iter().map(|e| e.hp).collect::<Vec<_>>(),
            [40, 38, 38]
        );
    }

    #[test]
    fn clamp_notch_misses_directly_ahead_and_spends_marks() {
        let mut r = ready();
        r.enemies = vec![enemy(193., 120.), enemy(181., 104.), enemy(181., 106.)];
        r.enemies[1].marked = 90;
        swing(&mut r, MeleeId::Clamp);
        assert_eq!(
            r.enemies.iter().map(|e| e.hp).collect::<Vec<_>>(),
            [40, 40, 38]
        );
        assert_eq!(r.enemies[1].marked, 90);
        let mut r = ready();
        r.enemies = vec![enemy(187., 107.)];
        r.enemies[0].marked = 90;
        swing(&mut r, MeleeId::Clamp);
        assert_eq!((r.enemies[0].hp, r.enemies[0].marked), (35, 0));
    }

    #[test]
    fn quencher_only_cancels_normal_live_windups() {
        let mut r = ready();
        r.enemies = vec![enemy(191., 120.), enemy(188., 127.), enemy(190., 112.)];
        r.enemies[0].windup = 14;
        r.enemies[2].windup = 15;
        r.enemies[2].kind = 4;
        swing(&mut r, MeleeId::Quencher);
        assert_eq!(
            (r.enemies[0].hp, r.enemies[0].windup, r.enemies[0].recovery),
            (36, 0, 18)
        );
        assert_eq!(r.enemies[1].hp, 39);
        assert_eq!(r.enemies[2].windup, 15);
    }

    #[test]
    fn fan_has_two_ordered_pulses_and_a_switch_does_not_discard_lockout() {
        let mut r = ready();
        r.enemies = vec![enemy(193., 120.), enemy(183., 101.), enemy(183., 138.)];
        swing(&mut r, MeleeId::FanTooth);
        assert_eq!(
            r.enemies.iter().map(|e| e.hp).collect::<Vec<_>>(),
            [36, 38, 38]
        );
        assert!(!r.melee_frame(None, Input::default()));
        let before = r.stamina;
        r.melee_frame(
            Some(MeleeId::Ram),
            Input {
                fire: true,
                ..Input::default()
            },
        );
        assert_eq!(r.stamina, before);
        assert!(r.melee.pose().is_none());
    }

    #[test]
    fn damper_banks_only_incoming_hostile_bolts_before_reply() {
        let mut r = ready();
        r.enemies = vec![enemy(195., 120.)];
        for (x, heading, hostile) in [
            (192., -1., true),
            (192., 1., true),
            (190., -1., false),
            (163., 1., true),
        ] {
            r.friendly(x, 120., (heading, 0.), r.build.stats(), false, false, 0);
            r.shots.last_mut().unwrap().hostile = hostile;
        }
        swing(&mut r, MeleeId::Damper);
        assert_eq!(r.shots.len(), 3);
        assert_eq!(r.enemies[0].hp, 38);
    }

    #[test]
    fn ram_pushes_outward_without_passage_through_cover() {
        let mut r = ready();
        r.enemies = vec![enemy(197., 120.), enemy(191., 137.)];
        r.layout.cover.push(Rect {
            x: 208,
            y: 110,
            w: 7,
            h: 19,
        });
        swing(&mut r, MeleeId::Ram);
        assert_eq!(r.enemies[0].hp, 37);
        assert!(r.enemies[0].x > 198. && r.enemies[0].x < 202.);
        assert!(r.enemies[1].y > 143.);
    }

    #[test]
    fn no_windup_or_damage_at_zero_stamina() {
        let mut r = ready();
        r.stamina = 0.;
        r.enemies = vec![enemy(190., 120.)];
        assert!(r.melee_frame(
            Some(MeleeId::RushDrill),
            Input {
                fire: true,
                ..Input::default()
            }
        ));
        assert!(r.melee.pose().is_none());
        assert_eq!(r.enemies[0].hp, 40);
        assert_eq!(r.attack_count, 0);
    }
}
