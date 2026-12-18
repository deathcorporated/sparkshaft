// SPDX-License-Identifier: GPL-3.0-only
//! Persisted user preferences. The presentation layer applies these to its
//! audio sinks, window, and cosmetic effects.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub music: u8,
    pub effects: u8,
    pub fullscreen: bool,
    pub reduced: bool,
    pub auto_aim: bool,
    pub target_marker: bool,
    pub hints: bool,
    pub mouse_combat: bool,
    pub window_scale: u8,
    pub high_contrast: bool,
    pub battle_hints: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            music: 30,
            effects: 46,
            fullscreen: false,
            reduced: false,
            auto_aim: true,
            target_marker: true,
            hints: true,
            mouse_combat: false,
            window_scale: 3,
            high_contrast: false,
            battle_hints: false,
        }
    }
}

impl Options {
    pub const ROWS: usize = 9;
    pub const STEP: i16 = 10;

    /// Applies a single menu movement. Rows 0 and 1 step their level;
    /// rows 2 through 7 toggle; row 8 chooses a window size.
    pub fn adjust(&mut self, row: usize, dir: i8) -> bool {
        if dir == 0 {
            return false;
        }
        let before = *self;
        let step = i16::from(dir.signum()) * Self::STEP;
        match row {
            0 => self.music = (i16::from(self.music) + step).clamp(0, 100) as u8,
            1 => self.effects = (i16::from(self.effects) + step).clamp(0, 100) as u8,
            2 => self.fullscreen = !self.fullscreen,
            3 => self.reduced = !self.reduced,
            4 => self.auto_aim = !self.auto_aim,
            5 => self.target_marker = !self.target_marker,
            6 => self.hints = !self.hints,
            7 => self.mouse_combat = !self.mouse_combat,
            8 => {
                self.window_scale =
                    (i16::from(self.window_scale) + i16::from(dir.signum())).clamp(2, 4) as u8
            }
            _ => {}
        }
        *self != before
    }

    pub fn encode(self) -> String {
        format!(
            "o5:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}",
            self.music,
            self.effects,
            u8::from(self.fullscreen),
            u8::from(self.reduced),
            u8::from(self.auto_aim),
            u8::from(self.target_marker),
            u8::from(self.hints),
            u8::from(self.mouse_combat),
            self.window_scale,
            u8::from(self.high_contrast),
            u8::from(self.battle_hints),
        )
    }

    /// Accepts only a single canonical token. Callers reading a text file
    /// should strip its framing newline before decoding.
    pub fn decode(token: &str) -> Option<Self> {
        fn level(raw: &str) -> Option<u8> {
            if raw.is_empty()
                || raw.len() > 3
                || (raw.len() > 1 && raw.starts_with('0'))
                || !raw.bytes().all(|byte| byte.is_ascii_digit())
            {
                return None;
            }
            raw.parse::<u8>().ok().filter(|&value| value <= 100)
        }
        fn flag(raw: &str) -> Option<bool> {
            match raw {
                "0" => Some(false),
                "1" => Some(true),
                _ => None,
            }
        }
        let mut fields = token.split(':');
        let version = match fields.next()? {
            "o1" => 1,
            "o2" => 2,
            "o3" => 3,
            "o4" => 4,
            "o5" => 5,
            _ => return None,
        };
        let result = Self {
            music: level(fields.next()?)?,
            effects: level(fields.next()?)?,
            fullscreen: flag(fields.next()?)?,
            reduced: flag(fields.next()?)?,
            auto_aim: version < 2 || flag(fields.next()?)?,
            target_marker: version < 3 || flag(fields.next()?)?,
            hints: version < 3 || flag(fields.next()?)?,
            mouse_combat: version >= 4 && flag(fields.next()?)?,
            window_scale: if version < 4 {
                3
            } else {
                match fields.next()? {
                    "2" => 2,
                    "3" => 3,
                    "4" => 4,
                    _ => return None,
                }
            },
            high_contrast: version >= 5 && flag(fields.next()?)?,
            battle_hints: version >= 5 && flag(fields.next()?)?,
        };
        fields.next().is_none().then_some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessibility_flags_are_independent_and_legacy_values_retained() {
        for previous in [
            "o1:17:54:0:1",
            "o2:17:54:0:1:0",
            "o3:17:54:0:1:0:0:1",
            "o4:17:54:0:1:0:0:1:1:2",
        ] {
            let mut o = Options::decode(previous).unwrap();
            assert!(!o.high_contrast && !o.battle_hints);
            assert!(!o.fullscreen && o.reduced);
            assert_eq!((o.music, o.effects), (17, 54));
            o.high_contrast = true;
            assert_eq!(Options::decode(&o.encode()), Some(o));
            o.battle_hints = true;
            o.high_contrast = false;
            assert_eq!(Options::decode(&o.encode()), Some(o));
        }
        assert!(Options::decode("o5:17:54:0:1:0:0:1:1:2:1").is_none());
        assert!(Options::decode("o5:17:54:0:1:0:0:1:1:2:1:4").is_none());
    }

    #[test]
    fn step_direction_and_boundary_are_bounded() {
        let mut options = Options::default();
        assert_eq!((options.music, options.effects), (30, 46));
        assert!(options.adjust(1, i8::MIN));
        assert_eq!(options.effects, 36);
        for _ in 0..10 {
            options.adjust(1, -1);
            options.adjust(0, i8::MAX);
        }
        assert_eq!((options.music, options.effects), (100, 0));
        assert!(!options.adjust(0, 1));
        assert!(!options.adjust(1, -1));
        assert!(options.adjust(0, -1));
        assert_eq!(options.music, 90);
    }

    #[test]
    fn toggles_and_defaults_can_be_saved_and_restored() {
        let mut options = Options::default();
        assert!(!options.adjust(Options::ROWS, 1));
        assert!(!options.adjust(2, 0));
        assert!(options.adjust(2, -1));
        assert!(options.adjust(3, 1));
        assert_eq!(options.encode(), "o5:30:46:1:1:1:1:1:0:3:0:0");
        assert!(Options::decode("o1:30:46:0:0").unwrap().auto_aim);
        assert!(options.adjust(4, 1));
        assert!(!Options::decode(&options.encode()).unwrap().auto_aim);
        assert!(options.adjust(4, -1));
        assert!(options.adjust(5, 1));
        assert!(options.adjust(6, -1));
        assert_eq!(Options::decode(&options.encode()), Some(options));
        assert!(!options.target_marker && !options.hints);
        assert!(options.adjust(5, -1));
        assert!(options.adjust(6, 1));
        assert_eq!(Options::decode(&options.encode()), Some(options));
        assert_eq!(Options::decode("o1:0:100:0:1").unwrap().effects, 100);
        assert!(options.adjust(2, 1));
        assert!(options.adjust(3, -1));
        assert_eq!(options, Options::default());
    }

    #[test]
    fn old_options_keep_values_and_default_new_settings_to_on() {
        let o1 = Options::decode("o1:15:75:1:0").unwrap();
        let o2 = Options::decode("o2:15:75:1:0:0").unwrap();
        assert_eq!(
            (o1.music, o1.effects, o1.fullscreen, o1.reduced),
            (15, 75, true, false)
        );
        assert_eq!(
            o2,
            Options {
                auto_aim: false,
                ..o1
            }
        );
        assert!(o1.auto_aim && o1.target_marker && o1.hints);
        let mut o3 = Options::decode("o3:15:75:1:0:0:0:1").unwrap();
        assert!(!o3.mouse_combat);
        assert_eq!(o3.window_scale, 3);
        assert!(o3.adjust(7, 1));
        assert!(o3.adjust(8, 1));
        assert!(!o3.adjust(8, 1));
        assert_eq!(Options::decode(&o3.encode()), Some(o3));
    }

    #[test]
    fn malformed_truncated_and_multiline_saves_rejected() {
        for token in [
            "",
            "o0:30:46:0:0",
            "o1:30:46:0",
            "o1:30:46:0:0:",
            "o1::46:0:0",
            "o1:30:101:0:0",
            "o1:256:46:0:0",
            "o1:+30:46:0:0",
            "o1:-30:46:0:0",
            "o1:030:46:0:0",
            "o1:30:46:true:0",
            "o1:30:46:0:2",
            " o1:30:46:0:0",
            "o1:30:46:0:0\n",
            "o1:30:46:0:0\no1:30:46:0:0",
            "o2:30:46:0:0",
            "o2:30:46:0:0:2",
            "o1:30:46:0:0:0",
            "o2:30:46:0:0:0:1",
            "o3:30:46:0:0:1:0",
            "o3:30:46:0:0:1:2:0",
            "o3:30:46:0:0:1:0:2",
            "o3:30:46:0:0:1:0:0:",
            "o4:30:46:0:0:1:0:0:1",
            "o4:30:46:0:0:1:0:0:1:5",
            "o4:30:46:0:0:1:0:0:1:03",
            "o4:30:46:0:0:1:0:0:2:3",
        ] {
            assert_eq!(Options::decode(token), None, "{token:?}");
        }
    }
}
