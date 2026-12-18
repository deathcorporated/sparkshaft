// SPDX-License-Identifier: GPL-3.0-only
//! At-the-bench browsing is ephemeral. It deals in stable full-width catalog
//! indices and never fabricates, spends, equips, saves or changes an unlock.
use crate::gun_catalog::{GunSpec, Motion};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Group {
    #[default]
    All,
    Volley,
    Turn,
    Cover,
    Tempo,
    Support,
    Direct,
    Special,
}
impl Group {
    pub const ALL: [Self; 8] = [
        Self::All,
        Self::Volley,
        Self::Turn,
        Self::Cover,
        Self::Tempo,
        Self::Support,
        Self::Direct,
        Self::Special,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "ВСЕ",
            Self::Volley => "ЗАЛП",
            Self::Turn => "МАНЁВР",
            Self::Cover => "СТЕНЫ",
            Self::Tempo => "ТАКТ",
            Self::Support => "СВЯЗКА",
            Self::Direct => "ПРЯМОЙ",
            Self::Special => "ОСОБ.",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::All => "Все оружейные чертежи",
            Self::Volley => "Разнесённые направления",
            Self::Turn => "Повороты, дуги, самонаведение",
            Self::Cover => "Пробитие, обход и взаимодействие со стеной",
            Self::Tempo => "Отложенные заряды и смена темпа",
            Self::Support => "Поддержка и сочетания с другими действиями",
            Self::Direct => "Прямой полёт и контакт",
            Self::Special => "Особая траектория без более узкого тега",
        }
    }
}
/// Tags describe authored fire behavior, never gun names or ID bands.
/// A recipe can appear in more than one group. Ordered by usefulness in rows.
pub fn groups(g: &GunSpec) -> impl Iterator<Item = Group> {
    use Motion::*;
    let mut mask = 0u8;
    if g.pattern.len() >= 2
        && g.pattern
            .iter()
            .any(|b| (b.angle - g.pattern[0].angle).abs() > 0.035)
    {
        mask |= 1;
    }
    if g.pattern.iter().any(|b| b.delay > 0) {
        mask |= 8;
    }
    for b in g.pattern {
        if let Some(tag) = crate::ranged_aux_catalog::browser_tag(b.motion) {
            mask |= tag;
            continue;
        }
        // Later catalog waves may add semantics that this browser does not
        // yet know. Keep those visible and don't mislabel them as straight.
        #[allow(unreachable_patterns)]
        let family = match b.motion {
            Swerve | Seek | Return | Switchback | Dogleg | Glider | Guide | Lantern | Sidecar
            | Arc | Trolley | Crosswind | Wye | Hub | Lure | Mover | Pilot | RecoilStep
            | CarryBack => 2,
            Pierce | Reflect | Ghost | FaultPulse | Fracture | Skim | Seam | Traverse | Glance
            | Shadow | Braced | Shunt | ScreenBearer | BreachKey | Curtain | SideNotch
            | CurtainSalvage => 4,
            Stall | Ratchet | TimedPulse | Jam | Counterweight | Stay | Trip | Dock | Overtone
            | Beat | Dampen | SkipLead | ReleaseShot | FuseLoan | FuseWire | RecoveryTrade => 8,
            Brace | Signal | Intercept | Relay | Exposure | Beacon | Leash | Countervoice
            | VentCall | Conductor | Disarm | Unison | Insulate | Retort | RecoveryMark
            | GuardOffer | PairNode | LungeHarness => 16,
            Normal | Burst | Released | United | FanLane => 32,
            _ => 64,
        };
        mask |= family;
    }
    Group::ALL
        .into_iter()
        .skip(1)
        .enumerate()
        .filter_map(move |(i, g)| (mask & (1 << i) != 0).then_some(g))
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Eligible,
    Locked,
}
impl Filter {
    pub const ALL: [Self; 3] = [Self::All, Self::Eligible, Self::Locked];
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "ЛЮБЫЕ",
            Self::Eligible => "ОТКРЫТЫ",
            Self::Locked => "ЗАКРЫТЫ",
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Browser {
    pub focus: Focus,
    pub group: Group,
    pub filter: Filter,
    pub submit_armed: Option<usize>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    #[default]
    Rows,
    Groups,
    Filters,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Row(i8),
    Page(i8),
    First,
    Last,
    Group(Group),
    Filter(Filter),
    Visible(usize),
}
pub const ROWS: usize = 6;
pub fn visible_ids<'a>(
    browser: Browser,
    table: &'a [GunSpec],
    depth: usize,
) -> impl Iterator<Item = usize> + 'a {
    table.iter().enumerate().filter_map(move |(id, g)| {
        if browser.group != Group::All && !groups(g).any(|t| t == browser.group) {
            return None;
        }
        let eligible = g.unlock <= depth;
        match browser.filter {
            Filter::All => Some(id),
            Filter::Eligible if eligible => Some(id),
            Filter::Locked if !eligible => Some(id),
            _ => None,
        }
    })
}
#[derive(Debug)]
pub struct View {
    pub total: usize,
    pub page: usize,
    pub slot: Option<usize>,
    pub ids: Vec<usize>,
}
pub fn view(browser: Browser, table: &[GunSpec], depth: usize, selected: usize) -> View {
    let ids: Vec<_> = visible_ids(browser, table, depth).collect();
    let index = ids.binary_search(&selected).ok();
    let page = index.map_or(0, |i| i / ROWS);
    View {
        total: ids.len(),
        page,
        slot: index.map(|i| i % ROWS),
        ids: ids.into_iter().skip(page * ROWS).take(ROWS).collect(),
    }
}
impl Browser {
    pub fn arrow(
        &mut self,
        table: &[GunSpec],
        depth: usize,
        selected: usize,
        x: i8,
        y: i8,
    ) -> Option<usize> {
        match self.focus {
            Focus::Rows => {
                let first = visible_ids(*self, table, depth).next();
                if y < 0 && first.is_none_or(|id| id == selected) {
                    self.focus = Focus::Groups;
                    None
                } else {
                    self.choose(table, depth, selected, Nav::Row(y.signum() + x.signum()))
                }
            }
            Focus::Groups => {
                if y < 0 {
                    self.focus = Focus::Filters;
                }
                if y > 0 {
                    self.focus = Focus::Rows;
                }
                if x != 0 {
                    let nth = (self.group as i8 + x.signum()).rem_euclid(Group::ALL.len() as i8);
                    return self.choose(
                        table,
                        depth,
                        selected,
                        Nav::Group(Group::ALL[nth as usize]),
                    );
                }
                None
            }
            Focus::Filters => {
                if y > 0 {
                    self.focus = Focus::Groups;
                }
                if x != 0 {
                    let nth = (self.filter as i8 + x.signum()).rem_euclid(Filter::ALL.len() as i8);
                    return self.choose(
                        table,
                        depth,
                        selected,
                        Nav::Filter(Filter::ALL[nth as usize]),
                    );
                }
                None
            }
        }
    }

    /// Cursor-only input. Returns no selectable index for a genuinely empty filter.
    pub fn choose(
        &mut self,
        table: &[GunSpec],
        depth: usize,
        selected: usize,
        nav: Nav,
    ) -> Option<usize> {
        match nav {
            Nav::Group(g) => self.group = g,
            Nav::Filter(f) => self.filter = f,
            _ => {}
        }
        let ids: Vec<_> = visible_ids(*self, table, depth).collect();
        if ids.is_empty() {
            return None;
        }
        let old = ids.binary_search(&selected).ok();
        let i = old.unwrap_or(0);
        let next = match nav {
            Nav::First => 0,
            Nav::Last => ids.len() - 1,
            Nav::Row(delta) if old.is_some() => {
                (i as i128 + i128::from(delta)).rem_euclid(ids.len() as i128) as usize
            }
            Nav::Page(delta) => i
                .saturating_add_signed(isize::from(delta) * ROWS as isize)
                .min(ids.len() - 1),
            Nav::Visible(row) if row < ROWS => i / ROWS * ROWS + row,
            Nav::Visible(_) => return None,
            _ => i,
        };
        ids.get(next).copied()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::gun_catalog::GUNS;
    #[test]
    fn catalogs_use_real_motion_groups_and_reach_ids_past_a_byte() {
        assert!(GUNS.iter().all(|g| groups(g).next().is_some()));
        let big: Vec<_> = (0..280).map(|i| GUNS[i % GUNS.len()]).collect();
        let mut b = Browser::default();
        assert_eq!(b.choose(&big, 25, 0, Nav::Last), Some(279));
        let v = view(b, &big, 25, 279);
        assert_eq!(v.page, 46);
        assert_eq!(v.slot, Some(3));
        assert_eq!(b.choose(&big, 25, 279, Nav::Page(1)), Some(279));
        assert_eq!(b.choose(&big, 25, 279, Nav::Visible(5)), None);
        assert_eq!(b.choose(&big, 25, 0, Nav::Row(-1)), Some(279));
        assert_eq!(b.choose(&big, 25, 249, Nav::Page(1)), Some(255));
        assert_eq!(b.choose(&big, 25, 255, Nav::Page(1)), Some(261));
    }
    #[test]
    fn filtering_cannot_make_a_locked_weapon_selectable_for_fabrication() {
        let mut b = Browser::default();
        let selected = b
            .choose(&GUNS, 3, 93, Nav::Filter(Filter::Eligible))
            .unwrap();
        assert!(GUNS[selected].unlock <= 3);
        let view = view(b, &GUNS, 3, selected);
        assert!(view.ids.iter().all(|&i| GUNS[i].unlock <= 3));
        assert_eq!(
            b.choose(&GUNS, usize::MAX, selected, Nav::Filter(Filter::Locked)),
            None
        );
        assert!(view.total > 0);
        assert_eq!(b.choose(&[], 0, usize::MAX, Nav::Last), None);
    }
}
