// SPDX-License-Identifier: GPL-3.0-only
//! Campaign difficulty receipts, separate from difficulty of the current run.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DifficultyProgress {
    cleared: u16,
    resumed_clears: u16,
    legacy_bridge: bool,
}

impl DifficultyProgress {
    pub const MAX: u8 = 9;
    const VALID: u16 = (1 << Self::MAX) - 1;

    pub fn from_legacy_finale(proven: bool) -> Self {
        Self {
            legacy_bridge: proven,
            ..Self::default()
        }
    }

    pub fn unlocked(self, tier: u8) -> bool {
        tier != 0 && tier <= self.highest_unlocked()
    }

    pub fn highest_unlocked(self) -> u8 {
        let bridge = u16::from(self.legacy_bridge);
        ((self.cleared | self.resumed_clears | bridge).trailing_ones() as u8 + 1).min(Self::MAX)
    }

    pub fn cleared(self, tier: u8) -> bool {
        (1..=Self::MAX).contains(&tier)
            && (self.cleared | self.resumed_clears) & (1 << (tier - 1)) != 0
    }

    pub fn record_clear(&mut self, tier: u8) -> bool {
        if !self.unlocked(tier) || self.cleared(tier) {
            return false;
        }
        self.cleared |= 1 << (tier - 1);
        true
    }

    /// A genuinely resumed old expedition can earn the exact difficulty it
    /// completes, but does not synthesize medals for lower, unplayed tiers.
    pub fn record_resumed_clear(&mut self, tier: u8) -> bool {
        if self.unlocked(tier) {
            return self.record_clear(tier);
        }
        if !(1..=Self::MAX).contains(&tier) || self.cleared(tier) {
            return false;
        }
        self.resumed_clears |= 1 << (tier - 1);
        true
    }

    pub fn encode(self) -> String {
        format!(
            "dp2 {:03x} {} {:03x}",
            self.cleared,
            u8::from(self.legacy_bridge),
            self.resumed_clears
        )
    }

    pub fn decode(line: &str) -> Option<Self> {
        let mut fields = line.split_whitespace();
        let version = fields.next()?;
        let cleared = u16::from_str_radix(fields.next()?, 16).ok()?;
        let legacy_bridge = match fields.next()? {
            "0" => false,
            "1" => true,
            _ => return None,
        };
        let resumed_clears = match version {
            "dp1" => 0,
            "dp2" => u16::from_str_radix(fields.next()?, 16).ok()?,
            _ => return None,
        };
        let all = cleared | resumed_clears | u16::from(legacy_bridge);
        let prefix = ((1u32 << (u16::BITS - cleared.leading_zeros())) - 1) as u16;
        if all & !Self::VALID != 0
            || (all & prefix) != prefix
            || cleared & resumed_clears != 0
            || fields.next().is_some()
        {
            return None;
        }
        Some(Self {
            cleared,
            resumed_clears,
            legacy_bridge,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_complete_in_order_and_no_tier_ten() {
        let mut p = DifficultyProgress::default();
        for tier in 1..=9 {
            assert_eq!(p.highest_unlocked(), tier);
            assert!(!p.unlocked(0));
            assert!(!p.record_clear(tier + 1));
            assert!(p.record_clear(tier));
            assert!(p.cleared(tier));
            assert!(!p.record_clear(tier));
        }
        assert_eq!(p.highest_unlocked(), 9);
        assert!(!p.cleared(10));
        assert_eq!(DifficultyProgress::decode(&p.encode()), Some(p));
    }

    #[test]
    fn migration_opens_tier_two_without_inventing_a_receipt() {
        let mut p = DifficultyProgress::from_legacy_finale(true);
        assert!(!p.cleared(1));
        assert!(p.unlocked(2));
        assert!(!p.unlocked(3));
        assert!(p.record_clear(2));
        assert!(p.unlocked(3));
        assert!(!p.cleared(1));
        assert_eq!(DifficultyProgress::decode(&p.encode()), Some(p));
        assert!(p.record_clear(1));
        assert_eq!(p.highest_unlocked(), 3);
    }

    #[test]
    fn old_high_run_earns_only_its_real_medal_and_does_not_skip_the_chain() {
        let mut p = DifficultyProgress::default();
        assert!(p.record_resumed_clear(8));
        assert!(p.cleared(8));
        assert!(!p.cleared(7) && !p.unlocked(8));
        assert_eq!(p.highest_unlocked(), 1);
        assert_eq!(DifficultyProgress::decode(&p.encode()), Some(p));
        for tier in 1..8 {
            assert!(p.record_clear(tier));
        }
        assert_eq!(p.highest_unlocked(), 9);
        assert!(!p.record_resumed_clear(8));
        assert_eq!(DifficultyProgress::decode(&p.encode()), Some(p));
    }

    #[test]
    fn invalid_and_noncontiguous_records_are_rejected() {
        for line in [
            "dp0 001 0",
            "dp1 200 0",
            "dp1 3ff 0",
            "dp1 002 0",
            "dp1 005 1",
            "dp1 001 2",
            "dp1 003 1 extra",
            "dp1 ffff 1",
        ] {
            assert!(DifficultyProgress::decode(line).is_none(), "{line}");
        }
    }
}
