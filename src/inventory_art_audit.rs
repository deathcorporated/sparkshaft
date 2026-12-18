// SPDX-License-Identifier: GPL-3.0-only
//! Opt-in, read-only atlas that calls the actual inventory painters.
use crate::{
    font, hi_canvas,
    inventory_icons::{self as art, Frame},
    ui_icons::Icon,
};
use sparkshaft::{
    artifacts::ARTIFACTS,
    delve::melee::MeleeId,
    delve::supercraft_wave_a::MATERIALS,
    gun_catalog::GUNS,
    magic_catalog::{SCHOOLS, SPELLS, SPELLS_PER_SCHOOL},
    supercraft::RELIC_NAMES,
};
use std::{fmt::Write, fs, path::Path};

#[derive(Clone, Copy)]
enum Image {
    Icon(Icon),
    Tool(MeleeId),
    Material(usize),
}
struct Entry {
    id: usize,
    name: &'static str,
    source: String,
    image: Image,
}
struct Group {
    key: &'static str,
    title: String,
    entries: Vec<Entry>,
}
impl Group {
    fn new(
        key: &'static str,
        title: impl Into<String>,
        entries: impl Iterator<Item = Entry>,
    ) -> Self {
        Self {
            key,
            title: title.into(),
            entries: entries.collect(),
        }
    }
}
fn catalog() -> Vec<Group> {
    let mut groups = Vec::new();
    for (chassis, (key, title)) in [
        ("ranged-impulse", "СТВОЛЫ / ИМПУЛЬС"),
        ("ranged-fan", "СТВОЛЫ / ВЕЕР"),
        ("ranged-drill", "СТВОЛЫ / БУР"),
    ]
    .into_iter()
    .enumerate()
    {
        groups.push(Group::new(
            key,
            title,
            GUNS.iter()
                .enumerate()
                .filter(|(_, g)| g.chassis == chassis)
                .map(|(id, g)| Entry {
                    id,
                    name: g.name,
                    source: if g.unlock == 0 {
                        "STARTER".into()
                    } else {
                        format!("CATALOG DEPTH {}", g.unlock)
                    },
                    image: Image::Icon(Icon::Gun(id)),
                }),
        ));
    }
    groups.push(Group::new(
        "melee",
        "БЛИЖНИЕ ИНСТРУМЕНТЫ",
        MeleeId::ALL
            .iter()
            .copied()
            .enumerate()
            .map(|(id, t)| Entry {
                id,
                name: t.spec().name,
                source: "TOWN RACK".into(),
                image: Image::Tool(t),
            }),
    ));
    for (school, key) in ["necro", "fire", "ice", "fury", "agility"]
        .into_iter()
        .enumerate()
    {
        groups.push(Group::new(
            key,
            format!("ГРИМУАР / {}", SCHOOLS[school].to_uppercase()),
            SPELLS
                .iter()
                .enumerate()
                .skip(school * SPELLS_PER_SCHOOL)
                .take(SPELLS_PER_SCHOOL)
                .map(|(id, s)| Entry {
                    id,
                    name: s.name,
                    source: format!("TIER {}", s.tier),
                    image: Image::Icon(Icon::SpellId(id as u16)),
                }),
        ));
    }
    groups.push(Group::new(
        "artifact",
        "АРТЕФАКТЫ ГЕРОЯ",
        ARTIFACTS.iter().enumerate().map(|(id, a)| Entry {
            id,
            name: a.name,
            source: "HERO GEAR".into(),
            image: Image::Icon(Icon::Artifact(id)),
        }),
    ));
    let weapon = ["Кольцевая гравировка", "Печать метки", "Искра заклинания"];
    for (n, (key, title, names)) in [
        ("weapon-relic", "РЕЛИКВИИ / ВПАЙКА", weapon.as_slice()),
        (
            "ancient-relic",
            "РЕЛИКВИИ / СВЕРХКРАФТ",
            RELIC_NAMES.as_slice(),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        groups.push(Group::new(
            key,
            title,
            names.iter().enumerate().map(|(id, &name)| Entry {
                id,
                name,
                source: if n == 0 {
                    "MOUNTED ON WEAPON"
                } else {
                    "CONSUMED IN MASTER CRAFT"
                }
                .into(),
                image: Image::Icon(Icon::Relic(id + if n == 0 { 0 } else { 3 })),
            }),
        ));
    }
    groups.push(Group::new(
        "workshop-a",
        "МАСТЕРСКАЯ / МАТЕРИАЛЫ",
        MATERIALS.iter().enumerate().map(|(id, &name)| Entry {
            id,
            name,
            source: "WORKSHOP A LEDGER".into(),
            image: Image::Material(id),
        }),
    ));
    groups.push(Group::new(
        "supplies",
        "ПРИПАСЫ / ЧЕРТЕЖИ",
        [
            ("Жетон", Icon::Coin),
            ("Аптечка", Icon::Medkit),
            ("Чертёж", Icon::Blueprint),
            ("Муфта усиления", Icon::UpgradeKit),
            ("Пакет припасов", Icon::Supplies),
            ("Контракт", Icon::Contract),
        ]
        .into_iter()
        .enumerate()
        .map(|(id, (name, icon))| Entry {
            id,
            name,
            source: "ITEM CLASS PORTRAIT".into(),
            image: Image::Icon(icon),
        }),
    ));
    groups
}
const PANEL: u32 = 0x263543;
const INK: u32 = 0x141b27;
const METAL: u32 = 0x775747;
const BRASS: u32 = 0xe9ac71;
const PAPER: u32 = 0xf8ddb4;
const PALE: u32 = 0xa5dbc9;
const COLS: usize = 5;
const PAGE: usize = COLS * 4;
fn tile(i: usize) -> Frame {
    Frame {
        x: 9 + (i % COLS) as i32 * 74,
        y: 31 + (i / COLS) as i32 * 43,
        w: 70,
        h: 40,
    }
}
fn ink_box(t: Frame, portrait: Image) -> Frame {
    let (x, y, w, h) = match portrait {
        Image::Tool(_) => (22, 2, 33, 19),
        Image::Icon(Icon::Gun(_)) => (20, 1, 47, 20),
        _ => (22, 1, 37, 21),
    };
    Frame {
        x: t.x + x,
        y: t.y + y,
        w,
        h,
    }
}
fn name_lines(name: &str) -> [String; 2] {
    let upper = name.to_uppercase();
    let mut lines = [String::new(), String::new()];
    let mut rest = upper.as_str();
    for line in &mut lines {
        let Some((end, _)) = rest.char_indices().nth(11) else {
            line.push_str(rest);
            break;
        };
        let sample = &rest[..end];
        let split = sample
            .rfind(' ')
            .filter(|&i| sample[..i].chars().count() >= 4)
            .unwrap_or(end);
        line.push_str(&rest[..split]);
        rest = rest[split..].trim_start();
    }
    lines
}
fn paint(out: &mut [u8], group: &Group, page: usize, total: usize) {
    font::rect(out, 0, 0, 384, 216, PANEL);
    font::seam(out, 3, 3, 378, 210, BRASS, METAL);
    font::label(out, &group.title, 12, 10, 2, BRASS);
    font::label(out, &format!("{} / {}", page + 1, total), 329, 14, 1, PALE);
    for (i, entry) in group
        .entries
        .iter()
        .skip(page * PAGE)
        .take(PAGE)
        .enumerate()
    {
        let t = tile(i);
        font::rect(out, t.x, t.y, t.w, t.h, METAL);
        font::rect(out, t.x + 1, t.y + 1, t.w - 2, t.h - 2, INK);
        let frame = ink_box(t, entry.image);
        match entry.image {
            Image::Icon(icon) => art::draw(out, icon, frame, false),
            Image::Tool(tool) => art::melee(out, tool, frame),
            Image::Material(id) => art::material(out, id, frame, false),
        }
        let lines = name_lines(entry.name);
        font::label(out, &format!("{:03}", entry.id), t.x + 2, t.y + 2, 1, PALE);
        font::label(out, &lines[0], t.x + 2, t.y + 23, 1, PAPER);
        font::label(out, &lines[1], t.x + 2, t.y + 31, 1, PAPER);
    }
    font::label(out, "ИСКРОШАХТА / АЛЬБОМ ПРЕДМЕТОВ", 12, 207, 1, PALE);
}
fn export(dest: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dest)?;
    let mut index = String::from("group\tpage\trow\tcolumn\tid\tname\tprovenance\n");
    for g in catalog() {
        let pages = g.entries.len().div_ceil(PAGE);
        let mut out = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
        for p in 0..pages {
            paint(&mut out, &g, p, pages);
            fs::write(dest.join(format!("{}-{:02}.rgba", g.key, p + 1)), &out)?;
            for (i, e) in g.entries.iter().skip(p * PAGE).take(PAGE).enumerate() {
                writeln!(
                    index,
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    g.key,
                    p + 1,
                    i / COLS + 1,
                    i % COLS + 1,
                    e.id,
                    e.name,
                    e.source
                )
                .unwrap();
            }
        }
    }
    fs::write(dest.join("inventory-index.tsv"), index)
}

#[test]
fn stock_catalog_metadata_covers_each_playable_item_class_once() {
    let groups = catalog();
    let count = |prefix: &str| {
        groups
            .iter()
            .filter(|g| g.key.starts_with(prefix))
            .map(|g| g.entries.len())
            .sum::<usize>()
    };
    assert_eq!(count("ranged-"), GUNS.len());
    assert_eq!(count("melee"), MeleeId::ALL.len());
    assert_eq!(
        groups[4..9].iter().map(|g| g.entries.len()).sum::<usize>(),
        SPELLS.len()
    );
    assert_eq!(count("artifact"), ARTIFACTS.len());
    assert_eq!(count("weapon-relic") + count("ancient-relic"), 7);
    for g in &groups {
        let distinct = g
            .entries
            .iter()
            .map(|e| e.id)
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(distinct.len(), g.entries.len(), "{}", g.key);
        assert!(
            g.entries
                .iter()
                .all(|e| !e.name.contains(['\r', '\n', '\t']) && !name_lines(e.name)[0].is_empty())
        );
    }
    for i in 0..PAGE {
        let t = tile(i);
        assert!(t.x > 3 && t.x + t.w < 381 && t.y > 28 && t.y + t.h < 207);
    }
    if let Some(dest) = std::env::var_os("SPARK_INVENTORY_ART_ATLAS") {
        export(Path::new(&dest)).unwrap();
    }
}

#[test]
fn representative_catalog_portraits_remain_colored_inside_their_tiles_at_two_and_four_x() {
    use std::collections::HashSet;
    let mut out = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
    for g in catalog() {
        let n = g.entries.len();
        if n == 0 {
            continue;
        }
        for i in [0, n / 2, n - 1] {
            let t = tile(7);
            let e = &g.entries[i];
            let frame = ink_box(t, e.image);
            out.fill(0);
            match e.image {
                Image::Icon(icon) => art::draw(&mut out, icon, frame, false),
                Image::Tool(tool) => art::melee(&mut out, tool, frame),
                Image::Material(id) => art::material(&mut out, id, frame, false),
            }
            for step in [1, 2] {
                let mut colors = HashSet::new();
                for y in ((t.y - 5) * 4..(t.y + t.h + 5) * 4).step_by(step) {
                    for x in ((t.x - 5) * 4..(t.x + t.w + 5) * 4).step_by(step) {
                        let p = (y as usize * hi_canvas::WIDTH + x as usize) * 4;
                        if out[p + 3] == 0 {
                            continue;
                        }
                        assert!(
                            (t.x * 4..(t.x + t.w) * 4).contains(&x)
                                && (t.y * 4..(t.y + 22) * 4).contains(&y),
                            "portrait crossed tile or label: {} #{} at ({x},{y})",
                            g.key,
                            e.id
                        );
                        colors.insert([out[p], out[p + 1], out[p + 2]]);
                    }
                }
                assert!(
                    colors.len() >= 4,
                    "too few different colors at preview stride {step}: {} #{}",
                    g.key,
                    e.id
                );
            }
        }
    }
}
