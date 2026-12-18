// SPDX-License-Identifier: GPL-3.0-only
//! Rebindable game-window keys. No globals or input capture outside Bevy's window.
//! Esc, Enter and numpad Enter are fixed UI recovery keys.
use bevy::prelude::{ButtonInput, KeyCode};
use std::{
    fmt, fs,
    io::{self, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

pub const FILE_NAME: &str = "controls-v1.txt";
const MAX_BYTES: u64 = 8192;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Context {
    Global,
    Fight,
    FieldMove,
    FieldTool,
    PairSetup,
    Rack,
    Fork,
    Bench,
    Town,
    TownWalk,
    Grimoire,
    Artifacts,
    Menu,
    Title,
    RunSummary,
}

impl Context {
    fn overlaps(self, other: Self) -> bool {
        use Context::*;
        self == other
            || self == Global
            || other == Global
            || matches!(
                (self, other),
                (FieldMove, Fight | Fork | FieldTool)
                    | (Fight | Fork | FieldTool, FieldMove)
                    | (FieldTool, Fight | Fork)
                    | (Fight | Fork, FieldTool)
                    | (PairSetup, Menu | Fork | FieldMove | FieldTool)
                    | (Menu | Fork | FieldMove | FieldTool, PairSetup)
                    | (Rack, Menu)
                    | (Menu, Rack)
                    | (TownWalk, Town)
                    | (Town, TownWalk)
                    | (
                        Menu,
                        Title | Town | Grimoire | Artifacts | Fork | Bench | RunSummary
                    )
                    | (
                        Title | Town | Grimoire | Artifacts | Fork | Bench | RunSummary,
                        Menu
                    )
            )
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Trigger {
    Press,
    Hold,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Binding {
    pub primary: KeyCode,
    pub secondary: Option<KeyCode>,
}
impl Binding {
    pub fn label(self) -> String {
        let primary = key_label(self.primary);
        self.secondary.map_or_else(
            || primary.to_owned(),
            |key| format!("{primary} / {}", key_label(key)),
        )
    }
}

macro_rules! actions {
    ($( $action:ident, $context:ident, $trigger:ident, $id:literal, $label:literal, $primary:ident, $secondary:expr; )+) => {
        #[derive(Debug, Clone, Copy, Eq, PartialEq)]
        #[repr(usize)]
        pub enum Action { $($action,)+ }
        impl Action {
            pub const ALL: &'static [Self] = &[$(Self::$action,)+];
            pub const fn id(self) -> &'static str { match self { $(Self::$action=>$id,)+ } }
            pub const fn label(self) -> &'static str { match self { $(Self::$action=>$label,)+ } }
            pub const fn trigger(self) -> Trigger { match self { $(Self::$action=>Trigger::$trigger,)+ } }
            pub const fn context(self) -> Context { match self { $(Self::$action=>Context::$context,)+ } }
            pub const fn default_binding(self) -> Binding {
                match self { $(Self::$action=>Binding { primary: KeyCode::$primary, secondary:$secondary },)+ }
            }
        }
    };
}
actions! {
    MoveLeft, FieldMove, Hold, "move-left", "Движение влево", KeyA, None;
    MoveRight, FieldMove, Hold, "move-right", "Движение вправо", KeyD, None;
    MoveUp, FieldMove, Hold, "move-up", "Движение вверх", KeyW, None;
    MoveDown, FieldMove, Hold, "move-down", "Движение вниз", KeyS, None;
    AimLeft, Fight, Hold, "aim-left", "Прицел влево", ArrowLeft, None;
    AimRight, Fight, Hold, "aim-right", "Прицел вправо", ArrowRight, None;
    AimUp, Fight, Hold, "aim-up", "Прицел вверх", ArrowUp, None;
    AimDown, Fight, Hold, "aim-down", "Прицел вниз", ArrowDown, None;
    Fire, Fight, Hold, "fire", "Огонь", KeyJ, Some(KeyCode::KeyX);
    Dodge, Fight, Press, "dodge", "Рывок", Space, Some(KeyCode::ShiftLeft);
    Interact, Fight, Press, "interact", "Взаимодействие / пропуск награды", KeyF, None;
    Tool, FieldTool, Press, "tool", "Инструмент / мех", KeyG, None;
    Medkit, Fight, Press, "medkit", "Аптечка", KeyV, None;
    SwitchMelee, Fight, Press, "melee-mode", "Ближний / дальний бой", KeyY, None;
    SwitchWeapon, Fight, Press, "weapon-cycle", "Сменить оружие", Tab, Some(KeyCode::KeyR);
    Spell1, Fight, Press, "spell-1", "Заклинание 1", KeyQ, None;
    Spell2, Fight, Press, "spell-2", "Заклинание 2", KeyE, None;
    Spell3, Fight, Press, "spell-3", "Заклинание 3", Digit1, None;
    Spell4, Fight, Press, "spell-4", "Заклинание 4", Digit2, None;
    Spell5, Fight, Press, "spell-5", "Заклинание 5", Digit3, None;
    ForkEnter, Fork, Press, "fork-enter", "Войти в выбранную комнату", Space, None;
    ForkScrap, Fork, Press, "fork-scrap", "Разобрать награду", KeyX, None;
    ForkInteract, Fork, Press, "fork-interact", "Открыть тайник / верстак", KeyF, None;
    BenchInteract, Bench, Press, "bench-interact", "Закрыть верстак", KeyF, None;
    BenchSwitch, Bench, Press, "bench-cycle", "Сменить оружие на верстаке", Tab, Some(KeyCode::KeyR);
    TownMoveLeft, TownWalk, Hold, "town-walk-left", "Посёлок: влево", ArrowLeft, Some(KeyCode::KeyA);
    TownMoveRight, TownWalk, Hold, "town-walk-right", "Посёлок: вправо", ArrowRight, Some(KeyCode::KeyD);
    TownMoveUp, TownWalk, Hold, "town-walk-up", "Посёлок: вверх", ArrowUp, Some(KeyCode::KeyW);
    TownMoveDown, TownWalk, Hold, "town-walk-down", "Посёлок: вниз", ArrowDown, Some(KeyCode::KeyS);
    TownArmory, Town, Press, "town-melee", "Стойка ближнего боя", KeyL, None;
    TownTalk, Town, Press, "town-talk", "Говорить", KeyF, None;
    TownTools, Town, Press, "town-tools", "Инструменты посёлка", KeyG, None;
    TownMagic, Town, Press, "town-magic", "Гримуар", KeyB, None;
    TownMagicTab, Grimoire, Press, "town-magic-tab", "Вкладка гримуара", Tab, None;
    TownMagicClear, Grimoire, Press, "town-magic-clear", "Убрать чары со слота", KeyC, None;
    ArtifactTab, Artifacts, Press, "town-artifact-tab", "Вкладка артефактов", Tab, None;
    ArtifactRemove, Artifacts, Press, "town-artifact-remove", "Снять артефакт", KeyX, None;
    ArtifactUpgrade, Artifacts, Press, "town-artifact-upgrade", "Улучшить артефакт", KeyU, None;
    Bag, Global, Press, "bag", "Инвентарь", KeyI, None;
    Settings, Global, Press, "settings", "Настройки", KeyO, Some(KeyCode::F10);
    Guide, Global, Press, "guide", "Справочник", KeyK, None;
    Mute, Global, Press, "mute", "Звук включить / выключить", KeyM, None;
    MenuLeft, Menu, Press, "menu-left", "Меню: влево", ArrowLeft, Some(KeyCode::KeyA);
    MenuRight, Menu, Press, "menu-right", "Меню: вправо", ArrowRight, Some(KeyCode::KeyD);
    MenuUp, Menu, Press, "menu-up", "Меню: вверх", ArrowUp, Some(KeyCode::KeyW);
    MenuDown, Menu, Press, "menu-down", "Меню: вниз", ArrowDown, Some(KeyCode::KeyS);
    NewGame, Title, Press, "new-game", "Новая игра", KeyN, None;
    ReturnTown, RunSummary, Press, "return-town", "Вернуться в посёлок", KeyH, None;
    StartEndless, RunSummary, Press, "start-endless", "Начать бесконечный спуск", Digit3, None;
    PairConsole, PairSetup, Press, "pair-console", "Стенд парных механизмов", KeyP, None;
    RackSlot, Rack, Press, "rack-slot", "Стойка: поменять слот", Tab, None;
    TownTraining, Town, Press, "town-training", "Учебная площадка", KeyT, None;
    TownMagicScrap, Grimoire, Press, "town-magic-scrap", "Разобрать заклинание", KeyX, None;
}

macro_rules! key_tokens {
    ($($key:ident => $tag:literal,)+) => {
        fn token(key:KeyCode) -> Option<&'static str> {
            match key { $(KeyCode::$key=>Some($tag),)+ _=>None }
        }
        fn from_token(tag:&str) -> Option<KeyCode> {
            match tag { $($tag=>Some(KeyCode::$key),)+ _=>None }
        }
        fn key_candidates() -> &'static [KeyCode] { &[$(KeyCode::$key,)+] }
    };
}
key_tokens! {
    KeyA => "A",
    KeyB => "B",
    KeyC => "C",
    KeyD => "D",
    KeyE => "E",
    KeyF => "F",
    KeyG => "G",
    KeyH => "H",
    KeyI => "I",
    KeyJ => "J",
    KeyK => "K",
    KeyL => "L",
    KeyM => "M",
    KeyN => "N",
    KeyO => "O",
    KeyP => "P",
    KeyQ => "Q",
    KeyR => "R",
    KeyS => "S",
    KeyT => "T",
    KeyU => "U",
    KeyV => "V",
    KeyW => "W",
    KeyX => "X",
    KeyY => "Y",
    KeyZ => "Z",
    Digit0 => "0",
    Digit1 => "1",
    Digit2 => "2",
    Digit3 => "3",
    Digit4 => "4",
    Digit5 => "5",
    Digit6 => "6",
    Digit7 => "7",
    Digit8 => "8",
    Digit9 => "9",
    ArrowLeft => "Left",
    ArrowRight => "Right",
    ArrowUp => "Up",
    ArrowDown => "Down",
    Space => "Space",
    ShiftLeft => "Shift",
    ControlLeft => "Ctrl",
    Tab => "Tab",
    Backspace => "Backspace",
    F1 => "F1",
    F2 => "F2",
    F3 => "F3",
    F4 => "F4",
    F5 => "F5",
    F6 => "F6",
    F7 => "F7",
    F8 => "F8",
    F9 => "F9",
    F10 => "F10",
    F11 => "F11",
    F12 => "F12",
}
fn normalized(key: KeyCode) -> KeyCode {
    match key {
        KeyCode::ShiftRight => KeyCode::ShiftLeft,
        KeyCode::ControlRight => KeyCode::ControlLeft,
        other => other,
    }
}
pub fn key_label(key: KeyCode) -> &'static str {
    match normalized(key) {
        KeyCode::ArrowUp => "↑",
        KeyCode::ArrowDown => "↓",
        KeyCode::ArrowLeft => "←",
        KeyCode::ArrowRight => "→",
        KeyCode::Enter | KeyCode::NumpadEnter => "Enter",
        KeyCode::Escape => "Esc",
        KeyCode::Space => "Пробел",
        other => token(other).unwrap_or("—"),
    }
}

/// Primary shortcut for tight action cues; the controls menu shows full names
/// and secondary shortcuts. Key caps need at most three monospaced cells.
pub fn quick_key(controls: Option<&Controls>, action: Action) -> &'static str {
    let key = controls.map_or_else(|| action.default_binding(), |c| c.binding(action)).primary;
    match normalized(key) {
        KeyCode::Space => "SPC",
        KeyCode::ShiftLeft => "SHF",
        KeyCode::ControlLeft => "CTL",
        KeyCode::Backspace => "BSP",
        KeyCode::Tab => "TAB",
        _ => key_label(key),
    }
}
pub(crate) const SPELL_ACTIONS: [Action;5] =
    [Action::Spell1,Action::Spell2,Action::Spell3,Action::Spell4,Action::Spell5];

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ChangeError {
    Reserved,
    Unsupported,
    Duplicate,
    LastKey,
    Conflict(Action),
}
impl fmt::Display for ChangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reserved => f.write_str("Esc и Enter всегда доступны в меню"),
            Self::Unsupported => f.write_str("Эта клавиша не поддерживается"),
            Self::Duplicate => f.write_str("Эта клавиша уже назначена действию"),
            Self::LastKey => f.write_str("Действию нужна хотя бы одна клавиша"),
            Self::Conflict(action) => write!(f, "Клавиша уже занята: {}", action.label()),
        }
    }
}

pub struct Controls {
    bindings: [Binding; Action::ALL.len()],
}
impl Clone for Controls {
    fn clone(&self) -> Self {
        Self {
            bindings: self.bindings,
        }
    }
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            bindings: std::array::from_fn(|i| Action::ALL[i].default_binding()),
        }
    }
}
impl Controls {
    pub fn binding(&self, action: Action) -> Binding {
        self.bindings[action as usize]
    }

    /// Call only for actions active in the current game UI state.
    pub fn just(&self, keys: &ButtonInput<KeyCode>, action: Action) -> bool {
        action.trigger() == Trigger::Press && self.check(action, |key| keys.just_pressed(key))
    }
    /// Call only for actions active in the current game UI state.
    pub fn held(&self, keys: &ButtonInput<KeyCode>, action: Action) -> bool {
        action.trigger() == Trigger::Hold && self.check(action, |key| keys.pressed(key))
    }
    fn check(&self, action: Action, mut query: impl FnMut(KeyCode) -> bool) -> bool {
        self.keys(action).into_iter().flatten().any(|key| {
            query(key)
                || (key == KeyCode::ShiftLeft && query(KeyCode::ShiftRight))
                || (key == KeyCode::ControlLeft && query(KeyCode::ControlRight))
        })
    }
    pub fn snapshot(&self, keys: &ButtonInput<KeyCode>) -> Actions {
        Actions(std::array::from_fn(|i| {
            let action = Action::ALL[i];
            match action.trigger() {
                Trigger::Press => self.just(keys, action),
                Trigger::Hold => self.held(keys, action),
            }
        }))
    }
    pub fn confirm(keys: &ButtonInput<KeyCode>) -> bool {
        keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
    }
    pub fn cancel(keys: &ButtonInput<KeyCode>) -> bool {
        keys.just_pressed(KeyCode::Escape)
    }

    fn keys(&self, action: Action) -> [Option<KeyCode>; 3] {
        let binding = self.binding(action);
        let legacy_ctrl = (action == Action::Fire && binding == action.default_binding())
            .then_some(KeyCode::ControlLeft);
        let escape_to_settings = (action == Action::Settings).then_some(KeyCode::F10);
        [
            Some(binding.primary),
            binding.secondary,
            legacy_ctrl.or(escape_to_settings),
        ]
    }
    pub fn set(
        &mut self,
        action: Action,
        primary: Option<KeyCode>,
        secondary: Option<KeyCode>,
    ) -> Result<(), ChangeError> {
        let primary = primary.map(validate_key).transpose()?;
        let secondary = secondary.map(validate_key).transpose()?;
        let binding = match (primary, secondary) {
            (None, None) => return Err(ChangeError::LastKey),
            (Some(a), Some(b)) if a == b => return Err(ChangeError::Duplicate),
            (Some(a), b) => Binding {
                primary: a,
                secondary: b,
            },
            (None, Some(b)) => Binding {
                primary: b,
                secondary: None,
            },
        };
        let previous = std::mem::replace(&mut self.bindings[action as usize], binding);
        if let Some(other) = self.conflict(action) {
            self.bindings[action as usize] = previous;
            return Err(ChangeError::Conflict(other));
        }
        Ok(())
    }
    fn conflict(&self, action: Action) -> Option<Action> {
        self.conflict_in(action, Action::ALL)
    }
    fn conflict_in(&self, action: Action, active: &[Action]) -> Option<Action> {
        active.iter().copied().find(|&other| {
            action != other
                && (action.context().overlaps(other.context())
                    || matches!(
                        (action, other),
                        (Action::TownMagic, Action::TownMagicScrap)
                            | (Action::TownMagicScrap, Action::TownMagic)
                    ))
                && self.keys(action).iter().flatten().any(|key| {
                    self.keys(other)
                        .iter()
                        .flatten()
                        .any(|other_key| key == other_key)
                })
        })
    }
    pub fn encode(&self) -> String {
        self.encode_rows("controls-v4", Action::ALL)
    }
    fn encode_rows(&self, version: &str, actions: &[Action]) -> String {
        let mut out = String::from(version);
        out.push('\n');
        for &action in actions {
            let binding = self.binding(action);
            out.push_str(action.id());
            out.push(':');
            out.push_str(token(binding.primary).unwrap());
            if let Some(key) = binding.secondary {
                out.push(',');
                out.push_str(token(key).unwrap());
            }
            out.push('\n');
        }
        out
    }
    /// Released v1–v3 preserve all existing assignments.
    /// Missing actions choose a free default in order without changing earlier
    /// assignments. Loading never writes the options file.
    pub fn decode(raw: &str) -> Option<Self> {
        if raw.len() as u64 > MAX_BYTES || !raw.ends_with('\n') {
            return None;
        }
        let mut rows = raw.lines();
        let version = rows.next()?;
        let v1 = &Action::ALL[..=Action::StartEndless as usize];
        let v2 = &Action::ALL[..=Action::RackSlot as usize];
        let v3 = &Action::ALL[..=Action::TownTraining as usize];
        let expected = match version {
            "controls-v1" => v1,
            "controls-v2" => v2,
            "controls-v3" => v3,
            "controls-v4" => Action::ALL,
            _ => return None,
        };
        let mut result = Self::default();
        for &action in expected {
            let (id, values) = rows.next()?.split_once(':')?;
            if id != action.id() {
                return None;
            }
            let mut values = values.split(',');
            let primary = from_token(values.next()?)?;
            let secondary = match values.next() {
                Some(tag) => Some(from_token(tag)?),
                None => None,
            };
            if secondary == Some(primary) || values.next().is_some() {
                return None;
            }
            result.bindings[action as usize] = Binding { primary, secondary };
        }
        if rows.next().is_some() || result.encode_rows(version, expected) != raw {
            return None;
        }
        if version == "controls-v1" {
            // Reproduce .14's P/rack fallback, ignoring the new training row
            // until the prior schema is resolved.
            for new_action in [Action::PairConsole, Action::RackSlot] {
                result.fit_missing(new_action, v2)?;
            }
        }
        if matches!(version, "controls-v1" | "controls-v2") {
            result.fit_missing(Action::TownTraining, v3)?;
        }
        if version != "controls-v4" {
            result.migrate_spell_scrap()?;
        }
        Action::ALL
            .iter()
            .all(|&a| result.conflict(a).is_none())
            .then_some(result)
    }

    fn migrate_spell_scrap(&mut self) -> Option<()> {
        let action = Action::TownMagicScrap;
        let previous = self.binding(Action::ArtifactRemove);
        // The old build reused ArtifactRemove in the grimoire without checking
        // that context. First keep whichever inherited keys are still legal.
        // Only the new row may change; /load never rewrites the original file.
        let fallback = action.default_binding().primary;
        let candidates = [Some(previous.primary), previous.secondary, Some(fallback)];
        for key in candidates.into_iter().flatten() {
            if self.set(action, Some(key), None).is_ok() {
                if key == previous.primary
                    && let Some(alt) = previous.secondary
                {
                    let _ = self.set(action, Some(key), Some(alt));
                }
                return Some(());
            }
        }
        self.fit_missing(action, Action::ALL)
    }

    fn fit_missing(&mut self, action: Action, active: &[Action]) -> Option<()> {
        if self.conflict_in(action, active).is_none() {
            return Some(());
        }
        for &key in key_candidates() {
            self.bindings[action as usize] = Binding {
                primary: key,
                secondary: None,
            };
            if self.conflict_in(action, active).is_none() {
                return Some(());
            }
        }
        None
    }

    /// Supply the same profile-independent directory used for graphics/audio preferences.
    /// Err preserves the original bad file for diagnosis; missing file simply uses defaults.
    pub fn load(options_directory: &Path) -> io::Result<Self> {
        use io::Read;
        let file = match fs::File::open(options_directory.join(FILE_NAME)) {
            Ok(file) => file,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(err) => return Err(err),
        };
        let mut raw = String::new();
        file.take(MAX_BYTES + 1).read_to_string(&mut raw)?;
        Self::decode(&raw)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid control settings"))
    }
    pub fn load_or_default(options_directory: &Path) -> Self {
        Self::load(options_directory).unwrap_or_default()
    }
    /// Write/flush before atomic replacement; errors never truncate the previous file.
    pub fn save(&self, options_directory: &Path) -> io::Result<()> {
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        fs::create_dir_all(options_directory)?;
        let temp = options_directory.join(format!(
            ".controls-{}-{}.tmp",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        let written = (|| {
            file.write_all(self.encode().as_bytes())?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temp, options_directory.join(FILE_NAME))
        })();
        if written.is_err() {
            let _ = fs::remove_file(&temp);
        }
        written
    }
}
#[derive(Clone, Copy)]
pub struct Actions([bool; Action::ALL.len()]);
impl Actions {
    pub fn hit(self, a: Action) -> bool {
        self.0[a as usize]
    }
    pub fn axis(self, plus: Action, minus: Action) -> i8 {
        i8::from(self.hit(plus)) - i8::from(self.hit(minus))
    }
}

fn validate_key(key: KeyCode) -> Result<KeyCode, ChangeError> {
    if matches!(key, KeyCode::Escape | KeyCode::Enter | KeyCode::NumpadEnter) {
        return Err(ChangeError::Reserved);
    }
    let key = normalized(key);
    token(key).map(|_| key).ok_or(ChangeError::Unsupported)
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    #[test]
    fn defaults_are_valid_and_keep_legacy_paths() {
        let defaults = Controls::default();
        let raw = defaults.encode();
        assert_eq!(Controls::decode(&raw).unwrap().encode(), raw);
        let mut keys = ButtonInput::default();
        keys.press(ControlLeft);
        keys.press(ShiftRight);
        keys.press(KeyW);
        assert!(defaults.held(&keys, Action::Fire));
        assert!(defaults.just(&keys, Action::Dodge));
        assert!(defaults.held(&keys, Action::MoveUp));
        assert!(defaults.just(&keys, Action::MenuUp));
        assert!(!defaults.just(&keys, Action::Fire));
    }
    #[test]
    fn edits_are_transactional_and_allow_contextual_reuse() {
        let mut controls = Controls::default();
        assert_eq!(
            controls.set(Action::Tool, Some(KeyW), None),
            Err(ChangeError::Conflict(Action::MoveUp))
        );
        assert_eq!(
            controls.set(Action::Settings, Some(KeyW), None),
            Err(ChangeError::Conflict(Action::MoveUp))
        );
        assert_eq!(
            controls.set(Action::Bag, Some(Escape), None),
            Err(ChangeError::Reserved)
        );
        assert_eq!(
            controls.set(Action::Bag, Some(NumpadEnter), None),
            Err(ChangeError::Reserved)
        );
        assert_eq!(
            controls.set(Action::Bag, None, None),
            Err(ChangeError::LastKey)
        );
        assert_eq!(
            controls.set(Action::Dodge, Some(ShiftRight), Some(ShiftLeft)),
            Err(ChangeError::Duplicate)
        );
        assert!(controls.set(Action::TownTalk, Some(KeyJ), None).is_ok());
        assert!(controls.set(Action::Fire, Some(KeyZ), Some(KeyX)).is_ok());
        let mut keys = ButtonInput::default();
        keys.press(ControlLeft);
        assert!(!controls.held(&keys, Action::Fire));
        keys.press(KeyZ);
        keys.press(Escape);
        keys.press(NumpadEnter);
        assert!(controls.held(&keys, Action::Fire));
        assert!(Controls::cancel(&keys) && Controls::confirm(&keys));
        assert_eq!(controls.binding(Action::Bag), Action::Bag.default_binding());
    }
    #[test]
    fn strict_disk_codec_preserves_bad_files_and_roundtrips_custom_bindings() {
        let dir = std::env::temp_dir().join(format!("spark-control-codec-{}", std::process::id()));
        let mut controls = Controls::load(&dir).unwrap();
        controls.set(Action::Fire, Some(KeyZ), Some(KeyX)).unwrap();
        controls.save(&dir).unwrap();
        let raw = controls.encode();
        assert_eq!(Controls::load(&dir).unwrap().encode(), raw);
        for bad in [
            raw.replace("controls-v4", "controls-v9"),
            raw.replace("fire:Z,X", "fire:A,X"),
            raw.replace("fire:Z,X", "fire:Escape"),
            raw.replace("fire:Z,X\n", ""),
            raw.replace("fire:Z,X", "fire:Z,Z"),
        ] {
            fs::write(dir.join(FILE_NAME), &bad).unwrap();
            assert!(Controls::load(&dir).is_err());
            assert_eq!(
                Controls::load_or_default(&dir).binding(Action::Fire),
                Action::Fire.default_binding()
            );
            assert_eq!(fs::read_to_string(dir.join(FILE_NAME)).unwrap(), bad);
        }
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
mod v1_compatibility {
    use super::*;
    #[test]
    fn exact_v2_retains_pair_rack_and_global_key_when_training_needs_a_fallback() {
        use KeyCode::*;
        let mut settings = Controls::default();
        settings
            .set(Action::TownTraining, Some(KeyN), None)
            .unwrap();
        settings.set(Action::Bag, Some(KeyT), None).unwrap();
        settings.set(Action::PairConsole, Some(KeyZ), None).unwrap();
        settings
            .set(Action::RackSlot, Some(KeyV), Some(Tab))
            .unwrap();
        let v2 = &Action::ALL[..=Action::RackSlot as usize];
        let old = settings.encode_rows("controls-v2", v2);
        let migrated = Controls::decode(&old).unwrap();
        for &action in v2 {
            assert_eq!(migrated.binding(action), settings.binding(action));
        }
        assert_ne!(migrated.binding(Action::TownTraining).primary, KeyT);
        assert!(migrated.encode().starts_with("controls-v4\n"));
        assert!(Controls::decode(&migrated.encode()).is_some());
        assert!(Controls::decode(&old.replace("rack-slot:V,Tab\n", "")).is_none());
    }
    #[test]
    fn old_bag_on_p_has_priority_and_does_not_block_new_pair_stand() {
        use KeyCode::*;
        let old = Controls::default().encode_rows(
            "controls-v1",
            &Action::ALL[..=Action::StartEndless as usize],
        );
        let old = old
            .replace("bag:I\n", "bag:P\n")
            .replace("fire:J,X\n", "fire:Z,X\n");
        let read = Controls::decode(&old).unwrap();
        assert_eq!(read.binding(Action::Bag).primary, KeyP);
        assert_eq!(read.binding(Action::Fire).primary, KeyZ);
        assert_ne!(read.binding(Action::PairConsole).primary, KeyP);
        assert!(Controls::decode(&read.encode()).is_some());
        let bad = old.replace("fire:Z,X", "fire:A,X");
        assert!(Controls::decode(&bad).is_none());
    }
}

#[cfg(test)]
mod spell_scrap_compatibility {
    use super::*;

    #[test]
    fn v3_dangerous_collision_is_split_without_rewriting_other_keys_or_disk() {
        use KeyCode::*;
        let mut old = Controls::default();
        old.set(Action::ArtifactRemove, Some(KeyC), None).unwrap();
        old.set(Action::TownMagicTab, Some(F12), None).unwrap();
        old.set(Action::Bag, Some(KeyZ), None).unwrap();
        let released = &Action::ALL[..=Action::TownTraining as usize];
        let raw = old.encode_rows("controls-v3", released);
        let path = std::env::temp_dir().join(format!("spark-controls-scrap-{}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join(FILE_NAME), &raw).unwrap();
        let mut loaded = Controls::load(&path).unwrap();
        for &a in released {
            assert_eq!(loaded.binding(a), old.binding(a), "{}", a.id());
        }
        assert_eq!(loaded.binding(Action::TownMagicScrap).primary, KeyX);
        assert_eq!(fs::read_to_string(path.join(FILE_NAME)).unwrap(), raw);
        assert_eq!(
            loaded.set(Action::TownMagicScrap, Some(KeyC), None),
            Err(ChangeError::Conflict(Action::TownMagicClear))
        );
        loaded.set(Action::TownMagicScrap, Some(Digit1), Some(F4)).unwrap();
        loaded.save(&path).unwrap();
        let written = fs::read_to_string(path.join(FILE_NAME)).unwrap();
        assert!(written.starts_with("controls-v4\n"));
        assert_eq!(Controls::load(&path).unwrap().encode(), written);
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn v3_artifact_remove_on_book_toggle_keeps_artifacts_but_assigns_scrap_elsewhere() {
        use KeyCode::*;
        let mut old = Controls::default();
        old.set(Action::ArtifactRemove, Some(KeyB), None).unwrap();
        let released = &Action::ALL[..=Action::TownTraining as usize];
        let raw = old.encode_rows("controls-v3", released);
        let mut loaded = Controls::decode(&raw).unwrap();
        for &a in released {
            assert_eq!(loaded.binding(a), old.binding(a), "{}", a.id());
        }
        assert_eq!(loaded.binding(Action::TownMagicScrap).primary, KeyX);
        assert_eq!(
            loaded.set(Action::TownMagicScrap, Some(KeyB), None),
            Err(ChangeError::Conflict(Action::TownMagic))
        );
        assert_eq!(
            loaded.set(Action::TownMagic, Some(KeyX), None),
            Err(ChangeError::Conflict(Action::TownMagicScrap))
        );
        assert!(loaded.set(Action::TownMagicClear, Some(KeyB), None).is_ok());
    }

    #[test]
    fn v3_safe_legacy_remove_key_is_kept_and_only_unsafe_secondary_dropped() {
        use KeyCode::*;
        let mut old = Controls::default();
        let released = &Action::ALL[..=Action::TownTraining as usize];
        old.set(Action::ArtifactRemove, Some(F5), Some(KeyC)).unwrap();
        let raw = old.encode_rows("controls-v3", released);
        let loaded = Controls::decode(&raw).unwrap();
        assert_eq!(loaded.binding(Action::ArtifactRemove).secondary,Some(KeyC));
        assert_eq!(loaded.binding(Action::TownMagicScrap),Binding{primary:F5,secondary:None});
        assert!(Controls::decode(&loaded.encode().replace("town-magic-scrap:F5\n","")).is_none());
    }
}
