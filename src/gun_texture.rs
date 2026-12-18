// SPDX-License-Identifier: GPL-3.0-only
//! Original weapon-scale relief sprites. All geometry is in forward-facing coordinates.
const W: i32 = 36;
const H: i32 = 23;
const LEFT: i32 = 5;
const MID: i32 = 11;
const INK: u32 = 0x352c3f;
const STEEL: u32 = 0x5d596f;
const EDGE: u32 = 0x9392a3;
const BOLT: u32 = 0xe9c9a1;

#[path = "stormwork_art.rs"]
mod stormwork_art;
const Q: i32 = 4;
const SW: i32 = W * Q;
const SH: i32 = H * Q;
const SX: i32 = LEFT * Q + 2;
const SY: i32 = MID * Q + 2;

struct Stamp([u32; (SW * SH) as usize]);
impl Stamp {
    fn micro(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for py in (y + SY).max(0)..(y + SY + h).min(SH) {
            for px in (x + SX).max(0)..(x + SX + w).min(SW) {
                self.0[(py * SW + px) as usize] = c;
            }
        }
    }
    fn box_at(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.micro(x * Q - 2, y * Q - 2, w * Q, h * Q, c);
    }
    fn plate(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32, gleam: u32) {
        let (x, y, w, h) = (x * Q - 2, y * Q - 2, w * Q, h * Q);
        self.micro(x + 2, y, w - 4, h, INK);
        self.micro(x, y + 2, w, h - 4, INK);
        self.micro(x + 2, y + 2, w - 4, h - 4, c);
        self.micro(x + 3, y + 2, w - 6, 1, gleam);
        self.micro(x + 3, y + h - 4, w - 6, 2, tint(c, 0x242638));
        if w >= 16 && h >= 12 {
            self.micro(x + 4, y + 4, 2, 2, BOLT);
            self.micro(x + w - 6, y + h - 6, 2, 2, BOLT);
            self.micro(x + 4, y + 5, 2, 1, INK);
            self.micro(x + 7, y + 4, w - 13, 1, tint(c, gleam));
        }
        if w >= 28 && h >= 22 {
            let notch = tint(c, INK);
            for groove in 0..3 {
                let xx = x + w - 7 - groove * 3;
                self.micro(xx, y + 7, 1, (h - 12) / 2, notch);
                self.micro(xx + 1, y + 7, 1, (h - 12) / 2, tint(c, gleam));
            }
            self.micro(x + 4, y + h - 7, w / 3, 1, tint(c, INK));
        }
    }
    fn disc(&mut self, x: i32, y: i32, r: i32, c: u32) {
        let (x, y, r) = (x * Q, y * Q, r * Q + 1);
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    self.micro(x + dx, y + dy, 1, 1, c);
                }
            }
        }
    }
    fn spindle(&mut self, x: i32, y: i32, r: i32, c: u32, lamp: u32) {
        self.disc(x, y, r, INK);
        self.disc(x, y, r - 1, c);
        self.disc(x - 1, y - 1, (r - 2).max(1), STEEL);
        let ring = ((r - 2).max(1) * Q).max(2);
        for i in 0..36 {
            let a = std::f32::consts::TAU * i as f32 / 36.;
            let px = (x - 1) * Q + (a.cos() * ring as f32).round() as i32;
            let py = (y - 1) * Q + (a.sin() * ring as f32).round() as i32;
            self.micro(px, py, 1, 1, if i > 18 { EDGE } else { tint(c, INK) });
            if i % 9 == 0 && ring >= 9 {
                self.micro(px, py, 2, 2, BOLT);
            }
        }
        self.box_at(x - 1, y - 1, 2, 2, lamp);
        self.micro((x - 1) * Q, (y - 1) * Q - 2, 4, 1, tint(lamp, 0xffffff));
        self.micro((x - 1) * Q - 2, y * Q + 1, 8, 1, tint(lamp, c));
    }
    #[allow(clippy::too_many_arguments)]
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, width: i32, col: u32) {
        let (x0, y0, x1, y1) = (x0 * Q - 2, y0 * Q - 2, x1 * Q - 2, y1 * Q - 2);
        let span = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=span {
            self.micro(
                x0 + (x1 - x0) * i / span,
                y0 + (y1 - y0) * i / span,
                width * Q,
                width * Q,
                col,
            );
        }
    }
}
fn tint(a: u32, b: u32) -> u32 {
    ((a & 0xfefefe) >> 1) + ((b & 0xfefefe) >> 1)
}

#[derive(Clone, Copy)]
enum Form {
    Storm(usize),
    Relay,
    Fan,
    Drill,
    Hooks,
    Piston,
    Wheel,
    Fork,
    Furnace,
    Orrery,
    Hinge,
    Tripod,
    Loom,
    Anchor,
    Comet,
    Compass,
    Bell,
    Loomwheel,
    Reed,
    Cage,
    Kite,
    FurnaceTwin,
    Crook,
    Hammer,
    Beacon,
    Wasp,
    Star,
    Halo,
    Scissor,
    Foundry,
    Crown,
    Reverser,
    Elbow,
    RatchetRail,
    CandleCup,
    SlabDriver,
    SplitCrest,
    EdgeGuide,
    CanvasWing,
    BraceMast,
    SignalBell,
    RudderFork,
    SplitPhase,
    Scriber,
    LanternRail,
    Switchboard,
    Dampener,
    CounterPod,
    SweptBridge,
    WaterClock,
    Ratline,
    PlumbBar,
    ThreadSpool,
    ArcTongs,
    DockFlag,
    PhotoGate,
    PryLug,
    ShadowVeil,
    WarningLamp,
    BodyReel,
    SplitBrace,
    WindVane,
    TeeSocket,
    HarmonicFork,
    EchoDish,
    FarSounder,
    BeatClock,
    FeltMute,
    BatonRail,
    CeramicPincer,
    TwinChord,
    InsulatorCap,
    ReplyYoke,
    DashShunt,
    RecoveryDial,
    ScreenHalter,
    ChannelScoop,
    LaneGauge,
    TriggerSpring,
    SpokedHub,
    OfferingCup,
    Harmonica,
    FuseTongs,
    RatchetPick,
    ScreenRail,
    LeashHook,
    LateralJack,
    ScrewJack,
    FuseProng,
    SteeringNozzle,
    RecoveryScale,
    ThrustPlate,
    SprintSaddle,
    KeyChamber,
    SalvageGrip,
    AnchorClaw,
    ListeningBell,
    RelayCapsule,
    EarlyCatch,
    SpellGlass,
    LeadingScope,
    DriftFins,
    ConeCradle,
    SplayFork,
    WarningPlate,
    WaypointWire,
    DashBracket,
    ParryReceipt,
    RewindClock,
    PivotLatch,
    DefectorLens,
    VentedWinch,
    CartRoller,
    BootSpur,
    HalfSpindle,
    LiningChamber,
    OffsetRails,
    BackCrank,
    OpposedJaws,
    FoldingScissor,
    ArcSilk,
    RightAngle,
    MirrorStitch,
    TriplePunch,
    FunnelCrown,
    CatchHandle,
    SteamGauge,
    PlatedSlide,
    KernelFunnel,
    CornerBar,
    DryFin,
    DecoyLantern,
    GuardCase,
    CartTiller,
    TurnSocket,
    PauseCage,
    OrbitSeal,
    IceBasin,
    BrakeShoe,
    ValveHarness,
    StampedDie,
    SchoolLens,
    FatigueRails,
    CoalTong,
    SweepComb,
    EchoSleeve,
    RimRail,
    ChokeRack,
    EdgeClamp,
    RearSpokes,
    ReloadPointer,
    DistrictPrism,
    RakeTeeth,
    QuietMuzzle,
    HollowYoke,
    RingBowl,
    BodyHook,
    CornerSight,
    TangentDial,
    TripletCam,
    FootCrossBar,
    FigureEightGuide,
    WakeGroove,
    PivotPetals,
    CrossVane,
    SpeedShuttle,
    SightReed,
    CrossCant,
    TriageGlasses,
    ReturnSpigot,
    ScoredHinge,
    OpenShutter,
    PagingEscapement,
    VeinFork,
    BeveledSpout,
    StapleCaliper,
    SeamedSleeve,
    RibbedCone,
    DuplexCrown,
    RailPointer,
    MirrorLever,
    TellFuse,
    RecoveryLatch,
}

#[derive(Clone, Copy)]
struct Spec(Form, u32, u32, u32);
const SPECS: [Spec; 182] = [
    Spec(Form::Relay, 0xae663a, 0xf2bb72, 0xf9df9e),
    Spec(Form::Fan, 0x885795, 0xd899ce, 0xfcb8dc),
    Spec(Form::Drill, 0x8e744e, 0xe0b778, 0xa9d9cf),
    Spec(Form::Reed, 0x456d86, 0x71a4c7, 0xa9f5fc),
    Spec(Form::Loomwheel, 0x763e53, 0xbd6c80, 0xffacb7),
    Spec(Form::Hooks, 0x5d806e, 0x9ec2a0, 0xe6f4a8),
    Spec(Form::Compass, 0x397d82, 0x71c8b3, 0xaafaec),
    Spec(Form::Cage, 0x9a493c, 0xf18460, 0xffd49d),
    Spec(Form::Crook, 0x545277, 0x9392bf, 0xeacaff),
    Spec(Form::Bell, 0x75634a, 0xbfae7a, 0xeeebb2),
    Spec(Form::Loom, 0x725580, 0xb88cc0, 0xfcc3f5),
    Spec(Form::Orrery, 0x43615f, 0x82b1a2, 0xa5ffe3),
    Spec(Form::Wheel, 0x515e7b, 0x8aa7c7, 0xa8ddff),
    Spec(Form::Tripod, 0x93644b, 0xe6a16c, 0xffc7a6),
    Spec(Form::Fork, 0x48807a, 0x89c7b9, 0xc0f4e3),
    Spec(Form::FurnaceTwin, 0x825761, 0xc38099, 0xffc4c9),
    Spec(Form::Comet, 0x706342, 0xd4b77a, 0xf7de8a),
    Spec(Form::Kite, 0x3e798f, 0x73c0ca, 0xd9f4f3),
    Spec(Form::Scissor, 0x604873, 0xaa85b8, 0xe9b7ff),
    Spec(Form::Hammer, 0x936447, 0xd3a16d, 0xffffb3),
    Spec(Form::Star, 0x985444, 0xe98e6c, 0xffd47d),
    Spec(Form::Hinge, 0x4a727f, 0x7dbcca, 0xc8ebff),
    Spec(Form::Piston, 0x805562, 0xcd8496, 0xffd0d6),
    Spec(Form::Beacon, 0x4d7862, 0x83b4a1, 0xdaffa6),
    Spec(Form::Wasp, 0x8a6738, 0xd0a361, 0xffe6a1),
    Spec(Form::Anchor, 0x526581, 0x8d9ec8, 0xd2c3ff),
    Spec(Form::Furnace, 0x4f6970, 0x84a8b2, 0xbbf8ed),
    Spec(Form::Foundry, 0x7d5969, 0xbb8b9b, 0xffcede),
    Spec(Form::Halo, 0xa25548, 0xe48c70, 0xffddaa),
    Spec(Form::Crown, 0x655275, 0xbd91ca, 0xffbde7),
    Spec(Form::Reverser, 0x754b68, 0xcf9cbb, 0xfae2f6),
    Spec(Form::Elbow, 0x556a45, 0xb7ca82, 0xe8f8b5),
    Spec(Form::RatchetRail, 0x866140, 0xce9f61, 0xf4d06f),
    Spec(Form::CandleCup, 0x66536e, 0xa093ae, 0xffa680),
    Spec(Form::SlabDriver, 0x77574e, 0xc28666, 0xffd0a3),
    Spec(Form::SplitCrest, 0x476477, 0x9bc6cb, 0xbff5f2),
    Spec(Form::EdgeGuide, 0x4d7269, 0x7dbeb0, 0xbef5e2),
    Spec(Form::CanvasWing, 0x88634d, 0xc49772, 0xe9ddbc),
    Spec(Form::BraceMast, 0x517679, 0x91c9c4, 0xb8eee3),
    Spec(Form::SignalBell, 0x864b53, 0xca8a81, 0xffc388),
    Spec(Form::RudderFork, 0x536e57, 0x94b485, 0xc0edab),
    Spec(Form::SplitPhase, 0x486382, 0x809ed4, 0xb6d8f8),
    Spec(Form::Scriber, 0x815572, 0xc37a9e, 0xffb3d9),
    Spec(Form::LanternRail, 0x6c6949, 0xb5ad71, 0xf1efaa),
    Spec(Form::Switchboard, 0x664878, 0xb88ac1, 0xdfbffb),
    Spec(Form::Dampener, 0x754b43, 0xb67c6c, 0xedaa91),
    Spec(Form::CounterPod, 0x795c45, 0xbe9167, 0xfdd09e),
    Spec(Form::SweptBridge, 0x49685c, 0x89bd9e, 0xb0e8b7),
    Spec(Form::WaterClock, 0x776549, 0xc9b282, 0xf6e6a2),
    Spec(Form::Ratline, 0x446781, 0x8cafcd, 0xb9daef),
    Spec(Form::PlumbBar, 0x4f6c67, 0x89b6a7, 0xd4ead5),
    Spec(Form::ThreadSpool, 0x775368, 0xbe82a9, 0xf4b4cf),
    Spec(Form::ArcTongs, 0x685473, 0xb59bc6, 0xe0c7f2),
    Spec(Form::DockFlag, 0x3b6872, 0x7bbac3, 0xb8f1ed),
    Spec(Form::PhotoGate, 0x786050, 0xbfa782, 0xfdddab),
    Spec(Form::PryLug, 0x754943, 0xbd8071, 0xe3aa91),
    Spec(Form::ShadowVeil, 0x504264, 0x8c75ab, 0xbdabe2),
    Spec(Form::WarningLamp, 0x887146, 0xc7b171, 0xffecac),
    Spec(Form::BodyReel, 0x41696c, 0x78b0b4, 0xb1e9e1),
    Spec(Form::SplitBrace, 0x56684d, 0x93ad87, 0xd7ebc1),
    Spec(Form::WindVane, 0x496575, 0x8cbdcf, 0xc2e5f0),
    Spec(Form::TeeSocket, 0x765667, 0xb1809b, 0xe6b0ce),
    Spec(Form::HarmonicFork, 0x765075, 0xb889bf, 0xe7beef),
    Spec(Form::EchoDish, 0x4a6179, 0x86a9cc, 0xc3ddf8),
    Spec(Form::FarSounder, 0x486f65, 0x86bdab, 0xc3eed5),
    Spec(Form::BeatClock, 0x826745, 0xc8a16a, 0xf5d990),
    Spec(Form::FeltMute, 0x565473, 0x9b90bb, 0xccc1ea),
    Spec(Form::BatonRail, 0x834f49, 0xc47a71, 0xf3a59b),
    Spec(Form::CeramicPincer, 0x7d654a, 0xbf966d, 0xf3cca3),
    Spec(Form::TwinChord, 0x3f6570, 0x7fabb6, 0xc3e6e9),
    Spec(Form::InsulatorCap, 0x547365, 0x90b9a2, 0xd4edc8),
    Spec(Form::ReplyYoke, 0x805047, 0xbc806d, 0xe9aa91),
    Spec(Form::DashShunt, 0x436d80, 0x81b3c9, 0xbbe8f5),
    Spec(Form::RecoveryDial, 0x77567f, 0xb484be, 0xe6b8eb),
    Spec(Form::ScreenHalter, 0x55774f, 0x92be80, 0xccecae),
    Spec(Form::ChannelScoop, 0x3e6d6d, 0x76b8b2, 0xa9e6d7),
    Spec(Form::LaneGauge, 0x78534a, 0xc48e79, 0xe5b69d),
    Spec(Form::TriggerSpring, 0x654e7b, 0x9a83b1, 0xd6c3ef),
    Spec(Form::SpokedHub, 0x5d6b79, 0x9fb4c2, 0xe5d4ab),
    Spec(Form::OfferingCup, 0x695166, 0xb58cae, 0xedbbd5),
    Spec(Form::Harmonica, 0x3b6369, 0x78abb3, 0xbce8e2),
    Spec(Form::FuseTongs, 0x865447, 0xc29171, 0xfae1a3),
    Spec(Form::RatchetPick, 0x575165, 0x9e91bb, 0xffd7a8),
    Spec(Form::ScreenRail, 0x677d4e, 0xa6bc82, 0xe0f0ae),
    Spec(Form::LeashHook, 0x4b666e, 0x81adb5, 0xbedde3),
    Spec(Form::LateralJack, 0x815d48, 0xcd9d79, 0xffbc9f),
    Spec(Form::ScrewJack, 0x7d6750, 0xbba58e, 0xe7d6b4),
    Spec(Form::FuseProng, 0x764a53, 0xba7883, 0xfbb0a4),
    Spec(Form::SteeringNozzle, 0x4d697d, 0x85a7bf, 0xb6ebf2),
    Spec(Form::RecoveryScale, 0x675973, 0xa991b5, 0xefd1d7),
    Spec(Form::ThrustPlate, 0x506961, 0x91b4a6, 0xc0edb7),
    Spec(Form::SprintSaddle, 0x6e5550, 0xba8f78, 0xf4bf95),
    Spec(Form::KeyChamber, 0x536785, 0x8dadd1, 0xd9edaf),
    Spec(Form::SalvageGrip, 0x5e684e, 0xa5b894, 0xeff3ba),
    Spec(Form::AnchorClaw, 0x535c76, 0x91a4c1, 0xd4edba),
    Spec(Form::ListeningBell, 0x74526b, 0xb785a8, 0xf4b1ce),
    Spec(Form::RelayCapsule, 0x556f56, 0x91bd8d, 0xe7f9b5),
    Spec(Form::EarlyCatch, 0x775d48, 0xbc9675, 0xeed8a2),
    Spec(Form::SpellGlass, 0x4e677a, 0x79b0c5, 0xaef2f6),
    Spec(Form::LeadingScope, 0x5d5875, 0x9e96c4, 0xe4d6f6),
    Spec(Form::DriftFins, 0x7b563f, 0xc59171, 0xffc798),
    Spec(Form::ConeCradle, 0x65504e, 0xb48375, 0xffaa80),
    Spec(Form::SplayFork, 0x705b69, 0xb491ad, 0xefc4de),
    Spec(Form::WarningPlate, 0x766145, 0xbba17c, 0xffda95),
    Spec(Form::WaypointWire, 0x4e686b, 0x89bbba, 0xbaede9),
    Spec(Form::DashBracket, 0x675476, 0xae90c3, 0xe4ccff),
    Spec(Form::ParryReceipt, 0x5b735f, 0xa2c6aa, 0xe0f8c2),
    Spec(Form::RewindClock, 0x48647e, 0x86a8c1, 0xccecfb),
    Spec(Form::PivotLatch, 0x785754, 0xbd8a85, 0xffbaaa),
    Spec(Form::DefectorLens, 0x5d6276, 0x969dc9, 0xdcc1f3),
    Spec(Form::VentedWinch, 0x4e6f71, 0x81b3b6, 0xbcf6e9),
    Spec(Form::CartRoller, 0x725a46, 0xbc987a, 0xf5d19f),
    Spec(Form::BootSpur, 0x665976, 0xa396c4, 0xe7d0f5),
    Spec(Form::HalfSpindle, 0x715553, 0xba8580, 0xf6b3a5),
    Spec(Form::LiningChamber, 0x5f765b, 0x9ec299, 0xe1f3b8),
    Spec(Form::OffsetRails, 0x596979, 0x94adbe, 0xc8e2f2),
    Spec(Form::BackCrank, 0x79573e, 0xb88b6b, 0xfcc994),
    Spec(Form::OpposedJaws, 0x5c687b, 0xa0b0cd, 0xd1c5ef),
    Spec(Form::FoldingScissor, 0x647456, 0x9fbd93, 0xd8f5bc),
    Spec(Form::ArcSilk, 0x6c5378, 0xaa87bb, 0xe5c4f7),
    Spec(Form::RightAngle, 0x725d46, 0xbfa07c, 0xf5dda4),
    Spec(Form::MirrorStitch, 0x506779, 0x8ba9c1, 0xc3e1f8),
    Spec(Form::TriplePunch, 0x775353, 0xb98989, 0xf6b4ae),
    Spec(Form::FunnelCrown, 0x566d66, 0x8eb7ad, 0xc1eddf),
    Spec(Form::CatchHandle, 0x645b77, 0xa69bc6, 0xe5d8f7),
    Spec(Form::SteamGauge, 0x775842, 0xbb8f70, 0xffcb9d),
    Spec(Form::PlatedSlide, 0x566879, 0x96aebf, 0xd2e3f5),
    Spec(Form::KernelFunnel, 0x75724d, 0xb8b484, 0xf3edb3),
    Spec(Form::CornerBar, 0x6d5263, 0xb286a2, 0xf6bfd6),
    Spec(Form::DryFin, 0x765c44, 0xbd9a75, 0xffcd99),
    Spec(Form::DecoyLantern, 0x51697b, 0x8faebf, 0xd3eafb),
    Spec(Form::GuardCase, 0x5d735e, 0xa0bd9f, 0xdeefb8),
    Spec(Form::CartTiller, 0x775756, 0xbf908c, 0xf8baae),
    Spec(Form::TurnSocket, 0x5f587a, 0xa197c4, 0xdfcff5),
    Spec(Form::PauseCage, 0x526b79, 0x8eafc0, 0xcbebf7),
    Spec(Form::OrbitSeal, 0x6e5678, 0xb392c2, 0xefcfef),
    Spec(Form::IceBasin, 0x4c7078, 0x88b9c5, 0xc4f5fa),
    Spec(Form::BrakeShoe, 0x6d634e, 0xb5a187, 0xf2ddae),
    Spec(Form::ValveHarness, 0x775750, 0xb9897d, 0xf7b5a5),
    Spec(Form::StampedDie, 0x5d755f, 0x9ebda1, 0xdeedbc),
    Spec(Form::SchoolLens, 0x655e78, 0xa49bc5, 0xdfd2f1),
    Spec(Form::FatigueRails, 0x7a5c43, 0xbe9576, 0xffd09e),
    Spec(Form::CoalTong, 0x80594e, 0xbe887a, 0xffb58e),
    Spec(Form::SweepComb, 0x5b6d77, 0x97adbb, 0xd6e8f2),
    Spec(Form::EchoSleeve, 0x6e5874, 0xac90bc, 0xe9caeb),
    Spec(Form::RimRail, 0x765e4c, 0xb79a84, 0xf6dcb0),
    Spec(Form::ChokeRack, 0x526d67, 0x8bb5ad, 0xbef0d9),
    Spec(Form::EdgeClamp, 0x6c617b, 0xaa9bc7, 0xe2d3f3),
    Spec(Form::RearSpokes, 0x755650, 0xbf8982, 0xfbbc9d),
    Spec(Form::ReloadPointer, 0x53677e, 0x92a9c8, 0xc8dfff),
    Spec(Form::DistrictPrism, 0x646277, 0xa19dc3, 0xe3d6f5),
    Spec(Form::RakeTeeth, 0x785a4b, 0xbd9380, 0xffc4a1),
    Spec(Form::QuietMuzzle, 0x4f6a77, 0x8eb1bf, 0xccedf7),
    Spec(Form::HollowYoke, 0x62715c, 0xa2b99b, 0xd9efbe),
    Spec(Form::RingBowl, 0x74586a, 0xb68fa9, 0xf3c4e3),
    Spec(Form::BodyHook, 0x6f5f4e, 0xb69f83, 0xf3d7aa),
    Spec(Form::CornerSight, 0x536a77, 0x91afbe, 0xcde4f4),
    Spec(Form::TangentDial, 0x68577d, 0xa998ce, 0xe4d4ff),
    Spec(Form::TripletCam, 0x4d6e62, 0x8cb8a7, 0xbcf1dd),
    Spec(Form::FootCrossBar, 0x765e47, 0xba9e74, 0xffe0aa),
    Spec(Form::FigureEightGuide, 0x73566a, 0xb391a9, 0xf9bfde),
    Spec(Form::WakeGroove, 0x4f6578, 0x92b5cf, 0xb4dbf4),
    Spec(Form::PivotPetals, 0x79594d, 0xb98a76, 0xf1bba2),
    Spec(Form::CrossVane, 0x696e54, 0xabb68c, 0xe5eab8),
    Spec(Form::SpeedShuttle, 0x5a587b, 0xa49bbb, 0xd1c8f3),
    Spec(Form::SightReed, 0x496e75, 0x79b4be, 0xadebf1),
    Spec(Form::CrossCant, 0x4d6e62, 0x8cb8a7, 0xf7cdae),
    Spec(Form::TriageGlasses, 0x765e47, 0xba9e74, 0xb8e7cb),
    Spec(Form::ReturnSpigot, 0x73566a, 0xb391a9, 0xf6d99d),
    Spec(Form::ScoredHinge, 0x4f6578, 0x92b5cf, 0xd8cdf7),
    Spec(Form::OpenShutter, 0x79594d, 0xb98a76, 0xaae5ee),
    Spec(Form::PagingEscapement, 0x696e54, 0xabb68c, 0xebc8eb),
    Spec(Form::VeinFork, 0x5a587b, 0xa49bbb, 0xf4bbad),
    Spec(Form::BeveledSpout, 0x496e75, 0x79b4be, 0xc9efab),
    Spec(Form::StapleCaliper, 0x706456, 0xad9d85, 0xf3deb8),
    Spec(Form::SeamedSleeve, 0x795d58, 0xb8918a, 0xffb8ab),
    Spec(Form::RibbedCone, 0x4f6963, 0x84ab9d, 0xbcf3d7),
    Spec(Form::DuplexCrown, 0x536777, 0x8ca8c0, 0xb4dbf7),
    Spec(Form::RailPointer, 0x615b77, 0xa19bbe, 0xddd0ff),
    Spec(Form::MirrorLever, 0x686c4a, 0xa5aa79, 0xe5edb0),
    Spec(Form::TellFuse, 0x765a45, 0xbf9674, 0xffd09e),
    Spec(Form::RecoveryLatch, 0x526b74, 0x87afba, 0xbaeaf0),
];

#[path = "ranged_profile_refinement.rs"]
mod ranged_profile_refinement;
#[path = "ranged_aux_art.rs"]
mod ranged_aux_art;
#[path = "ranged_aux_art_ensemble.rs"]
mod ranged_aux_art_ensemble;
#[path = "ranged_aux_art_ballistic.rs"]
mod ranged_aux_art_ballistic;
#[path = "ranged_aux_art_flight.rs"]
mod ranged_aux_art_flight;
#[path = "ranged_aux_art_machine.rs"]
mod ranged_aux_art_machine;
#[path = "ranged_aux_art_gear.rs"]
mod ranged_aux_art_gear;
#[path = "ranged_aux_art_next.rs"]
mod ranged_aux_art_next;
#[path = "ranged_spell_conduit_art.rs"]
mod ranged_spell_conduit_art;
#[path = "ranged_treadwork_art.rs"]
mod ranged_treadwork_art;
#[path = "ranged_signal_art.rs"]
mod ranged_signal_art;
#[path = "ranged_threadwork_art.rs"]
mod ranged_threadwork_art;
#[path = "ranged_clearance_art.rs"]
mod ranged_clearance_art;
#[path = "ranged_conduit_next_art.rs"]
mod ranged_conduit_next_art;
#[path = "ranged_tech_rack_art.rs"]
mod ranged_tech_rack_art;
#[path = "ranged_guardrails_art.rs"]
mod ranged_guardrails_art;
#[path = "ranged_foundry_primer_art.rs"]
mod ranged_foundry_primer_art;
#[path = "ranged_apprentice_art.rs"]
mod ranged_apprentice_art;
#[path = "ranged_rescue_art.rs"]
mod ranged_rescue_art;
fn legacy_stamp(mut s: &mut Stamp, id: usize, tick: u32) {
    let Spec(form,base,hi,glow)=sparkshaft::delve::ranged_stormwork::index(id)
        .map(stormwork_art::spec).unwrap_or(SPECS[id.min(SPECS.len()-1)]);
    s.plate(-2, 1, 6, 6, STEEL, EDGE);
    s.box_at(7, 0, 15, 3, 0x4a4155);
    s.plate(0, -3, 13, 7, base, hi);
    s.box_at(1, 0, 2, 2, glow);
    s.box_at(5, -1, 1, 1, BOLT);
    let lamp = if (tick / 11 + id as u32) % 4 == 3 {
        hi
    } else {
        glow
    };
    let barrel = |s: &mut Stamp, x, y, w, h| s.plate(x, y, w, h, STEEL, EDGE);
    use Form::*;
    match form {
        Storm(i) => stormwork_art::carve(&mut s, i, base, hi, glow),
        Relay => {
            s.plate(8, -5, 9, 10, base, hi);
            barrel(&mut s, 16, -2, 9, 5);
            s.box_at(20, -1, 2, 3, lamp);
        }
        Fan => {
            s.plate(7, -4, 9, 9, base, hi);
            for y in [-7, -2, 3] {
                barrel(&mut s, 13, y, 10, 4);
                s.box_at(20, y + 1, 2, 2, lamp);
            }
        }
        Drill => {
            s.spindle(10, 0, 5, base, lamp);
            for (x, y, w) in [(13, -4, 5), (18, -3, 5), (22, -2, 5), (26, -1, 3)] {
                barrel(&mut s, x, y, w, 1 - y * 2);
            }
            s.box_at(20, 0, 5, 1, lamp);
        }
        Hooks => {
            barrel(&mut s, 9, -2, 11, 5);
            for y in [-6, 3] {
                s.plate(17, y, 10, 4, base, hi);
            }
            s.box_at(25, -3, 2, 2, hi);
            s.box_at(25, 1, 2, 2, hi);
            s.box_at(23, 0, 3, 1, lamp);
        }
        Piston => {
            s.plate(6, -6, 9, 11, base, hi);
            barrel(&mut s, 12, -3, 8, 7);
            s.plate(19, -4, 6, 9, base, hi);
            s.box_at(25, 0, 3, 2, lamp);
            s.box_at(8, -8, 3, 2, INK);
        }
        Wheel => {
            s.spindle(13, 0, 7, base, lamp);
            barrel(&mut s, 18, 0, 10, 4);
            s.box_at(12, -7, 3, 1, hi);
            s.box_at(25, 1, 2, 2, lamp);
        }
        Fork => {
            s.plate(8, -2, 9, 5, base, hi);
            for y in [-5, 3] {
                s.line(16, 0, 25, y, 3, INK);
                s.line(17, 1, 25, y + 1, 1, hi);
                s.box_at(25, y, 3, 3, lamp);
            }
        }
        Furnace => {
            s.plate(6, -7, 12, 13, base, hi);
            for x in [9, 12, 15] {
                s.box_at(x, -5, 1, 8, lamp);
            }
            barrel(&mut s, 17, -4, 8, 9);
            s.box_at(24, -6, 2, 11, INK);
        }
        Orrery => {
            s.spindle(10, -1, 5, base, lamp);
            s.spindle(18, -3, 5, base, lamp);
            s.line(11, 2, 25, 5, 3, INK);
            s.box_at(22, 4, 4, 2, hi);
        }
        Hinge => {
            s.plate(7, -3, 9, 7, base, hi);
            s.spindle(14, 2, 4, base, lamp);
            s.line(15, 1, 24, -6, 4, INK);
            s.line(15, 2, 25, -5, 2, EDGE);
            s.box_at(25, -6, 3, 3, lamp);
        }
        Tripod => {
            s.plate(7, -5, 9, 10, base, hi);
            s.line(10, 1, 15, 7, 3, INK);
            s.line(15, 2, 20, 7, 3, INK);
            barrel(&mut s, 15, -3, 11, 5);
            s.box_at(24, -2, 2, 3, lamp);
        }
        Loom => {
            barrel(&mut s, 9, -5, 17, 3);
            barrel(&mut s, 9, 4, 17, 3);
            s.box_at(24, -4, 2, 9, EDGE);
            for x in [12, 16, 20] {
                s.box_at(x, -2, 1, 6, lamp);
            }
        }
        Anchor => {
            s.spindle(10, 0, 5, base, lamp);
            barrel(&mut s, 15, -1, 8, 4);
            s.plate(21, -7, 5, 15, base, hi);
            s.box_at(23, -5, 4, 2, lamp);
            s.box_at(23, 4, 4, 2, lamp);
        }
        Comet => {
            s.plate(4, -5, 12, 10, base, hi);
            s.line(11, -4, 26, -1, 3, INK);
            s.line(11, 3, 26, 0, 3, INK);
            s.line(14, -2, 25, 0, 2, hi);
            s.box_at(26, -1, 3, 3, lamp);
        }
        Compass => {
            s.spindle(14, 0, 8, base, lamp);
            for (x, y) in [(13, -9), (13, 8), (5, -1), (22, -1)] {
                s.box_at(x, y, 3, 2, hi);
            }
            barrel(&mut s, 20, -2, 7, 5);
        }
        Bell => {
            s.plate(7, -2, 10, 5, base, hi);
            for (x, y, h) in [(16, -3, 7), (19, -4, 9), (22, -6, 13), (25, -7, 15)] {
                barrel(&mut s, x, y, 4, h);
            }
            s.box_at(27, -5, 1, 11, glow);
        }
        Loomwheel => {
            barrel(&mut s, 7, -1, 19, 4);
            for x in [10, 16, 22] {
                s.spindle(x, 0, 4, base, lamp);
            }
            s.box_at(26, 0, 2, 2, hi);
        }
        Reed => {
            s.plate(7, -3, 7, 9, base, hi);
            for (x, y) in [(14, -7), (18, -4), (22, -1)] {
                s.line(11, 0, x, y, 3, INK);
                barrel(&mut s, x, y, 6, 3);
                s.box_at(x + 4, y + 1, 2, 1, lamp);
            }
        }
        Cage => {
            s.plate(6, -3, 8, 8, base, hi);
            s.spindle(18, 0, 6, base, lamp);
            for y in [-7, 6] {
                barrel(&mut s, 11, y, 16, 3);
            }
            s.box_at(24, -6, 2, 13, EDGE);
        }
        Kite => {
            s.plate(5, -2, 10, 7, base, hi);
            s.line(12, 0, 19, -7, 3, INK);
            s.line(19, -7, 27, 0, 3, INK);
            s.line(12, 0, 19, 6, 3, INK);
            s.line(19, 6, 27, 0, 3, INK);
            s.disc(19, 0, 3, lamp);
        }
        FurnaceTwin => {
            for y in [-7, 1] {
                s.plate(7, y, 12, 7, base, hi);
                barrel(&mut s, 17, y + 2, 9, 4);
                s.box_at(12, y + 2, 3, 2, lamp);
            }
            s.box_at(21, -1, 3, 3, hi);
        }
        Crook => {
            s.spindle(11, 0, 4, base, lamp);
            s.line(14, 1, 24, 3, 4, INK);
            s.line(23, 3, 26, -6, 4, INK);
            s.line(15, 2, 25, 4, 2, hi);
            s.line(25, 4, 27, -5, 2, hi);
            s.box_at(26, -6, 3, 3, lamp);
        }
        Hammer => {
            barrel(&mut s, 9, -2, 14, 5);
            s.plate(19, -8, 7, 16, base, hi);
            s.box_at(25, -6, 3, 12, INK);
            s.box_at(25, -4, 2, 8, lamp);
        }
        Beacon => {
            s.plate(6, -2, 15, 6, base, hi);
            s.plate(12, -8, 7, 7, base, hi);
            s.box_at(14, -10, 3, 2, glow);
            barrel(&mut s, 19, -1, 9, 4);
            s.box_at(22, 0, 1, 2, lamp);
        }
        Wasp => {
            s.spindle(12, 0, 5, base, lamp);
            s.line(10, -2, 19, -7, 3, INK);
            s.line(10, 1, 18, 5, 3, INK);
            s.line(10, -1, 19, -6, 1, hi);
            s.line(10, 2, 18, 6, 1, hi);
            barrel(&mut s, 16, -2, 12, 4);
        }
        Star => {
            s.plate(7, -4, 8, 8, base, hi);
            s.spindle(18, 0, 5, base, lamp);
            for (x, y) in [(18, -8), (23, -5), (24, 3), (18, 7)] {
                s.line(18, 0, x, y, 3, INK);
                s.box_at(x, y, 2, 2, hi);
            }
            s.box_at(17, -1, 2, 2, lamp);
        }
        Halo => {
            s.plate(7, -2, 9, 6, base, hi);
            s.disc(20, 0, 8, INK);
            s.disc(20, 0, 7, hi);
            s.disc(20, 0, 5, INK);
            s.disc(20, 0, 4, 0);
            s.box_at(25, -1, 4, 3, lamp);
        }
        Scissor => {
            s.spindle(12, 0, 4, base, lamp);
            s.line(13, -1, 26, 5, 4, INK);
            s.line(13, 2, 26, -6, 4, INK);
            s.line(14, 0, 26, 6, 2, hi);
            s.line(14, 3, 26, -5, 2, hi);
            s.box_at(25, -6, 3, 2, lamp);
        }
        Foundry => {
            s.plate(5, -7, 16, 14, base, hi);
            barrel(&mut s, 20, -4, 8, 9);
            for x in [8, 11, 14, 17] {
                s.box_at(x, -4, 1, 7, lamp);
            }
            s.box_at(5, -9, 4, 2, INK);
            s.box_at(16, -9, 4, 2, INK);
            s.box_at(22, 5, 3, 3, base);
        }
        Crown => {
            s.plate(6, -4, 15, 8, base, hi);
            for (x, y) in [(11, -8), (16, -10), (21, -7)] {
                s.line(12, 0, x, y, 3, INK);
                s.box_at(x, y, 3, 2, lamp);
            }
            s.spindle(22, 1, 6, base, lamp);
            barrel(&mut s, 25, 0, 4, 4);
        }
        Reverser => {
            s.line(4, -5, 23, -5, 4, INK);
            s.line(5, 5, 22, 5, 4, INK);
            s.line(7, -4, 22, -4, 1, hi);
            s.line(7, 6, 22, 6, 1, hi);
            s.spindle(12, 1, 7, base, lamp);
            s.disc(24, 1, 5, STEEL);
            s.disc(24, 1, 3, INK);
            s.box_at(25, 0, 2, 2, lamp);
        }
        Elbow => {
            s.plate(9, -5, 8, 10, base, hi);
            s.line(14, -3, 19, -7, 5, INK);
            s.line(16, -2, 21, -6, 3, hi);
            s.plate(18, -8, 11, 7, base, hi);
            s.plate(19, 3, 5, 4, STEEL, EDGE);
            s.box_at(26, -5, 3, 2, lamp);
        }
        RatchetRail => {
            s.plate(10, -4, 17, 8, base, hi);
            for (x, height) in [(10, 3), (14, 4), (18, 5), (22, 6)] {
                s.plate(x, -4 - height, 3, height + 1, STEEL, lamp);
                s.micro(x * Q + 1, 13, 2, 7, tint(base, INK));
            }
            s.line(10, 6, 24, 2, 2, hi);
        }
        CandleCup => {
            s.plate(9, 2, 13, 5, base, hi);
            s.box_at(10, -7, 12, 8, 0x443442);
            s.plate(11, -6, 10, 8, 0x8b5250, hi);
            s.line(16, -1, 17, -5, 2, lamp);
            s.box_at(12, -9, 8, 2, STEEL);
            s.plate(23, -1, 5, 4, STEEL, EDGE);
            s.micro(15 * Q, -31, 9, 3, BOLT);
        }
        SlabDriver => {
            s.plate(9, -6, 11, 12, base, hi);
            s.plate(18, -9, 10, 18, STEEL, EDGE);
            s.plate(23, -8, 5, 16, base, hi);
            s.micro(25 * Q, -24, 3, 47, lamp);
            for y in [-5, -1, 3] {
                s.box_at(20, y, 2, 1, INK);
            }
        }
        SplitCrest => {
            s.spindle(14, 0, 5, base, lamp);
            s.line(15, -2, 25, -7, 4, INK);
            s.line(15, 2, 25, 5, 4, INK);
            s.line(17, -1, 26, -6, 2, hi);
            s.line(17, 3, 26, 6, 2, hi);
            s.plate(25, -8, 4, 3, STEEL, lamp);
            s.plate(25, 5, 4, 3, STEEL, lamp);
        }
        EdgeGuide => {
            s.plate(8, -4, 9, 7, base, hi);
            s.plate(15, -2, 14, 4, STEEL, EDGE);
            s.plate(8, 3, 15, 4, base, hi);
            s.line(19, 6, 27, 4, 2, lamp);
            s.plate(16, -7, 4, 4, STEEL, EDGE);
            s.micro(23 * Q, -1, 16, 2, lamp);
        }
        CanvasWing => {
            s.plate(9, -3, 14, 8, base, hi);
            s.line(9, -3, 24, -9, 5, INK);
            s.line(11, -3, 24, -8, 3, hi);
            s.line(9, 3, 24, 8, 4, INK);
            s.line(12, 4, 24, 8, 2, hi);
            for (x, y) in [(14, -5), (18, -6), (21, -7)] {
                s.box_at(x, y, 1, 3, lamp);
            }
            s.plate(22, -1, 6, 4, STEEL, EDGE);
        }
        BraceMast => {
            s.plate(9, -6, 10, 11, base, hi);
            s.line(18, -8, 26, -5, 3, INK);
            s.line(18, 7, 26, 4, 3, INK);
            s.line(25, -4, 25, 4, 3, hi);
            s.line(20, -4, 14, 4, 2, lamp);
            s.plate(19, -1, 10, 3, STEEL, EDGE);
        }
        SignalBell => {
            s.spindle(15, 0, 7, base, lamp);
            s.plate(10, -9, 11, 4, STEEL, EDGE);
            s.plate(23, -2, 5, 5, STEEL, lamp);
            s.line(13, -9, 13, -11, 2, hi);
            s.box_at(16, 5, 6, 3, INK);
        }
        RudderFork => {
            s.plate(9, -3, 11, 7, base, hi);
            s.line(15, 0, 19, -8, 3, STEEL);
            s.line(16, -1, 26, 6, 3, STEEL);
            s.plate(17, -9, 7, 5, base, hi);
            s.plate(24, 4, 5, 5, base, hi);
            s.line(17, 0, 26, -2, 1, lamp);
        }
        SplitPhase => {
            for (x, y) in [(12, -4), (21, 4)] {
                s.spindle(x, y, 5, base, lamp);
            }
            s.line(12, 4, 24, -5, 3, INK);
            s.line(14, 3, 26, -4, 2, hi);
            s.plate(25, -6, 4, 4, STEEL, EDGE);
        }
        Scriber => {
            s.plate(8, -5, 14, 8, base, hi);
            s.line(16, 2, 26, -8, 3, INK);
            s.line(17, 2, 26, -7, 1, lamp);
            s.line(16, 3, 26, 3, 4, STEEL);
            s.line(16, 4, 26, 4, 1, hi);
            s.box_at(24, 3, 4, 2, lamp);
        }
        LanternRail => {
            s.plate(8, 2, 18, 5, STEEL, EDGE);
            s.plate(13, -8, 10, 13, 0x625743, hi);
            s.plate(14, -7, 8, 9, 0xa19357, lamp);
            s.box_at(16, -6, 4, 6, lamp);
            s.box_at(13, -4, 10, 1, INK);
            s.plate(23, -1, 6, 4, STEEL, EDGE);
        }
        Switchboard => {
            s.plate(9, -6, 13, 12, base, hi);
            for (x, y) in [(11, -4), (15, 1), (19, -4)] {
                s.box_at(x, y, 3, 3, INK);
                s.box_at(x + 1, y, 1, 2, lamp);
            }
            s.line(11, -6, 19, -9, 2, STEEL);
            s.line(18, 4, 23, 8, 3, hi);
            s.plate(23, 3, 6, 4, STEEL, EDGE);
        }
        Dampener => {
            s.plate(9, -4, 9, 9, base, hi);
            s.plate(16, -7, 12, 14, STEEL, EDGE);
            for x in [17, 20, 23] {
                s.box_at(x, -6, 1, 11, INK);
                s.box_at(x + 1, -6, 1, 11, hi);
            }
            s.plate(25, -5, 4, 10, base, lamp);
            s.box_at(14, 5, 5, 4, INK);
        }
        CounterPod => {
            s.plate(-4, -6, 10, 12, base, hi);
            s.plate(-3, -7, 3, 14, STEEL, EDGE);
            s.spindle(10, 2, 6, base, lamp);
            s.plate(18, -2, 11, 5, STEEL, EDGE);
            s.micro(19 * Q, -4, 19, 2, lamp);
        }
        SweptBridge => {
            s.plate(8, -6, 9, 10, base, hi);
            s.line(11, -2, 24, -8, 4, INK);
            s.line(12, -1, 25, -7, 2, hi);
            s.line(13, 2, 27, 4, 2, STEEL);
            s.plate(24, -8, 5, 4, base, lamp);
            s.box_at(26, 5, 4, 2, lamp);
        }
        WaterClock => {
            s.plate(11, -9, 10, 4, STEEL, EDGE);
            s.plate(11, 6, 10, 4, STEEL, EDGE);
            for (j, w) in [
                (0, 8),
                (1, 6),
                (2, 4),
                (3, 2),
                (4, 2),
                (5, 4),
                (6, 6),
                (7, 8),
            ] {
                s.box_at(16 - w / 2, -4 + j, w, 1, INK);
                s.box_at(
                    17 - w / 2,
                    -4 + j,
                    (w - 2).max(1),
                    1,
                    if j < 4 { hi } else { lamp },
                );
            }
            s.plate(22, -1, 7, 4, base, hi);
        }
        Ratline => {
            s.plate(9, -2, 12, 7, base, hi);
            s.line(8, -4, 26, -8, 3, STEEL);
            s.line(12, 4, 27, 7, 3, STEEL);
            s.line(11, -3, 26, -7, 1, lamp);
            s.line(14, 5, 27, 8, 1, hi);
            s.plate(24, -3, 5, 8, base, lamp);
        }
        PlumbBar => {
            s.plate(11, -4, 12, 8, base, hi);
            s.line(13, -4, 27, -9, 5, INK);
            s.line(14, -3, 28, -8, 3, hi);
            s.plate(23, -2, 6, 4, STEEL, EDGE);
            s.box_at(20, 4, 2, 5, 0xcfa67d);
            s.box_at(19, 7, 4, 3, lamp);
        }
        ThreadSpool => {
            s.spindle(14, -1, 6, base, lamp);
            s.plate(8, -7, 3, 12, STEEL, EDGE);
            s.plate(19, -7, 3, 12, STEEL, EDGE);
            for y in [-4, -1, 2] {
                s.box_at(10, y, 8, 1, hi);
            }
            s.line(18, 0, 28, 5, 2, INK);
            s.line(18, 0, 28, 5, 1, lamp);
        }
        ArcTongs => {
            s.disc(19, 1, 8, INK);
            s.disc(19, 1, 6, base);
            s.disc(20, 1, 5, 0);
            s.box_at(24, -3, 6, 9, 0);
            s.plate(23, -7, 5, 4, STEEL, lamp);
            s.plate(23, 5, 5, 4, STEEL, lamp);
            s.plate(11, -1, 5, 5, base, hi);
        }
        DockFlag => {
            s.plate(9, 0, 18, 5, base, hi);
            s.plate(20, -9, 3, 17, STEEL, EDGE);
            s.line(20, -8, 27, -4, 3, INK);
            s.line(21, -7, 27, -3, 2, lamp);
            s.line(20, 6, 16, 8, 2, hi);
            s.line(21, 6, 25, 8, 2, hi);
            s.plate(26, -1, 4, 5, STEEL, EDGE);
        }
        PhotoGate => {
            s.plate(10, -8, 9, 15, base, hi);
            s.plate(12, -6, 5, 11, STEEL, EDGE);
            for y in [-5, -1, 3] {
                s.box_at(13, y, 3, 1, lamp);
            }
            s.line(18, -4, 26, -1, 2, hi);
            s.line(18, 4, 26, 2, 2, hi);
            s.plate(25, 0, 4, 3, STEEL, EDGE);
        }
        PryLug => {
            s.plate(10, -2, 14, 7, base, hi);
            s.line(16, 3, 25, 7, 4, INK);
            s.line(17, 4, 26, 8, 1, hi);
            s.plate(22, -5, 4, 15, STEEL, EDGE);
            s.box_at(25, -2, 5, 2, lamp);
        }
        ShadowVeil => {
            s.line(9, -6, 24, -9, 3, INK);
            s.line(10, -5, 24, -8, 2, hi);
            s.plate(9, -2, 18, 7, base, hi);
            s.box_at(17, -3, 9, 6, INK);
            s.micro(18 * Q, -4, 24, 3, lamp);
            s.line(20, 4, 26, 7, 2, STEEL);
        }
        WarningLamp => {
            s.plate(8, 1, 19, 5, STEEL, EDGE);
            s.disc(16, -3, 6, INK);
            s.disc(16, -3, 5, base);
            s.disc(16, -4, 3, lamp);
            s.box_at(14, -9, 5, 2, hi);
            s.box_at(12, -3, 10, 1, INK);
            s.plate(24, -1, 5, 5, base, hi);
        }
        BodyReel => {
            s.spindle(11, -1, 5, base, lamp);
            s.spindle(20, 2, 4, base, lamp);
            s.line(10, -5, 23, 5, 1, hi);
            s.box_at(23, 4, 5, 2, INK);
            s.plate(25, 2, 4, 3, STEEL, EDGE);
        }
        SplitBrace => {
            s.plate(10, -6, 10, 12, base, hi);
            for y in [-6, 3] {
                s.plate(18, y, 11, 4, STEEL, EDGE);
                s.box_at(23, y + 1, 4, 1, lamp);
            }
            s.plate(9, 6, 5, 3, STEEL, EDGE);
            s.plate(18, 6, 5, 3, STEEL, EDGE);
        }
        WindVane => {
            s.plate(10, -2, 15, 5, base, hi);
            s.line(15, -2, 25, -9, 3, INK);
            s.line(16, -1, 26, -8, 1, lamp);
            s.line(18, 3, 25, 7, 2, hi);
            s.plate(25, -2, 4, 4, STEEL, EDGE);
        }
        TeeSocket => {
            s.plate(8, -3, 13, 7, base, hi);
            s.plate(18, -8, 6, 17, STEEL, EDGE);
            s.plate(23, -8, 5, 4, base, hi);
            s.plate(23, 4, 5, 4, base, hi);
            s.box_at(21, -1, 4, 3, lamp);
            s.box_at(24, -7, 3, 1, lamp);
            s.box_at(24, 6, 3, 1, lamp);
        }
        HarmonicFork => {
            s.plate(9, -2, 14, 7, base, hi);
            s.line(11, -1, 22, -9, 4, INK);
            s.line(13, -1, 23, -8, 2, hi);
            s.line(11, 3, 22, 6, 3, INK);
            s.line(14, 3, 23, 6, 1, lamp);
            s.plate(23, -9, 6, 4, STEEL, EDGE);
            s.plate(23, 5, 4, 3, STEEL, lamp);
        }
        EchoDish => {
            s.spindle(12, 1, 6, base, lamp);
            s.disc(19, -1, 7, INK);
            s.disc(19, -1, 6, STEEL);
            s.disc(21, -2, 5, 0);
            s.line(14, 1, 25, -5, 2, hi);
            s.box_at(25, -6, 4, 2, lamp);
            s.plate(16, 6, 7, 3, base, hi);
        }
        FarSounder => {
            s.plate(9, -4, 14, 8, base, hi);
            s.line(11, -4, 16, -9, 3, INK);
            s.line(12, -4, 17, -8, 1, lamp);
            s.box_at(16, -9, 6, 2, STEEL);
            for (x, w) in [(20, 4), (24, 3), (27, 3)] {
                s.plate(x, -2, w, 5, STEEL, EDGE);
                s.box_at(x, 0, 1, 1, lamp);
            }
        }
        BeatClock => {
            s.plate(9, 2, 19, 5, STEEL, EDGE);
            s.spindle(11, -2, 5, base, lamp);
            s.spindle(21, -1, 7, base, lamp);
            s.line(12, -7, 22, -6, 2, hi);
            s.box_at(24, -7, 3, 2, lamp);
            s.plate(26, -2, 4, 5, STEEL, EDGE);
        }
        FeltMute => {
            s.plate(8, -5, 12, 10, base, hi);
            s.plate(16, -8, 8, 14, STEEL, EDGE);
            s.plate(22, -6, 7, 11, base, hi);
            for x in [17, 20, 23, 26] {
                s.box_at(x, -3, 1, 6, INK);
            }
            s.box_at(27, -1, 3, 3, lamp);
        }
        BatonRail => {
            s.plate(10, -2, 12, 8, base, hi);
            s.line(11, -1, 27, -8, 3, INK);
            s.line(12, 0, 28, -7, 1, lamp);
            s.box_at(24, -8, 5, 2, STEEL);
            s.plate(22, 4, 7, 5, STEEL, EDGE);
            s.box_at(22, 7, 7, 1, hi);
        }
        CeramicPincer => {
            s.plate(9, -4, 11, 8, base, hi);
            s.line(15, -3, 27, -6, 4, INK);
            s.line(15, 3, 27, 5, 4, INK);
            s.line(16, -2, 28, -5, 2, 0xdfd2ba);
            s.line(16, 4, 28, 6, 2, 0xdfd2ba);
            s.box_at(24, 0, 3, 2, lamp);
        }
        TwinChord => {
            s.plate(7, -3, 13, 9, base, hi);
            s.line(12, -5, 26, 6, 4, INK);
            s.line(12, 5, 26, -6, 4, INK);
            s.line(13, -4, 26, 7, 2, hi);
            s.line(13, 6, 26, -5, 2, hi);
            s.spindle(20, 1, 4, base, lamp);
            s.box_at(26, -6, 4, 2, lamp);
        }
        InsulatorCap => {
            s.plate(9, -6, 9, 12, base, hi);
            s.plate(16, -9, 10, 17, STEEL, EDGE);
            s.plate(18, -7, 7, 14, base, hi);
            for y in [-5, -1, 3] {
                s.box_at(20, y, 4, 1, lamp);
            }
            s.plate(25, -3, 4, 6, STEEL, EDGE);
        }
        ReplyYoke => {
            s.line(4, -4, 12, -9, 3, INK);
            s.line(4, -3, 12, -8, 2, hi);
            s.line(7, 4, 18, 8, 3, STEEL);
            s.spindle(15, 1, 6, base, lamp);
            s.line(18, -3, 27, -6, 3, INK);
            s.box_at(26, -5, 4, 2, lamp);
        }
        DashShunt => {
            s.plate(8, -5, 15, 10, base, hi);
            s.line(11, -5, 19, -9, 3, INK);
            s.line(12, -5, 20, -8, 2, lamp);
            s.line(16, 3, 24, 7, 3, STEEL);
            s.plate(22, 5, 6, 4, base, hi);
            s.plate(25, -2, 5, 4, STEEL, EDGE);
        }
        RecoveryDial => {
            s.plate(8, -3, 19, 7, base, hi);
            s.spindle(15, -4, 6, base, lamp);
            s.line(9, 4, 24, 7, 2, INK);
            s.box_at(20, 6, 5, 2, lamp);
            s.plate(24, -1, 5, 3, STEEL, EDGE);
        }
        ScreenHalter => {
            s.disc(19, 1, 8, INK);
            s.disc(20, 1, 7, base);
            s.disc(20, 1, 4, 0);
            s.box_at(23, -2, 7, 6, 0);
            s.plate(10, -6, 5, 13, base, hi);
            s.plate(25, -6, 4, 3, STEEL, lamp);
            s.plate(25, 4, 4, 3, STEEL, lamp);
        }
        ChannelScoop => {
            s.plate(8, 1, 15, 5, base, hi);
            s.line(13, -3, 26, -8, 4, INK);
            s.line(14, -2, 27, -7, 2, hi);
            s.line(18, 3, 27, 6, 3, STEEL);
            s.box_at(26, 6, 4, 2, lamp);
            s.line(15, -2, 27, 1, 1, lamp);
        }
        LaneGauge => {
            s.plate(8, -2, 12, 6, base, hi);
            s.plate(16, -4, 13, 3, STEEL, EDGE);
            s.plate(18, 2, 11, 3, STEEL, EDGE);
            s.box_at(21, -2, 2, 6, base);
            s.box_at(27, -4, 3, 1, lamp);
            s.box_at(27, 4, 3, 1, lamp);
            s.line(9, 4, 17, 8, 2, INK);
        }
        SpokedHub => {
            s.spindle(11, -1, 7, base, hi);
            for (x, y) in [(9, -8), (12, 5), (5, 1), (16, -5)] {
                s.plate(x, y, 3, 3, STEEL, glow);
            }
            s.plate(18, -2, 10, 5, base, hi);
        }
        OfferingCup => {
            s.plate(7, -4, 10, 9, base, hi);
            s.line(14, -4, 25, -8, 2, hi);
            s.line(14, 4, 25, 8, 2, hi);
            s.plate(24, -8, 4, 4, base, glow);
            s.plate(24, 5, 4, 4, base, glow);
            s.box_at(19, -1, 4, 3, glow);
        }
        Harmonica => {
            s.plate(4, -5, 22, 10, base, hi);
            for x in [8, 12, 16, 20] {
                s.plate(x, -8, 3, 11, STEEL, EDGE);
                s.box_at(x + 1, -6, 1, 7, glow);
            }
            s.plate(25, -4, 4, 7, base, hi);
        }
        FuseTongs => {
            s.spindle(10, 4, 5, base, hi);
            s.line(12, 0, 22, -6, 3, INK);
            s.line(12, 0, 22, 5, 3, INK);
            s.line(13, 0, 22, -6, 1, hi);
            s.line(13, 1, 22, 5, 1, hi);
            s.plate(22, -6, 5, 3, base, glow);
            s.plate(22, 5, 5, 3, base, glow);
        }
        RatchetPick => {
            s.plate(4, -6, 8, 11, base, hi);
            s.plate(12, -3, 9, 7, STEEL, EDGE);
            for k in 0..3 {
                s.plate(18 + k * 3, -2 - k, 3, 6, base, hi);
            }
            s.box_at(27, -2, 2, 2, glow);
        }
        ScreenRail => {
            s.plate(7, -2, 12, 6, base, hi);
            s.plate(18, -8, 4, 18, STEEL, EDGE);
            s.plate(23, -7, 4, 16, base, hi);
            for y in [-5, -1, 3] {
                s.box_at(19, y, 6, 1, glow);
            }
        }
        LeashHook => {
            s.spindle(11, -3, 5, base, glow);
            s.line(14, -1, 24, 6, 2, hi);
            s.line(24, 6, 28, 3, 2, base);
            s.line(28, 3, 26, 0, 2, glow);
            s.plate(5, 4, 7, 3, STEEL, EDGE);
        }
        ScrewJack => {
            s.plate(8, -7, 13, 4, base, hi);
            s.plate(9, 4, 12, 4, base, hi);
            s.plate(12, -4, 5, 9, STEEL, EDGE);
            for y in [-3, 0, 3] {
                s.box_at(13, y, 4, 1, glow);
            }
            s.plate(22, -3, 7, 7, base, hi);
        }
        FuseProng => {
            s.plate(1, -5, 18, 10, base, hi);
            s.plate(20, -7, 3, 13, STEEL, EDGE);
            s.line(21, -6, 28, -2, 2, hi);
            s.line(21, 4, 28, 0, 2, hi);
            s.box_at(27, -2, 2, 3, glow);
        }
        SteeringNozzle => {
            s.plate(8, -4, 9, 8, base, hi);
            s.line(12, -4, 19, -9, 3, INK);
            s.line(17, -2, 25, -7, 4, base);
            s.line(17, 2, 25, 7, 4, base);
            s.plate(18, -3, 9, 7, STEEL, EDGE);
            s.box_at(25, -1, 3, 3, glow);
        }
        RecoveryScale => {
            s.plate(5, -4, 18, 9, base, hi);
            s.spindle(10, -5, 4, STEEL, glow);
            s.spindle(18, 5, 4, STEEL, hi);
            s.plate(22, -3, 7, 7, base, hi);
            s.box_at(25, -2, 3, 2, glow);
        }
        ThrustPlate => {
            s.plate(2, -6, 6, 13, STEEL, EDGE);
            s.plate(8, -4, 6, 10, base, hi);
            s.plate(14, -2, 11, 6, base, hi);
            s.plate(24, -4, 4, 9, STEEL, EDGE);
            s.micro(22 * Q, -4, 15, 2, glow);
        }
        SprintSaddle => {
            s.plate(3, -1, 10, 5, base, hi);
            s.plate(13, -5, 11, 10, STEEL, EDGE);
            s.line(15, -4, 20, -8, 2, hi);
            s.line(25, -3, 28, -6, 2, glow);
            s.line(22, 4, 26, 8, 2, hi);
            s.box_at(16, -1, 7, 2, glow);
        }
        KeyChamber => {
            s.plate(7, -8, 13, 16, base, hi);
            s.plate(10, -5, 7, 11, STEEL, EDGE);
            s.box_at(12, -4, 2, 8, glow);
            s.box_at(14, 2, 2, 2, glow);
            s.plate(20, -2, 9, 6, base, hi);
        }
        AnchorClaw => {
            s.plate(3, -6, 14, 11, base, hi);
            s.plate(17, -3, 10, 7, STEEL, EDGE);
            s.line(23, -1, 26, -7, 3, INK);
            s.line(23, 2, 26, 7, 2, hi);
            s.box_at(26, -7, 3, 3, glow);
            s.box_at(26, 6, 3, 3, hi);
        }
        ListeningBell => {
            s.plate(5, -3, 13, 7, base, hi);
            s.line(16, -3, 26, -8, 2, hi);
            s.line(16, 3, 26, 7, 2, hi);
            s.plate(25, -8, 4, 16, STEEL, EDGE);
            s.box_at(26, -5, 2, 10, glow);
        }
        RelayCapsule => {
            s.plate(6, -4, 22, 9, base, hi);
            s.spindle(11, -3, 5, STEEL, glow);
            s.spindle(19, 3, 5, STEEL, hi);
            s.line(15, -2, 22, 4, 1, glow);
            s.micro(24 * Q, -3, 12, 2, glow);
        }
        EarlyCatch => {
            s.plate(1, -3, 23, 8, base, hi);
            s.plate(6, -6, 14, 3, STEEL, EDGE);
            s.line(12, 3, 20, 7, 2, hi);
            s.plate(24, -2, 5, 5, STEEL, EDGE);
            s.box_at(21, -1, 3, 3, glow);
        }
        SpellGlass => {
            s.plate(3, -2, 12, 5, base, hi);
            s.line(14, 0, 21, -8, 2, INK);
            s.line(21, -8, 27, 0, 2, hi);
            s.line(27, 0, 21, 8, 2, hi);
            s.line(21, 8, 14, 0, 2, INK);
            s.box_at(19, -3, 4, 7, glow);
            s.box_at(25, -2, 4, 5, base);
        }
        LeadingScope => {
            s.plate(2, -3, 19, 7, base, hi);
            s.plate(10, -7, 9, 3, STEEL, EDGE);
            s.box_at(14, -8, 2, 2, glow);
            s.plate(20, -2, 9, 5, base, hi);
            s.line(20, 2, 27, 6, 2, EDGE);
            s.box_at(26, -1, 3, 2, glow);
        }
        DriftFins => {
            s.plate(4, -3, 23, 7, base, hi);
            s.line(10, -2, 16, -8, 3, INK);
            s.line(10, 3, 16, 8, 2, hi);
            s.plate(16, -8, 5, 4, base, hi);
            s.plate(17, 5, 4, 3, base, hi);
            s.plate(24, -2, 5, 6, STEEL, glow);
        }
        SplayFork => {
            s.plate(3, -3, 16, 7, base, hi);
            s.line(16, -2, 22, -6, 3, hi);
            s.line(16, 2, 22, 7, 3, hi);
            s.plate(22, -7, 7, 3, STEEL, glow);
            s.plate(22, 6, 7, 3, STEEL, glow);
        }
        WarningPlate => {
            s.plate(5, -3, 21, 8, base, hi);
            s.plate(8, -7, 14, 4, STEEL, EDGE);
            for x in [10, 14, 18] {
                s.line(x, -7, x - 2, -4, 1, glow);
            }
            s.plate(24, -4, 5, 9, base, hi);
        }
        WaypointWire => {
            s.spindle(9, -3, 5, base, hi);
            s.plate(13, -2, 14, 5, STEEL, EDGE);
            s.line(14, 3, 21, 7, 1, hi);
            s.line(21, 7, 27, 3, 1, glow);
            s.box_at(26, -1, 3, 3, glow);
        }
        DashBracket => {
            s.plate(3, -4, 16, 9, base, hi);
            s.plate(16, -8, 6, 4, STEEL, EDGE);
            s.plate(16, 5, 6, 4, STEEL, EDGE);
            s.plate(22, -4, 6, 9, base, hi);
            s.box_at(25, -2, 4, 1, glow);
        }
        ParryReceipt => {
            s.plate(5, -4, 22, 9, base, hi);
            for x in [7, 12, 17] {
                s.plate(x, -6, 3, 11, STEEL, EDGE);
                s.box_at(x + 1, 0, 1, 3, glow);
            }
            s.plate(24, -2, 5, 5, base, hi);
        }
        RewindClock => {
            s.spindle(13, 0, 7, base, glow);
            s.plate(20, -3, 9, 7, STEEL, EDGE);
            s.line(8, -1, 4, -6, 2, hi);
            s.box_at(24, -2, 4, 2, hi);
            s.micro(12 * Q, -11, 2, 10, glow);
        }
        PivotLatch => {
            s.plate(4, -4, 14, 9, base, hi);
            s.plate(17, -7, 5, 14, STEEL, EDGE);
            s.line(17, -4, 25, -8, 2, hi);
            s.plate(25, -6, 4, 6, base, glow);
            s.box_at(21, 3, 5, 3, hi);
        }
        VentedWinch => {
            s.spindle(14, 1, 7, base, glow);
            for y in [-4, -1, 2] {
                s.line(12, y, 20, y + 2, 1, hi);
            }
            s.plate(21, -3, 8, 7, STEEL, EDGE);
            s.box_at(25, -1, 3, 2, glow);
        }
        CartRoller => {
            s.plate(3, -5, 20, 10, base, hi);
            s.spindle(8, 4, 4, STEEL, glow);
            s.spindle(18, 4, 4, STEEL, hi);
            s.plate(22, -5, 6, 11, STEEL, EDGE);
            s.box_at(26, -3, 3, 2, glow);
        }
        BootSpur => {
            s.plate(4, -3, 22, 7, base, hi);
            s.plate(10, 1, 7, 7, STEEL, EDGE);
            s.plate(15, 6, 6, 2, base, hi);
            for x in [9, 13, 17] {
                s.box_at(x, -2, 2, 2, glow);
            }
            s.box_at(25, -2, 4, 3, hi);
        }
        HalfSpindle => {
            s.plate(4, -4, 13, 8, base, hi);
            s.spindle(17, 0, 6, STEEL, glow);
            s.line(18, -4, 28, -7, 3, hi);
            s.line(18, 3, 28, 6, 3, hi);
            s.box_at(25, -6, 4, 2, glow);
        }
        LiningChamber => {
            s.plate(3, -3, 9, 6, base, hi);
            s.plate(10, -7, 10, 13, STEEL, EDGE);
            s.plate(12, -5, 6, 9, base, hi);
            s.box_at(15, -2, 3, 4, glow);
            s.plate(20, -2, 9, 5, base, hi);
        }
        OffsetRails => {
            s.plate(4, -3, 11, 6, base, hi);
            s.line(13, -4, 17, -7, 2, STEEL);
            s.line(13, 3, 17, 6, 2, STEEL);
            s.plate(17, -8, 12, 3, base, glow);
            s.plate(17, 6, 12, 3, base, glow);
        }
        BackCrank => {
            s.plate(1, -5, 17, 9, base, hi);
            s.plate(5, -8, 3, 15, STEEL, EDGE);
            s.line(4, -7, 1, -9, 1, glow);
            s.spindle(16, 0, 5, base, hi);
            s.plate(21, -3, 8, 7, STEEL, EDGE);
        }
        FoldingScissor => {
            s.plate(4, -3, 12, 7, base, hi);
            s.line(12, -4, 25, 5, 3, STEEL);
            s.line(12, 4, 25, -5, 3, STEEL);
            s.spindle(19, 0, 4, base, glow);
            s.box_at(25, 5, 4, 2, hi);
            s.box_at(25, -5, 4, 2, glow);
        }
        ArcSilk => {
            s.plate(2, -3, 14, 7, base, hi);
            s.spindle(13, -3, 5, STEEL, glow);
            s.line(16, -3, 23, 0, 3, hi);
            s.line(23, 0, 28, 6, 3, hi);
            s.box_at(26, 5, 3, 3, glow);
        }
        RightAngle => {
            s.plate(3, -3, 15, 8, base, hi);
            s.plate(17, -8, 5, 12, STEEL, EDGE);
            s.plate(20, -8, 8, 4, base, hi);
            s.plate(21, -1, 8, 5, base, hi);
            s.box_at(24, -7, 3, 1, glow);
        }
        MirrorStitch => {
            s.plate(5, -3, 22, 6, base, hi);
            s.line(10, -2, 17, -8, 2, STEEL);
            s.line(10, 2, 17, 8, 2, STEEL);
            s.plate(18, -7, 8, 3, base, glow);
            s.plate(18, 5, 8, 3, base, glow);
        }
        TriplePunch => {
            s.plate(6, -3, 13, 8, base, hi);
            s.spindle(19, -5, 4, STEEL, glow);
            s.spindle(25, 1, 4, STEEL, hi);
            s.spindle(14, 5, 4, base, glow);
        }
        FunnelCrown => {
            s.plate(3, -3, 17, 7, base, hi);
            s.line(17, -2, 24, -8, 3, STEEL);
            s.line(17, 2, 24, 8, 3, STEEL);
            s.plate(25, -7, 4, 14, base, hi);
            s.box_at(26, 0, 3, 2, glow);
        }
        CatchHandle => {
            s.plate(5, -3, 15, 7, base, hi);
            s.spindle(10, 4, 5, STEEL, hi);
            s.line(17, -3, 21, -8, 2, hi);
            s.line(21, -8, 26, -5, 2, glow);
            s.plate(21, -3, 8, 7, STEEL, EDGE);
        }
        PlatedSlide => {
            s.plate(4, -3, 13, 8, base, hi);
            s.plate(16, -8, 6, 17, STEEL, EDGE);
            s.plate(23, -7, 5, 15, base, hi);
            for y in [-4, 0, 4] {
                s.micro(19 * Q, y * Q, 7 * Q, 2, glow);
            }
        }
        KernelFunnel => {
            s.plate(5, -4, 15, 8, base, hi);
            s.spindle(19, 0, 6, base, glow);
            s.plate(23, -5, 5, 11, STEEL, EDGE);
            s.box_at(25, -1, 4, 2, glow);
        }
        CornerBar => {
            s.plate(5, -3, 24, 7, base, hi);
            s.plate(18, -9, 5, 14, STEEL, EDGE);
            s.line(8, 0, 15, -6, 2, hi);
            s.box_at(19, -7, 2, 6, glow);
            s.box_at(25, 0, 4, 2, glow);
        }
        DryFin => {
            s.plate(4, -2, 16, 6, base, hi);
            s.line(13, -1, 21, -8, 3, STEEL);
            s.line(15, 2, 24, 6, 2, hi);
            s.plate(23, -6, 6, 9, base, glow);
            s.box_at(23, 5, 3, 3, glow);
        }
        DecoyLantern => {
            s.plate(6, -3, 23, 7, base, hi);
            s.plate(11, -8, 9, 9, STEEL, EDGE);
            s.plate(13, -6, 5, 5, base, hi);
            s.box_at(13, -5, 4, 3, glow);
            s.line(13, -8, 15, -10, 1, EDGE);
            s.box_at(25, -1, 3, 2, glow);
        }
        GuardCase => {
            s.plate(3, -3, 25, 8, base, hi);
            s.line(11, -6, 17, -9, 2, STEEL);
            s.line(17, -9, 23, -6, 2, STEEL);
            s.plate(12, -6, 12, 10, base, hi);
            s.box_at(16, -2, 4, 2, glow);
            s.box_at(25, 0, 3, 2, glow);
        }
        CartTiller => {
            s.plate(1, -4, 18, 8, base, hi);
            s.spindle(18, 2, 5, STEEL, glow);
            s.line(19, -1, 24, -9, 2, hi);
            s.plate(24, -9, 5, 4, base, hi);
            s.plate(22, 0, 7, 5, STEEL, EDGE);
        }
        PauseCage => {
            s.plate(5, -4, 11, 8, base, hi);
            s.plate(16, -8, 3, 17, STEEL, EDGE);
            s.plate(21, -7, 3, 15, STEEL, EDGE);
            s.plate(25, -5, 4, 11, base, hi);
            s.box_at(19, 0, 7, 1, glow);
        }
        OrbitSeal => {
            s.plate(4, -3, 22, 7, base, hi);
            s.spindle(18, 0, 7, STEEL, glow);
            s.box_at(10, -5, 3, 3, hi);
            s.box_at(24, -1, 5, 2, hi);
        }
        IceBasin => {
            s.plate(3, -3, 17, 8, base, hi);
            s.line(12, 2, 20, -7, 3, STEEL);
            s.plate(19, -7, 7, 12, base, hi);
            s.box_at(24, -2, 4, 3, glow);
            s.line(14, 4, 20, 8, 1, glow);
        }
        BrakeShoe => {
            s.plate(5, -3, 17, 7, base, hi);
            s.plate(7, 3, 13, 5, STEEL, EDGE);
            s.plate(22, -4, 7, 9, base, hi);
            for x in [10, 14, 18] {
                s.box_at(x, 4, 2, 2, glow);
            }
        }
        ValveHarness => {
            s.plate(5, -4, 13, 8, base, hi);
            s.spindle(13, -6, 5, STEEL, glow);
            s.spindle(21, 4, 4, base, hi);
            s.line(14, -4, 21, 3, 2, STEEL);
            s.plate(23, -3, 6, 6, base, hi);
        }
        StampedDie => {
            s.plate(3, -4, 20, 8, base, hi);
            s.plate(17, -7, 7, 14, STEEL, EDGE);
            s.plate(21, -5, 7, 10, base, hi);
            s.box_at(23, -1, 3, 3, glow);
            s.box_at(12, 4, 5, 2, STEEL);
        }
        SchoolLens => {
            s.plate(4, -2, 16, 6, base, hi);
            s.spindle(18, -2, 7, base, glow);
            s.plate(23, -3, 6, 8, STEEL, EDGE);
            for x in [12, 16, 20] {
                s.micro(x * Q, -17, 2, 6, glow);
            }
        }
        CoalTong => {
            s.plate(5, -4, 14, 9, base, hi);
            s.line(16, -2, 24, -7, 3, STEEL);
            s.line(16, 2, 24, 7, 3, STEEL);
            s.plate(24, -7, 5, 4, base, glow);
            s.plate(24, 4, 5, 4, base, glow);
            s.box_at(18, -1, 3, 3, glow);
        }
        SweepComb => {
            s.plate(4, -3, 15, 7, base, hi);
            s.plate(18, -7, 11, 4, STEEL, EDGE);
            s.plate(18, 4, 11, 4, STEEL, EDGE);
            for x in [19, 22, 25, 28] {
                s.box_at(x, -3, 1, 7, glow);
            }
        }
        EchoSleeve => {
            s.plate(0, -4, 15, 8, base, hi);
            s.plate(14, -6, 12, 13, STEEL, EDGE);
            s.plate(18, -4, 11, 8, base, hi);
            s.micro(18 * Q, -11, 7 * Q, 2, glow);
            s.micro(15 * Q, 10, 8 * Q, 2, glow);
        }
        RimRail => {
            s.plate(5, -3, 16, 6, base, hi);
            s.plate(13, -9, 4, 14, STEEL, EDGE);
            s.line(14, -7, 25, -7, 2, hi);
            s.plate(24, -6, 5, 10, base, hi);
            s.box_at(27, -4, 2, 5, glow);
        }
        ChokeRack => {
            s.plate(8, -4, 19, 9, base, hi);
            for x in [10, 16, 22] {
                s.plate(x, -7, 3, 14, STEEL, EDGE);
                s.box_at(x + 1, -4, 1, 9, glow);
            }
            s.plate(25, -3, 4, 7, base, hi);
        }
        EdgeClamp => {
            s.plate(4, -3, 20, 8, base, hi);
            s.line(20, -4, 27, -7, 3, STEEL);
            s.line(20, 4, 27, 7, 3, STEEL);
            s.plate(24, -6, 5, 12, base, hi);
            s.box_at(27, -4, 2, 8, glow);
        }
        RearSpokes => {
            s.plate(2, -3, 25, 6, base, hi);
            s.spindle(12, -2, 6, STEEL, glow);
            s.line(13, 2, 22, 8, 2, hi);
            s.line(14, -4, 22, -8, 2, hi);
            s.plate(24, -4, 5, 9, base, hi);
        }
        DistrictPrism => {
            s.plate(4, -4, 20, 8, base, hi);
            s.spindle(16, -3, 6, STEEL, glow);
            for (x, y) in [(10, 0), (15, -7), (22, -1), (17, 3)] {
                s.box_at(x, y, 2, 2, hi);
            }
            s.plate(24, -2, 5, 6, base, hi);
        }
        RakeTeeth => {
            s.plate(4, -3, 14, 7, base, hi);
            s.plate(18, -7, 5, 15, STEEL, EDGE);
            for y in [-6, -2, 2, 6] {
                s.plate(22, y, 7, 2, base, glow);
            }
        }
        QuietMuzzle => {
            s.plate(1, -3, 16, 6, base, hi);
            s.plate(17, -4, 11, 8, STEEL, EDGE);
            for x in [18, 21, 24] {
                s.box_at(x, -2, 1, 4, base);
            }
            s.box_at(27, 0, 2, 1, glow);
        }
        HollowYoke => {
            s.plate(4, -4, 15, 8, base, hi);
            s.line(15, -2, 24, -8, 4, STEEL);
            s.line(15, 2, 24, 8, 3, STEEL);
            s.plate(24, -8, 5, 3, base, hi);
            s.plate(24, 6, 5, 3, base, glow);
        }
        RingBowl => {
            s.plate(4, -4, 16, 8, base, hi);
            s.spindle(22, 0, 6, STEEL, glow);
            s.disc(23, 0, 3, INK);
            s.disc(23, 0, 2, base);
            s.box_at(25, -6, 3, 3, hi);
        }
        BodyHook => {
            s.plate(2, -3, 23, 7, base, hi);
            s.line(22, -3, 28, -7, 2, hi);
            s.line(28, -7, 26, -2, 2, glow);
            s.line(23, 4, 29, 7, 2, STEEL);
            s.box_at(11, -1, 8, 2, glow);
        }
        CornerSight => {
            s.plate(4, -3, 22, 7, base, hi);
            s.plate(17, -7, 4, 11, STEEL, EDGE);
            s.plate(20, -7, 8, 3, base, hi);
            s.plate(23, -1, 6, 5, STEEL, EDGE);
            s.box_at(24, -6, 4, 1, glow);
        }
        TangentDial => {
            s.plate(4, -2, 19, 6, base, hi);
            s.spindle(14, -5, 6, STEEL, glow);
            s.line(18, -4, 26, -7, 2, hi);
            s.plate(24, -4, 5, 8, base, hi);
            s.box_at(27, -2, 2, 3, glow);
        }
        TripletCam => { s.spindle(13,-4,6,STEEL,hi); s.plate(20,-5,8,9,base,hi); for i in 0..3 {s.box_at(9+i*3,-7+(i%2),2,3,glow);} }
        FootCrossBar => {
            s.plate(5, -3, 18, 6, base, hi);
            s.plate(17, -7, 4, 15, STEEL, hi);
            s.line(12, 6, 26, -5, 3, glow);
            s.line(20, -5, 26, -5, 2, lamp);
            s.line(26, -5, 26, 1, 2, lamp);
            s.plate(25, 0, 4, 3, STEEL, hi);
        }
        FigureEightGuide => {
            s.plate(4, -2, 18, 6, base, hi);
            s.line(11, 0, 15, -6, 2, STEEL);
            s.line(15, -6, 21, -6, 2, glow);
            s.line(21, -6, 26, 0, 2, hi);
            s.line(26, 0, 21, 6, 2, STEEL);
            s.line(21, 6, 15, 6, 2, glow);
            s.line(15, 6, 11, 0, 2, lamp);
            s.line(15, 6, 21, -6, 2, glow);
            s.line(15, -6, 21, 6, 1, hi);
            s.plate(25, -2, 5, 4, STEEL, glow);
        }
        WakeGroove => { s.plate(7,-2,20,5,base,hi);s.line(12,4,24,7,2,glow);s.line(10,-4,26,-4,1,hi);s.box_at(25,-2,4,6,STEEL); }
        PivotPetals => { s.spindle(17,0,5,STEEL,hi);s.line(17,-1,25,-7,3,glow);s.line(17,1,29,1,2,hi);s.line(17,2,25,7,3,glow); }
        CrossVane => { s.plate(10,-3,16,7,base,hi);s.line(16,-5,26,5,2,glow);s.line(16,5,26,-5,2,hi);s.box_at(27,-1,3,3,STEEL); }
        SpeedShuttle => { s.plate(8,-5,19,4,base,hi);s.plate(8,3,19,4,STEEL,hi);s.line(13,-4,23,6,2,glow);s.line(13,6,23,-4,1,lamp);s.box_at(26,0,3,2,STEEL); }
        SightReed => { s.plate(7,-2,20,5,base,hi);s.box_at(24,-7,2,14,STEEL);s.line(13,-2,25,-7,2,hi);s.line(13,3,25,7,2,hi);s.box_at(24,0,5,1,glow); }
        CrossCant => { s.plate(8,-4,17,9,base,hi);s.plate(18,-8,7,16,STEEL,hi);s.line(16,-7,25,-2,2,glow);s.line(16,7,25,2,2,lamp); }
        TriageGlasses => { s.plate(8,-3,19,7,base,hi);s.spindle(13,0,6,STEEL,glow);s.plate(20,-6,5,10,base,hi);s.box_at(21,-6,2,4,lamp); }
        ReturnSpigot => { s.plate(6,-4,18,8,base,hi);s.plate(20,-7,8,13,STEEL,hi);s.line(23,-6,30,-2,2,glow);s.line(22,5,30,1,2,hi); }
        ScoredHinge => { s.plate(6,-4,12,8,base,hi);s.line(17,-3,21,-3,3,glow);s.line(21,-3,21,4,3,hi);s.line(21,4,29,4,3,STEEL);s.box_at(26,3,4,2,glow); }
        OpenShutter => { s.plate(6,-3,16,7,base,hi);s.plate(22,-7,6,14,STEEL,hi);for y in [-5,-2,1,4] {s.line(22,y,27,y+1,1,glow);}  }
        PagingEscapement => { s.plate(9,-4,17,8,base,hi);s.spindle(16,-2,5,STEEL,glow);s.spindle(23,3,4,base,lamp);s.box_at(27,1,3,3,hi); }
        VeinFork => { s.plate(8,-2,12,4,base,hi); s.line(15,-2,26,-7,3,hi);s.line(15,2,26,7,3,glow);s.plate(24,-7,5,3,STEEL,hi);s.plate(25,5,5,3,STEEL,glow); }
        BeveledSpout => { s.plate(6,-4,16,7,base,hi);s.line(13,3,23,-6,3,glow);s.plate(21,-7,7,4,STEEL,hi);s.line(22,5,29,-2,2,hi); }
        StapleCaliper => { s.plate(8,-2,16,5,base,hi);s.line(16,-3,23,-7,2,hi);s.line(16,3,23,7,2,hi);s.plate(24,-7,6,4,STEEL,glow);s.plate(24,4,6,4,STEEL,lamp); }
        SeamedSleeve => { s.plate(8,-5,12,10,base,hi);s.plate(19,-3,11,7,STEEL,EDGE);s.line(14,-6,17,5,2,glow);s.line(18,-6,21,5,1,lamp); }
        RibbedCone => { s.plate(6,-5,15,10,base,hi);s.line(16,-5,28,-1,3,STEEL);s.line(16,5,28,2,3,STEEL);for t in 0..4 {s.box_at(10+t*4,-3+t/2,2,5-t,glow);} }
        DuplexCrown => { s.plate(4,-4,16,8,base,hi);s.plate(17,-7,12,3,STEEL,hi);s.plate(17,5,12,3,STEEL,hi);s.line(19,-3,27,-5,1,glow);s.line(19,3,27,6,1,lamp); }
        RailPointer => { s.plate(5,-4,16,7,base,hi);s.spindle(17,-3,5,STEEL,glow);s.line(18,-3,26,-7,2,hi);s.line(25,-7,25,5,2,STEEL);s.box_at(25,2,4,2,lamp); }
        MirrorLever => { s.plate(7,-3,16,7,base,hi);s.spindle(17,0,5,STEEL,lamp);s.line(9,5,24,-6,3,glow);s.plate(25,-5,5,9,STEEL,hi); }
        TellFuse => { s.plate(7,-3,15,7,base,hi);s.spindle(22,-3,5,STEEL,hi);s.line(19,5,25,-6,1,glow);s.box_at(26,-7,3,5,lamp); }
        RecoveryLatch => { s.plate(8,-4,14,9,base,hi);s.plate(22,-6,7,12,STEEL,hi);s.line(21,-6,26,2,2,glow);s.box_at(28,-3,2,7,lamp); }
        ReloadPointer => {
            s.plate(6, -4, 14, 8, base, hi);
            s.spindle(18, -1, 6, STEEL, glow);
            s.plate(22, -4, 7, 8, base, hi);
            s.line(18, -2, 19, -7, 1, glow);
            s.box_at(25, 0, 3, 2, glow);
        }
        FatigueRails => {
            s.plate(3, -4, 15, 7, base, hi);
            s.plate(18, -7, 11, 3, STEEL, glow);
            s.plate(19, 3, 8, 5, base, hi);
            s.line(14, 0, 19, 4, 2, STEEL);
            s.box_at(26, 4, 3, 2, glow);
        }
        TurnSocket => {
            s.plate(5, -3, 15, 7, base, hi);
            s.plate(19, -7, 5, 14, STEEL, EDGE);
            s.line(21, -5, 28, -3, 2, hi);
            s.line(21, 4, 28, 3, 2, hi);
            s.box_at(25, -1, 4, 2, glow);
        }
        SteamGauge => {
            s.plate(4, -5, 15, 11, base, hi);
            s.spindle(12, -5, 5, STEEL, glow);
            s.plate(18, -3, 10, 8, base, hi);
            for x in [20, 23, 26] {
                s.box_at(x, -1, 1, 4, glow);
            }
            s.box_at(18, 5, 4, 3, STEEL);
        }
        OpposedJaws => {
            s.plate(5, -5, 16, 10, base, hi);
            s.line(17, -3, 26, -7, 4, STEEL);
            s.line(19, 4, 25, 8, 2, hi);
            s.line(26, -7, 29, -3, 2, glow);
            s.line(25, 8, 28, 5, 2, glow);
        }
        DefectorLens => {
            s.plate(5, -3, 15, 7, base, hi);
            s.spindle(21, 2, 6, STEEL, glow);
            s.line(17, -2, 26, -6, 2, hi);
            s.line(25, -2, 28, 2, 2, glow);
            s.box_at(16, -7, 5, 3, base);
        }
        ConeCradle => {
            s.plate(3, -6, 14, 11, base, hi);
            s.line(15, -4, 26, -7, 4, STEEL);
            s.line(15, 4, 26, 7, 4, STEEL);
            s.plate(24, -7, 5, 14, base, hi);
            s.micro(26 * Q, -3 * Q, 4, 6 * Q, glow);
        }
        SalvageGrip => {
            s.plate(5, -5, 17, 11, base, hi);
            s.plate(17, -9, 4, 4, STEEL, EDGE);
            s.plate(17, 5, 4, 4, STEEL, EDGE);
            s.line(22, -5, 29, -3, 2, hi);
            s.line(22, 4, 29, 1, 2, hi);
            s.box_at(24, -1, 4, 2, glow);
        }
        LateralJack => {
            s.plate(5, -3, 13, 8, base, hi);
            s.plate(17, -8, 6, 12, STEEL, EDGE);
            s.plate(21, -8, 8, 4, base, hi);
            s.plate(14, 3, 9, 5, base, hi);
            s.box_at(25, -7, 3, 2, glow);
            s.box_at(19, 4, 3, 2, glow);
        }
        TriggerSpring => {
            s.plate(8, -2, 20, 7, base, hi);
            for (i, y) in [-5, -8, -5, -8, -5].into_iter().enumerate() {
                let x = 9 + i as i32 * 4;
                s.line(x, y, x + 3, -2, 2, STEEL);
                s.box_at(x, y, 2, 2, lamp);
            }
            s.plate(24, -2, 5, 5, STEEL, EDGE);
            s.box_at(16, 5, 4, 3, INK);
        }
    }
    s.micro(0, -5, 23, 8, 0x202838);
    s.micro(1, -5, 21, 1, tint(hi, BOLT));
    s.micro(1, 2, 21, 1, tint(base, STEEL));
    for pin in 0..5 {
        let x = 2 + pin * 4;
        if id & (1 << pin) != 0 {
            s.micro(x, -3, 2, 4, glow);
        } else {
            s.micro(x, -1, 2, 2, tint(hi, EDGE));
        }
    }
    let steel_trim = [0x6a8292, 0x577688, 0x92a6ac][id % 3];
    s.micro(-7, 11, 12, 1, steel_trim);
    s.micro(-7, 15, 9 + (id % 4) as i32, 1, tint(steel_trim, INK));
}

fn shape(id: usize, tick: u32, relic: u8) -> Stamp {
    let mut s = Stamp([0; (SW * SH) as usize]);
    if sparkshaft::delve::ranged_stormwork::index(id).is_some(){
        legacy_stamp(&mut s,id,tick);
    } else if !sparkshaft::delve::ranged_rescue::index(id).is_some_and(|i| ranged_rescue_art::stamp(&mut s, i))
        && !ranged_profile_refinement::stamp(&mut s, id)
        && !sparkshaft::ranged_aux_catalog::relative(id).is_some_and(|i| {
            if i < 8 {
                ranged_aux_art::stamp(&mut s, i)
            } else if i < 16 {
                ranged_aux_art_next::stamp(&mut s, i - 8)
            } else if i < 24 {
                ranged_aux_art_gear::stamp(&mut s, i - 16)
            } else if i < 32 {
                ranged_aux_art_ensemble::stamp(&mut s, i - 24)
            } else if i < 40 {
                ranged_aux_art_ballistic::stamp(&mut s, i - 32)
            } else if i < 48 {
                ranged_aux_art_flight::stamp(&mut s, i - 40)
            } else {
                ranged_aux_art_machine::stamp(&mut s, i - 48)
            }
        })
        && !sparkshaft::ranged_spell_conduit::relative(id)
            .is_some_and(|i| ranged_spell_conduit_art::stamp(&mut s, i))
        && !id.checked_sub(sparkshaft::gun_catalog::SIGNAL_FIRST)
            .is_some_and(|i| ranged_signal_art::stamp(&mut s,i))
        && !id.checked_sub(sparkshaft::gun_catalog::THREADWORK_FIRST)
            .is_some_and(|i| ranged_threadwork_art::stamp(&mut s,i))
        && !id.checked_sub(sparkshaft::gun_catalog::CLEARANCE_FIRST)
            .is_some_and(|i| ranged_clearance_art::stamp(&mut s,i))
        && !id.checked_sub(sparkshaft::gun_catalog::TREADWORK_FIRST)
            .is_some_and(|i| ranged_treadwork_art::stamp(&mut s,i))
        && !sparkshaft::ranged_conduit_next::relative(id)
            .is_some_and(|i| ranged_conduit_next_art::stamp(&mut s, i))
        && !sparkshaft::ranged_tech_rack::relative(id)
            .is_some_and(|i| ranged_tech_rack_art::stamp(&mut s, i))
        && !sparkshaft::ranged_guardrails::relative(id)
            .is_some_and(|i| ranged_guardrails_art::stamp(&mut s, i))
        && !sparkshaft::ranged_foundry_primer::relative(id)
            .is_some_and(|i| ranged_foundry_primer_art::stamp(&mut s, i))
        && !sparkshaft::ranged_apprentice::relative(id)
            .is_some_and(|i| ranged_apprentice_art::stamp(&mut s, i))
    {
        legacy_stamp(&mut s, id, tick);
    }
    // Same physical parts and positions on every weapon. These don't define weapon identity.
    if relic & 1 != 0 {
        s.plate(2, -8, 5, 5, 0x2e727f, 0xa4f4f9);
        s.box_at(4, -7, 1, 2, 0xe0fefa);
    }
    if relic & 2 != 0 {
        s.plate(8, 4, 5, 5, 0x714887, 0xd99aff);
        s.box_at(10, 6, 1, 2, 0xf8caff);
    }
    if relic & 4 != 0 {
        s.plate(-3, -8, 4, 6, 0xa86a38, 0xffcd6b);
        s.box_at(-2, -6, 2, 2, 0xffeeab);
    }
    s
}

/// Legacy compact UI uses a cached 7×7 fallback for any registered model not
/// present in its old bitmap table. Native Badge rendering never uses this.
pub(super) fn aux_miniature(id: usize) -> Option<[u8; 7]> {
    use std::sync::OnceLock;
    type Slot = OnceLock<[u8; 7]>;
    static GLYPHS: OnceLock<Box<[Slot]>> = OnceLock::new();
    if id >= sparkshaft::gun_catalog::GUNS.len() {
        return None;
    }
    let cache = GLYPHS.get_or_init(|| {
        (0..sparkshaft::gun_catalog::GUNS.len()).map(|_| Slot::new()).collect()
    });
    Some(*cache[id].get_or_init(|| miniature_sample(id)))
}

fn miniature_sample(id: usize) -> [u8; 7] {
    let src = shape(id, 0, 0);
    std::array::from_fn(|y| {
        std::array::from_fn::<_, 7, _>(|x| {
            let (x0, x1) = (x * SW as usize / 7, (x + 1) * SW as usize / 7);
            let (y0, y1) = (y * SH as usize / 7, (y + 1) * SH as usize / 7);
            let filled = (y0..y1)
                .flat_map(|v| (x0..x1).map(move |u| (u, v)))
                .filter(|&(u, v)| src.0[v * SW as usize + u] != 0)
                .count();
            if filled * 5 > (x1 - x0) * (y1 - y0) {
                1u8 << (6 - x)
            } else {
                0
            }
        })
        .into_iter()
        .fold(0u8, |a, b| a | b)
    })
}
// Slots store only a pointer until each specific portrait is first requested.
type BadgeSlot = std::sync::OnceLock<Box<Badge>>;

struct Badge {
    pixels: Stamp,
    left: i32,
    top: i32,
    width: i32,
    height: i32,
}
impl Badge {
    fn new(id: usize) -> Self {
        let pixels = shape(id, 0, 0);
        let (mut left, mut top, mut right, mut bottom) = (SW, SH, 0, 0);
        for (i, &color) in pixels.0.iter().enumerate() {
            if color == 0 {
                continue;
            }
            let (x, y) = (i as i32 % SW, i as i32 / SW);
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
        Self {
            pixels,
            left,
            top,
            width: (right - left).max(0),
            height: (bottom - top).max(0),
        }
    }

    fn sample(&self, x: i32, y: i32, w: i32, h: i32) -> u32 {
        // Prefer the center, but let fine mechanical edges survive shrinking.
        for (fx, fy) in [(2, 2), (1, 1), (3, 1), (1, 3), (3, 3)] {
            let sx = self.left + (4 * x + fx) * self.width / (4 * w);
            let sy = self.top + (4 * y + fy) * self.height / (4 * h);
            let color = self.pixels.0[(sy * SW + sx) as usize];
            if color != 0 {
                return color;
            }
        }
        0
    }
}

/// Native icon crop from the same authored shape as the held weapon. Muted
/// slots retain the entire silhouette and shaded materials, not a tiny logo.
pub(super) fn native_badge(out: &mut [u8], id: usize, x: i32, y: i32, size: i32, muted: bool) {
    const COUNT: usize = sparkshaft::gun_catalog::GUNS.len();
    const FW: i32 = 1536;
    const FH: i32 = 864;
    use std::sync::OnceLock;
    static CACHE: OnceLock<Vec<BadgeSlot>> = OnceLock::new();
    if id >= COUNT || out.len() < (FW * FH * 4) as usize || !(4..=112).contains(&size) {
        return;
    }
    let badge = CACHE
        .get_or_init(|| (0..COUNT).map(|_| OnceLock::new()).collect())[id]
        .get_or_init(|| Box::new(Badge::new(id)));
    if badge.width == 0 || badge.height == 0 {
        return;
    }
    let edge = (size / 16).max(1);
    let usable = size - 2 * edge;
    let (w, h) = if badge.width >= badge.height {
        (usable, (usable * badge.height / badge.width).max(1))
    } else {
        ((usable * badge.width / badge.height).max(1), usable)
    };
    let (left, top) = (x + (size - w) / 2, y + (size - h) / 2);
    for py in top.max(0)..(top + h).min(FH) {
        for px in left.max(0)..(left + w).min(FW) {
            let color = badge.sample(px - left, py - top, w, h);
            if color == 0 {
                continue;
            }
            let (r, g, b) = ((color >> 16) as u8, (color >> 8) as u8, color as u8);
            let (r, g, b) = if muted {
                let value = (u16::from(r) * 3 + u16::from(g) * 6 + u16::from(b)) / 10;
                (
                    ((2 * value + 38) / 3) as u8,
                    ((2 * value + 54) / 3) as u8,
                    ((2 * value + 67) / 3) as u8,
                )
            } else {
                (r, g, b)
            };
            let i = ((py * FW + px) * 4) as usize;
            out[i..i + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
}

/// Blit one original fantasy mechanism at logical coordinates into a 1× or 4× framebuffer.
/// Each bit of `relic` mounts the same independent applique regardless of weapon ID.
pub fn draw(
    out: &mut [u8],
    id: usize,
    at: (f32, f32),
    dir: (f32, f32),
    zoom: f32,
    tick: u32,
    relic: u8,
) {
    if out.len() < 384 * 216 * 4
        || !zoom.is_finite()
        || zoom <= 0.
        || !at.0.is_finite()
        || !at.1.is_finite()
    {
        return;
    }
    let zoom = zoom.min(5.);
    let s = shape(id.min(sparkshaft::gun_catalog::GUNS.len() - 1), tick, relic);
    let len = dir.0.hypot(dir.1);
    let (u, v) = if len > 0.001 && len.is_finite() {
        (dir.0 / len, dir.1 / len)
    } else {
        (1., 0.)
    };
    let handed = if u < -0.02 { -1. } else { 1. };
    let scale = if out.len() >= 1536 * 864 * 4 { 4 } else { 1 };
    let (fw, fh) = (384 * scale, 216 * scale);
    let factor = scale as f32;
    let r = (32. * zoom * factor).ceil() as i32;
    let (ax, ay) = (at.0 * factor, at.1 * factor);
    if ax < -r as f32 || ax >= (fw + r) as f32 || ay < -r as f32 || ay >= (fh + r) as f32 {
        return;
    }
    let (ix, iy) = (ax.round() as i32, ay.round() as i32);
    let sample = Q as f32 / (zoom * factor);
    for py in (iy - r).max(0)..=(iy + r).min(fh - 1) {
        for px in (ix - r).max(0)..=(ix + r).min(fw - 1) {
            let (x, y) = (px as f32 - ax, py as f32 - ay);
            let sx = ((x * u + y * v) * sample).round() as i32 + SX;
            let sy = ((-x * v + y * u) * handed * sample).round() as i32 + SY;
            if !(0..SW).contains(&sx) || !(0..SH).contains(&sy) {
                continue;
            }
            let col = s.0[(sy * SW + sx) as usize];
            if col != 0 {
                let k = ((py * fw + px) * 4) as usize;
                out[k..k + 4].copy_from_slice(&[
                    (col >> 16) as u8,
                    (col >> 8) as u8,
                    col as u8,
                    255,
                ]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn weapons_differ_even_as_monochrome_silhouettes_without_relics() {
        let mut ids = HashSet::new();
        for id in 0..SPECS.len() {
            let mut out = vec![0; 384 * 216 * 4];
            draw(&mut out, id, (120., 90.), (1., 0.), 2.5, 0, 0);
            let alpha: Vec<_> = out.chunks_exact(4).map(|p| p[3] != 0).collect();
            assert!(alpha.iter().filter(|&&b| b).count() > 150);
            assert!(ids.insert(alpha), "duplicate silhouette #{id}");
        }
        assert_eq!(ids.len(), SPECS.len());
    }
    #[test]
    fn unopened_native_catalog_slots_do_not_allocate_sprite_arrays() {
        assert!(std::mem::size_of::<BadgeSlot>() <= 4 * std::mem::size_of::<usize>());
        assert!(std::mem::size_of::<Badge>() >= 144 * 92 * 4);
    }

    #[test]
    fn native_parts_have_quarter_pixel_detail_and_distinct_silhouettes() {
        let mut seen = HashSet::new();
        let stride = 1536 * 4;
        let mut out = vec![0; stride * 864];
        for id in 0..SPECS.len() {
            out.fill(0);
            draw(&mut out, id, (48., 34.), (1., 0.), 1., 0, 0);
            let mut contour = Vec::new();
            for y in 80..184 {
                for x in 152..320 {
                    contour.push(out[y * stride + x * 4 + 3] != 0);
                }
            }
            assert!(contour.iter().filter(|&&a| a).count() > 900);
            assert!(seen.insert(contour));
            assert!((84..180).step_by(4).any(|y| (156..316).step_by(4).any(|x| {
                let i = y * stride + x * 4;
                out[i..i + 4] != out[i + 4..i + 8]
            })));
        }
    }

    #[test]
    fn each_relic_uses_the_same_own_socket_on_every_model() {
        for id in 0..SPECS.len() {
            for (bit, x, y, c) in [
                (1, 4, -7, 0xe0fefa),
                (2, 10, 6, 0xf8caff),
                (4, -2, -6, 0xffeeab),
            ] {
                let bare = shape(id, 0, 0);
                let covered = shape(id, 0, bit);
                let k = ((y * Q + SY) * SW + x * Q + SX) as usize;
                assert_ne!(bare.0[k], covered.0[k]);
                assert_eq!(covered.0[k], c);
            }
        }
    }
    #[test]
    fn rotation_clips_and_short_buffer_is_safe() {
        let mut out = vec![0; 384 * 216 * 4];
        draw(&mut out, 99, (382., 0.), (-1., 1.), 1.8, 43, 7);
        assert!(out.iter().any(|&v| v > 0));
        draw(&mut out[..8], 5, (0., 0.), (0., 0.), 1., 1, 1);
    }
}
