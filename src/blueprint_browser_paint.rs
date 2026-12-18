// SPDX-License-Identifier: GPL-3.0-only
//! A keyboard-first copper catalog. The pointer map is in the same logical
//! coordinates as the painter; release never fabricates after dragging away.
use super::*;
use sparkshaft::{
    blueprint_browser::{self, Filter, Focus, Group, Nav, ROWS},
    gun_catalog::GUNS,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Group(Group),
    Filter(Filter),
    Row(usize),
    Apply,
}
fn group(i: usize) -> (i32, i32, i32, i32) {
    (29 + 41 * i as i32, 68, 39, 12)
}
fn filter(i: usize) -> (i32, i32, i32, i32) {
    (29 + 62 * i as i32, 82, 59, 12)
}
fn row(i: usize) -> (i32, i32, i32, i32) {
    (29, 99 + 11 * i as i32, 165, 10)
}
const PROFILE_ORIGIN: (f32, f32) = (225., 122.);
const PROFILE_SCALE: f32 = 1.5;
const APPLY: (i32, i32, i32, i32) = (98, 165, 96, 12);
pub fn hit(x: i32, y: i32) -> Option<Hit> {
    let overlaps =
        |(u, v, w, h): (i32, i32, i32, i32)| (u..u + w).contains(&x) && (v..v + h).contains(&y);
    for (i, g) in Group::ALL.into_iter().enumerate() {
        if overlaps(group(i)) {
            return Some(Hit::Group(g));
        }
    }
    for (i, f) in Filter::ALL.into_iter().enumerate() {
        if overlaps(filter(i)) {
            return Some(Hit::Filter(f));
        }
    }
    for i in 0..ROWS {
        if overlaps(row(i)) {
            return Some(Hit::Row(i));
        }
    }
    overlaps(APPLY).then_some(Hit::Apply)
}
pub fn can_submit(r: &Run) -> bool {
    blueprint_browser::visible_ids(r.atelier_browser, &GUNS, r.room.saturating_add(1))
        .any(|i| i == r.atelier_sel)
        && r.atelier_sel != r.active_gun_id()
        && GUNS[r.atelier_sel].unlock <= r.room.saturating_add(1)
        && r.fusion.remaining() > 0
}
fn clip(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.into()
    } else {
        s.chars()
            .take(n.saturating_sub(2))
            .chain(['.', '.'])
            .collect()
    }
}
fn chip(
    c: &mut Canvas<'_>,
    rect: (i32, i32, i32, i32),
    label: &str,
    selected: bool,
    focused: bool,
) {
    let (x, y, w, h) = rect;
    let color = if selected && focused {
        PAPER
    } else if selected {
        ICE
    } else {
        0x72504a
    };
    c.r(x, y, w, h, if selected { 0x3b5157 } else { 0x232d3b });
    c.border(x, y, w, h, color);
    c.center(
        label,
        x + w / 2,
        y + 3,
        1,
        if selected { PAPER } else { MUTE },
    );
}
pub(super) fn draw(c: &mut Canvas<'_>, r: &Run) {
    let state = r.atelier_browser;
    let depth = r.room.saturating_add(1);
    let v = blueprint_browser::view(state, &GUNS, depth, r.atelier_sel);
    c.center("ОРУЖЕЙНЫЕ ЧЕРТЕЖИ", 192, 49, 2, ICE);
    for (i, g) in Group::ALL.into_iter().enumerate() {
        chip(
            c,
            group(i),
            g.label(),
            state.group == g,
            state.focus == Focus::Groups,
        );
    }
    for (i, f) in Filter::ALL.into_iter().enumerate() {
        chip(
            c,
            filter(i),
            f.label(),
            state.filter == f,
            state.focus == Focus::Filters,
        );
    }
    let slot = r
        .fusion
        .slots
        .iter()
        .position(|g| g.is_some_and(|g| g.weapon.index() == r.weapon))
        .map_or_else(|| "-".into(), |n| (n + 1).to_string());
    c.t(
        &format!("ЭТ. {depth} · ЗАР. {} · СЛ. {slot}", r.fusion.remaining()),
        218,
        84,
        1,
        GOLD,
    );
    for (i, &id) in v.ids.iter().enumerate() {
        let (x, y, w, h) = row(i);
        let spec = &GUNS[id];
        let selected = v.slot == Some(i);
        c.r(x, y, w, h, if selected { 0x443a3c } else { 0x22313c });
        if selected {
            c.border(
                x,
                y,
                w,
                h,
                if state.focus == Focus::Rows {
                    ICE
                } else {
                    GOLD
                },
            );
        }
        let badge = if id == r.active_gun_id() {
            "="
        } else if spec.unlock > depth {
            "X"
        } else {
            "+"
        };
        c.t(
            badge,
            x + 3,
            y + 1,
            1,
            if spec.unlock > depth { RED } else { ICE },
        );
        c.t(
            &format!("{:03} {}", id, clip(spec.name, 20)),
            x + 15,
            y + 1,
            1,
            PAPER,
        );
    }
    if v.total == 0 {
        c.t("НЕТ ПОДХОДЯЩИХ", 34, 116, 1, PAPER);
        c.t("СМЕНИТЕ ФИЛЬТР", 34, 129, 1, MUTE);
    } else if let Some(spec) = v.slot.and_then(|_| GUNS.get(r.atelier_sel)) {
        let g = blueprint_browser::groups(spec)
            .map(Group::label)
            .take(2)
            .collect::<Vec<_>>()
            .join(" / ");
        c.t(&clip(spec.name, 24), 201, 96, 1, PAPER);
        crate::gun_texture::draw(
            c.0,
            r.atelier_sel,
            PROFILE_ORIGIN,
            (1., 0.),
            PROFILE_SCALE,
            0,
            0,
        );
        c.t(&format!("РУБЕЖ {}", spec.unlock), 284, 113, 1, MUTE);
        c.t(&format!("{} КАДР.", spec.cooldown), 284, 124, 1, MUTE);
        c.t(&g, 201, 140, 1, ICE);
        c.wrap(spec.desc, 201, 149, 25, 4, PAPER);
    }
    let pages = v.total.div_ceil(ROWS);
    c.t(
        &format!(
            "{}/{}  ВСЕГО {}",
            if pages == 0 { 0 } else { v.page + 1 },
            pages,
            v.total
        ),
        29,
        178,
        1,
        ICE,
    );
    let enter = match r.bench_notice {
        4 => "ЕЩЁ ЗАКРЫТ",
        5 => "УЖЕ АКТИВНА",
        _ if v.total == 0 => "НЕТ МОДЕЛИ",
        _ if r.fusion.remaining() == 0 => "НЕТ ЗАРЯДОВ",
        _ if !can_submit(r) => "НЕДОСТУПНО",
        _ => "СОБРАТЬ / 1",
    };
    chip(c, APPLY, enter, can_submit(r), state.focus == Focus::Rows);
    c.t("↑ С 1-Й СТРОКИ: ВКЛАДКИ / ↓ НАЗАД", 29, 187, 1, ICE);
    c.t("PGUP/PGDN/HOME/END · ENTER · ESC", 29, 196, 1, GOLD);
}
pub fn route(
    r: &mut Run,
    dir: Option<crate::slot_grid::Direction>,
    shortcut: Option<Nav>,
    pointer_hit: Option<Hit>,
    pressed: bool,
    released: bool,
    enter: bool,
    cancel: bool,
) -> bool {
    use crate::slot_grid::Direction;
    if cancel {
        r.atelier_browser.submit_armed = None;
        return false;
    }
    if let Some(nav) = shortcut {
        r.atelier_browser.focus = Focus::Rows;
        r.atelier_browse(nav);
    } else if let Some(dir) = dir {
        let (x, y) = match dir {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        if let Some(id) =
            r.atelier_browser
                .arrow(&GUNS, r.room.saturating_add(1), r.atelier_sel, x, y)
        {
            r.atelier_sel = id;
            r.bench_notice = 0;
        }
    }
    if pressed {
        r.atelier_browser.submit_armed = None;
        match pointer_hit {
            Some(Hit::Group(g)) => {
                r.atelier_browser.focus = Focus::Groups;
                r.atelier_browse(Nav::Group(g));
            }
            Some(Hit::Filter(f)) => {
                r.atelier_browser.focus = Focus::Filters;
                r.atelier_browse(Nav::Filter(f));
            }
            Some(Hit::Row(n)) => {
                r.atelier_browser.focus = Focus::Rows;
                r.atelier_browse(Nav::Visible(n));
            }
            Some(Hit::Apply) if can_submit(r) => {
                r.atelier_browser.submit_armed = Some(r.atelier_sel);
            }
            _ => {}
        }
    }
    if released {
        let armed = r.atelier_browser.submit_armed.take();
        if pointer_hit == Some(Hit::Apply) && armed == Some(r.atelier_sel) && can_submit(r) {
            return true;
        }
    }
    if enter && r.atelier_browser.focus != Focus::Rows {
        r.atelier_browser.focus = Focus::Rows;
        return false;
    }
    enter
}

#[cfg(test)]
mod tests {
    use super::*;
    use sparkshaft::delve::Input;
    #[test]
    fn catalog_weapon_profile_cannot_cross_the_stats_gutter() {
        let mut raw = vec![0; 384 * 216 * 4];
        for i in 0..GUNS.len() {
            raw.fill(0);
            crate::gun_texture::draw(&mut raw, i, PROFILE_ORIGIN, (1., 0.), PROFILE_SCALE, 0, 0);
            let live = raw.chunks_exact(4).enumerate().filter(|(_, p)| p[3] != 0);
            for (at, _) in live {
                assert!(
                    at % 384 < 284 && (102..140).contains(&(at / 384)),
                    "gun {i} exceeds preview slot"
                );
            }
        }
    }
    #[test]
    fn half_open_chips_rows_and_explicit_click_only() {
        assert_eq!(hit(29, 68), Some(Hit::Group(Group::All)));
        assert_eq!(hit(68, 68), None);
        assert_eq!(hit(29, 82), Some(Hit::Filter(Filter::All)));
        assert_eq!(hit(29, 99), Some(Hit::Row(0)));
        assert_eq!(hit(194, 99), None);
        assert_eq!(hit(193, 176), Some(Hit::Apply));
        assert_eq!(hit(194, 176), None);
        let mut r = Run::new();
        r.resume_seeded(41, 0, 1, 55);
        (r.px, r.py) = r.bench_spot();
        r.step(Input {
            forge: true,
            ..Default::default()
        });
        r.step(Input {
            select: Some(5),
            confirm: true,
            ..Default::default()
        });
        assert!(r.atelier);
        r.atelier_browse(Nav::Filter(Filter::Eligible));
        r.atelier_browse(Nav::Last);
        let id = r.atelier_sel;
        let spent = r.fusion.remaining();
        assert!(can_submit(&r));
        assert!(!route(
            &mut r,
            None,
            None,
            Some(Hit::Apply),
            true,
            false,
            false,
            false
        ));
        assert!(!route(&mut r, None, None, None, false, true, false, false));
        assert_eq!(r.fusion.remaining(), spent);
        assert!(!route(
            &mut r,
            None,
            None,
            Some(Hit::Row(1)),
            true,
            false,
            false,
            false
        ));
        assert!(!route(
            &mut r,
            None,
            None,
            Some(Hit::Apply),
            false,
            true,
            false,
            false
        ));
        assert_eq!(r.fusion.remaining(), spent);
        r.atelier_browse(Nav::Last);
        assert_eq!(r.atelier_sel, id);
        assert!(!route(
            &mut r,
            None,
            None,
            Some(Hit::Apply),
            true,
            false,
            false,
            false
        ));
        let go = route(
            &mut r,
            None,
            None,
            Some(Hit::Apply),
            false,
            true,
            false,
            false,
        );
        assert!(go);
        r.step(Input {
            confirm: go,
            ..Default::default()
        });
        assert_eq!(r.fusion.remaining() + 1, spent);
        assert_eq!(r.active_gun_id(), id);
    }
}
