// SPDX-License-Identifier: GPL-3.0-only
//! Standalone equipment unlocked by earned difficulty medals. No shop, costs,
//! save paths or interactions with the magic/weapon catalogue are changed.
use super::{Mode, Run, STAMINA, Shot, dist2, guardian, line_clear, move_body, unit};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Tool {
    Decoy = 2,
    ColdCharge,
    Cover,
    Backflow,
    Brake,
    Clamp,
    Mine,
    Front,
}

impl Tool {
    pub const fn for_tier(tier: u8) -> Option<Self> {
        match tier {
            2 => Some(Self::Decoy),
            3 => Some(Self::ColdCharge),
            4 => Some(Self::Cover),
            5 => Some(Self::Backflow),
            6 => Some(Self::Brake),
            7 => Some(Self::Clamp),
            8 => Some(Self::Mine),
            9 => Some(Self::Front),
            _ => None,
        }
    }
    pub const fn tier(self) -> u8 {
        self as u8
    }
    pub const fn title(self) -> &'static str {
        match self {
            Self::Decoy => "Сигнальная обманка",
            Self::ColdCharge => "Морозный заряд",
            Self::Cover => "Переносной щит",
            Self::Backflow => "Обратный поток",
            Self::Brake => "Импульсный тормоз",
            Self::Clamp => "Скоба стяжки",
            Self::Mine => "Искровая ловушка",
            Self::Front => "Громовой фронт",
        }
    }
    pub const fn description(self) -> &'static str {
        match self {
            Self::Decoy => "Поставь маяк: он отвлечёт до 6 пуль за 2 секунды.",
            Self::ColdCharge => "На секунду задерживает новые атаки обычных врагов рядом.",
            Self::Cover => "Поставь щит на 3 секунды: гасит до 8 вражеских пуль.",
            Self::Backflow => "Две секунды ловит до 5 пуль рядом с тобой, давая по 8 сил.",
            Self::Brake => "Замедляет уже летящие вражеские пули вокруг тебя.",
            Self::Clamp => "Стягивает видимых обычных врагов в выбранную точку.",
            Self::Mine => "Ловушка держится 4 секунды и срабатывает при приближении врага.",
            Self::Front => "Наносит 4 урона в видимом секторе по направлению прицела.",
        }
    }
    pub const fn color(self) -> u32 {
        match self {
            Self::Decoy => 0xffc37d,
            Self::ColdCharge => 0x93dcff,
            Self::Cover => 0x84ddbd,
            Self::Backflow => 0xc4a7f0,
            Self::Brake => 0xeedc9e,
            Self::Clamp => 0x8acade,
            Self::Mine => 0xf89369,
            Self::Front => 0xffda98,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub tool: Tool,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub ticks: u16,
    pub charges: u8,
}

#[derive(Default)]
pub(super) struct Equipment {
    equipped: Option<Tool>,
    // Sealed until a different room/route starts, including same-room retries.
    used: Option<(usize, u8, u64)>,
    active: Option<Field>,
}

impl Run {
    fn tool_room(&self) -> (usize, u8, u64) {
        (self.room, self.route, self.run_seed)
    }

    pub fn equip_expedition_tool(&mut self, tool: Option<Tool>) {
        if self.expedition_tools.equipped != tool {
            self.expedition_tools.active = None;
            self.expedition_tools.equipped = tool;
        }
    }

    pub fn equipped_expedition_tool(&self) -> Option<Tool> {
        self.expedition_tools.equipped
    }

    pub fn expedition_tool_ready(&self) -> bool {
        self.equipped_expedition_tool().is_some()
            && self.expedition_tools.used != Some(self.tool_room())
    }

    /// Stable tier number across saves; zero is unequipped.
    pub fn tool_checkpoint(&self) -> u8 {
        self.equipped_expedition_tool().map_or(0, Tool::tier)
    }

    /// Decode after room restoration. Never alter equipment for unknown values.
    pub fn restore_tool_checkpoint(&mut self, id: u8) -> bool {
        let tool = Tool::for_tier(id);
        if id != 0 && tool.is_none() {
            return false;
        }
        self.equip_expedition_tool(tool);
        self.expedition_tools.active = None;
        true
    }

    pub fn tool_used(&self) -> bool {
        self.expedition_tools.used == Some(self.tool_room())
    }

    pub fn restore_tool_used(&mut self, used: bool) {
        self.expedition_tools.used = used.then_some(self.tool_room());
        self.expedition_tools.active = None;
    }

    pub fn expedition_field(&self) -> Option<Field> {
        self.expedition_tools.active
    }

    pub fn try_expedition_tool(&mut self) -> bool {
        let Some(tool) = self.equipped_expedition_tool() else {
            return false;
        };
        if self.mode != Mode::Fight
            || self.layout.rest
            || self.bench_ui
            || !self.expedition_tool_ready()
            || !self.enemies.iter().any(|e| e.hp > 0)
        {
            return false;
        }
        self.expedition_tools.used = Some(self.tool_room());
        let here = (self.px, self.py);
        let focus = self.tool_focus(42.);
        let (x, y, radius, ticks, charges) = match tool {
            Tool::Decoy => (focus.0, focus.1, 11., 120, 6),
            Tool::ColdCharge => {
                for e in &mut self.enemies {
                    if e.hp > 0
                        && !guardian(e.kind)
                        && dist2(e.x - here.0, e.y - here.1) <= 49f32.powi(2)
                        && line_clear(&self.layout.cover, here, (e.x, e.y))
                    {
                        if e.windup == 0 {
                            e.cooldown = e.cooldown.max(60);
                        }
                    }
                }
                (here.0, here.1, 49., 24, 0)
            }
            Tool::Cover => (focus.0, focus.1, 21., 180, 8),
            Tool::Backflow => (here.0, here.1, 30., 120, 5),
            Tool::Brake => {
                for p in &mut self.shots {
                    if p.hostile
                        && dist2(p.x - here.0, p.y - here.1) <= 85f32.powi(2)
                        && line_clear(&self.layout.cover, here, (p.x, p.y))
                    {
                        p.vx *= 0.40;
                        p.vy *= 0.40;
                        p.speed *= 0.40;
                        p.tech_brake_slowed=true;
                    }
                }
                (here.0, here.1, 85., 24, 0)
            }
            Tool::Clamp => {
                let tech_before = self.tech_clamp_before();
                for e in &mut self.enemies {
                    if e.hp <= 0
                        || guardian(e.kind)
                        || dist2(e.x - focus.0, e.y - focus.1) > 55f32.powi(2)
                        || !line_clear(&self.layout.cover, (e.x, e.y), focus)
                    {
                        continue;
                    }
                    let er = e.radius();
                    for _ in 0..8 {
                        let d = (focus.0 - e.x, focus.1 - e.y);
                        if dist2(d.0, d.1) <= 10f32.powi(2) {
                            break;
                        }
                        let dir = unit(d.0, d.1);
                        move_body(
                            &self.layout.cover,
                            &mut e.x,
                            &mut e.y,
                            dir.0 * 3.2,
                            dir.1 * 3.2,
                            er,
                        );
                    }
                }
                self.tech_clamp_actual(&tech_before);
                (focus.0, focus.1, 55., 24, 0)
            }
            Tool::Mine => (focus.0, focus.1, 24., 240, 1),
            Tool::Front => {
                let aim = self.aim;
                let mut relayed = false;
                for i in 0..self.enemies.len() {
                    let e = &self.enemies[i];
                    let dx = e.x - here.0;
                    let dy = e.y - here.1;
                    let u = unit(dx, dy);
                    if e.hp > 0
                        && dist2(dx, dy) <= 85f32.powi(2)
                        && (u.0 * aim.0 + u.1 * aim.1 >= 0.74 || dist2(dx, dy) < 36.)
                        && line_clear(&self.layout.cover, here, (e.x, e.y))
                    {
                        let hp_before = e.hp;
                        self.damage(i, 4);
                        if !relayed { relayed = self.tech_front_after_hit(i,hp_before); }
                    }
                }
                (focus.0, focus.1, 38., 20, 0)
            }
        };
        self.expedition_tools.active = Some(Field {
            tool,
            x,
            y,
            radius,
            ticks,
            charges,
        });
        true
    }

    fn tool_focus(&self, range: f32) -> (f32, f32) {
        let (mut x, mut y) = (self.px, self.py);
        for _ in 0..(range / 3.) as usize {
            move_body(
                &self.layout.cover,
                &mut x,
                &mut y,
                self.aim.0 * 3.,
                self.aim.1 * 3.,
                4.,
            );
        }
        (x, y)
    }

    pub(super) fn drop_expedition_field(&mut self) {
        self.expedition_tools.active = None;
    }

    pub(super) fn tick_expedition_tool(&mut self) {
        let Some(mut f) = self.expedition_tools.active else {
            return;
        };
        f.ticks = f.ticks.saturating_sub(1);
        if f.ticks == 0 {
            self.expedition_tools.active = None;
            return;
        }
        if f.tool == Tool::Backflow {
            (f.x, f.y) = (self.px, self.py);
        }
        if f.tool == Tool::Mine
            && f.charges > 0
            && f.ticks < 220
            && self.enemies.iter().any(|e| {
                e.hp > 0
                    && dist2(e.x - f.x, e.y - f.y) <= f.radius.powi(2)
                    && line_clear(&self.layout.cover, (f.x, f.y), (e.x, e.y))
            })
        {
            self.area(f.x, f.y, f.radius + 8., 5, None);
            f.radius += 8.;
            f.charges = 0;
            f.ticks = 16;
        }
        self.expedition_tools.active = Some(f);
    }

    // Called before stepping a hostile projectile, at its swept trajectory
    // segment, so a fast pellet cannot tunnel through the tool boundary.
    pub(super) fn expedition_projectile(&mut self, p: &mut Shot) -> bool {
        let Some(mut f) = self.expedition_tools.active else {
            return false;
        };
        if !p.hostile {
            if self.tech_projectile_field(p,&mut f) {
                self.expedition_tools.active=Some(f);
                return true;
            }
            return false;
        }
        if f.charges == 0 {
            return false;
        }
        if !matches!(f.tool, Tool::Cover | Tool::Backflow | Tool::Decoy) {
            return false;
        }
        let dx = f.x - p.x;
        let dy = f.y - p.y;
        if !line_clear(&self.layout.cover, (p.x, p.y), (f.x, f.y)) {
            return false;
        }
        if f.tool == Tool::Decoy && dist2(dx, dy) < 68f32.powi(2) {
            let orig_speed = p.vx.hypot(p.vy);
            let dir = unit(dx, dy);
            p.vx = dir.0 * orig_speed;
            p.vy = dir.1 * orig_speed;
        }
        let len2 = dist2(p.vx, p.vy);
        let t = if len2 <= 0. {
            0.
        } else {
            ((dx * p.vx + dy * p.vy) / len2).clamp(0., 1.)
        };
        if dist2(dx - p.vx * t, dy - p.vy * t) > f.radius.powi(2) {
            return false;
        }
        f.charges -= 1;
        if f.tool == Tool::Backflow {
            self.stamina = (self.stamina + 8.).min(STAMINA);
        }
        self.expedition_tools.active = Some(f);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena() -> Run {
        let mut r = Run::new();
        r.enter(0, 0);
        r.mode = Mode::Fight;
        r.layout.cover.clear();
        r
    }

    #[test]
    fn tools_are_distinct_and_retry_or_re_equipping_does_not_refill() {
        let mut r = arena();
        for tier in 2..=9 {
            assert_eq!(Tool::for_tier(tier).unwrap().tier(), tier);
        }
        assert_eq!(Tool::for_tier(1), None);
        assert!(!r.try_expedition_tool());
        r.equip_expedition_tool(Some(Tool::Mine));
        assert!(r.try_expedition_tool());
        assert!(!r.try_expedition_tool());
        r.equip_expedition_tool(Some(Tool::Front));
        assert!(!r.try_expedition_tool());
        r.enter(0, 0);
        assert!(r.expedition_field().is_none());
        assert!(!r.expedition_tool_ready());
        r.enter(1, 0);
        assert!(r.expedition_tool_ready());
    }

    #[test]
    fn backflow_only_captures_hostile_shots_and_never_refills_health() {
        let mut r = arena();
        r.equip_expedition_tool(Some(Tool::Backflow));
        assert!(r.try_expedition_tool());
        let hp = r.hp;
        r.stamina = 10.;
        r.friendly(r.px, r.py, (0., -1.), r.build.stats(), false, false, 0);
        let mut shot = r.shots.pop().unwrap();
        assert!(!r.expedition_projectile(&mut shot));
        shot.hostile = true;
        for _ in 0..5 {
            assert!(r.expedition_projectile(&mut shot));
        }
        assert!(!r.expedition_projectile(&mut shot));
        assert_eq!((r.stamina, r.hp), (50., hp));
    }

    #[test]
    fn checkpoint_roundtrip_does_not_regenerate_charge_or_field() {
        let mut before = arena();
        before.equip_expedition_tool(Some(Tool::Decoy));
        assert!(before.try_expedition_tool());
        let mut after = arena();
        assert!(after.restore_tool_checkpoint(before.tool_checkpoint()));
        after.restore_tool_used(before.tool_used());
        assert!(!after.restore_tool_checkpoint(1));
        assert_eq!(after.equipped_expedition_tool(), Some(Tool::Decoy));
        assert!(after.expedition_field().is_none());
        assert!(!after.try_expedition_tool());
        after.enter(1, 0);
        assert!(after.expedition_tool_ready());
    }

    #[test]
    fn field_expires_in_simulation_ticks() {
        let mut r = arena();
        r.equip_expedition_tool(Some(Tool::Cover));
        assert!(r.try_expedition_tool());
        for _ in 0..179 {
            r.tick_expedition_tool();
        }
        assert_eq!(r.expedition_field().unwrap().ticks, 1);
        r.tick_expedition_tool();
        assert!(r.expedition_field().is_none());
        assert!(!r.expedition_tool_ready());
    }
}
