pub const ROUTE_NAMES: [&str; 3] = ["ШТОЛЬНЯ", "ПЕРЕГРУЗКА", "ТАЙНИК"];
pub const ROUTE_HINTS: [&str; 3] = [
    "Одна группа. Обычный верстак.",
    "Две волны. Ядро за новый рубеж.",
    "Новая арена. Реликвия на верстаке.",
];
pub const RELICS: [(&str, &str); 8] = [
    ("Искра прыжка", "Прыжок выпускает искру вниз по ходу."),
    ("Компас", "Рикошет начинает доворачивать к противнику."),
    (
        "Чистый разряд",
        "При попадании по тебе близкие вражеские искры гаснут.",
    ),
    (
        "Обратный контур",
        "Пойманный диск сразу готов к новому броску.",
    ),
    (
        "Смена фаз",
        "Первый выстрел после смены оружия даёт боковую искру.",
    ),
    ("Сопло", "Стрельба вниз в воздухе приподнимает бойца."),
    (
        "Страховка",
        "Первый провал в шахту возвращает без потери корпуса.",
    ),
    (
        "Гаситель",
        "Взрыв твоего снаряда стирает вражеские выстрелы.",
    ),
];
pub const ARMORY: [(usize, &str, &str, u32); 6] = [
    (0, "ИСКРОМЁТ", "Прямой быстрый огонь.", 0),
    (1, "ОСКОЛОЧНИК", "Широкий веер со старта.", 2),
    (3, "БЛИКОДИСК", "Рикошет и возврат.", 4),
    (5, "КАПКАН", "Ловушки перед боем.", 7),
    (8, "ДВУПОЛЯР", "Две искры с разными дугами.", 10),
    (11, "КУЗНЕЭХО", "Кольцо проходит туда и обратно.", 14),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    pub bank: u32,
    pub owned: u8,
    pub starter: usize,
    pub best: usize,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            bank: 0,
            owned: 1,
            starter: 0,
            best: 0,
        }
    }
}
impl Profile {
    pub fn encode(self) -> String {
        format!(
            "sparkshaft-profile-v1 {} {} {} {}\n",
            self.bank, self.owned, self.starter, self.best
        )
    }
    pub fn decode(s: &str) -> Option<Self> {
        if s.len() > 100 {
            return None;
        }
        let mut f = s.split_whitespace();
        if f.next()? != "sparkshaft-profile-v1" {
            return None;
        }
        let v = Self {
            bank: f.next()?.parse().ok()?,
            owned: f.next()?.parse().ok()?,
            starter: f.next()?.parse().ok()?,
            best: f.next()?.parse().ok()?,
        };
        if v.bank > 999
            || v.owned & 1 == 0
            || v.owned >= 64
            || v.starter >= ARMORY.len()
            || v.owned & (1 << v.starter) == 0
            || v.best > crate::level::ROOM_COUNT
            || f.next().is_some()
        {
            None
        } else {
            Some(v)
        }
    }
}
pub fn routes(next: usize) -> Vec<usize> {
    let n = next % crate::level::SECTOR_LEN;
    if n == 0 || n == crate::level::SECTOR_LEN - 1 {
        vec![0]
    } else if n == 1 || n % 3 == 0 {
        vec![0, 1, 2]
    } else if n % 3 == 1 {
        vec![0, 1]
    } else {
        vec![0, 2]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routes_always_offer_free_and_bosses_are_fixed() {
        for n in 1..crate::level::ROOM_COUNT {
            let r = routes(n);
            assert_eq!(r.first(), Some(&0));
            assert!(r.len() <= 3);
        }
        for n in [0, 11, 12, 23, 24, 35, 36, 47] {
            assert_eq!(routes(n), [0]);
        }
    }
    #[test]
    fn profile_roundtrip_and_validation() {
        let p = Profile {
            bank: 8,
            owned: 5,
            starter: 2,
            best: 17,
        };
        assert_eq!(Profile::decode(&p.encode()), Some(p));
        assert!(Profile::decode("sparkshaft-profile-v1 9 1 4 0").is_none());
    }
}
