// SPDX-License-Identifier: GPL-3.0-only
//! Canonical, bounded receipts for durable blue-cache rewards. This module
//! records identities only; callers own the two-file transaction and may never
//! treat invalid input as an empty ledger.

use std::collections::BTreeSet;
use std::fmt::Write;

/// Identifies a single cache in a specific generated campaign run.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CaseKey {
    seed: u64,
    difficulty: u8,
    room: u8,
    route: u8,
}

impl CaseKey {
    pub fn new(seed: u64, difficulty: u8, room: usize, route: u8) -> Option<Self> {
        if !(1..=9).contains(&difficulty) || room >= 48 || route >= 4 {
            return None;
        }
        // Legacy checkpoints can contain seed 0; it is an identity too.
        Some(Self {
            seed,
            difficulty,
            room: room as u8,
            route,
        })
    }
}

#[derive(Clone, Debug, Default)]
pub struct CaseReceipts {
    keys: BTreeSet<CaseKey>,
}

impl CaseReceipts {
    pub const HEADER: &str = "case-receipts-v1";
    pub const MAX_ENTRIES: usize = 192;
    // Space + 20 seed digits + 3 separators + 1 difficulty + 2 room + 1 route.
    const MAX_LINE_BYTES: usize = Self::HEADER.len() + Self::MAX_ENTRIES * 28;

    pub fn contains(&self, key: CaseKey) -> bool {
        self.keys.contains(&key)
    }

    /// Returns false when already recorded or full. Never evicts a receipt.
    pub fn insert(&mut self, key: CaseKey) -> bool {
        self.keys.len() < Self::MAX_ENTRIES && self.keys.insert(key)
    }

    /// Retire this exact receipt only after its arena checkpoint is durable.
    pub fn remove(&mut self, key: CaseKey) -> bool {
        self.keys.remove(&key)
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Call only after the corresponding arena state is durably committed.
    pub fn clear(&mut self) {
        self.keys.clear();
    }

    /// Produces a single line without a terminating newline.
    pub fn encode(&self) -> String {
        let mut line = Self::HEADER.to_owned();
        for key in &self.keys {
            write!(
                line,
                " {}:{}:{}:{}",
                key.seed, key.difficulty, key.room, key.route
            )
            .expect("writing to a String cannot fail");
        }
        line
    }

    /// Accepts only exact canonical text. A valid empty ledger is the header
    /// alone; partial, oversized, reordered or otherwise malformed data fail.
    pub fn decode(line: &str) -> Option<Self> {
        if line.len() > Self::MAX_LINE_BYTES {
            return None;
        }
        let mut fields = line.split(' ');
        if fields.next()? != Self::HEADER {
            return None;
        }

        let mut result = Self::default();
        let mut previous = None;
        for record in fields {
            let mut parts = record.split(':');
            let seed = canonical_number(parts.next()?)?;
            let difficulty = canonical_number(parts.next()?)?;
            let room = canonical_number(parts.next()?)?;
            let route = canonical_number(parts.next()?)?;
            if parts.next().is_some() {
                return None;
            }
            let key = CaseKey::new(seed, difficulty, room, route)?;
            if previous.is_some_and(|prev| prev >= key) || !result.insert(key) {
                return None;
            }
            previous = Some(key);
        }
        Some(result)
    }
}

fn canonical_number<T: std::str::FromStr>(part: &str) -> Option<T> {
    if part.is_empty()
        || (part.len() > 1 && part.starts_with('0'))
        || !part.bytes().all(|ch| ch.is_ascii_digit())
    {
        return None;
    }
    part.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_every_identity_component_and_supports_seed_zero() {
        assert!(CaseKey::new(0, 1, 0, 0).is_some());
        assert!(CaseKey::new(u64::MAX, 9, 47, 3).is_some());
        for (difficulty, room, route) in [(0, 6, 0), (10, 6, 0), (1, 48, 0), (1, 6, 4)] {
            assert!(CaseKey::new(0, difficulty, room, route).is_none());
        }
        assert!(CaseKey::new(10, 2, usize::MAX, 0).is_none());
    }

    #[test]
    fn encodes_in_full_identity_order_and_never_treats_high_seed_as_empty() {
        let mut receipts = CaseReceipts::default();
        let identities = [
            (0, 1, 0, 0),
            (0, 9, 0, 1),
            (0, 9, 47, 2),
            (0, 9, 47, 3),
            (1, 1, 0, 0),
            (u64::MAX, 9, 47, 3),
        ];
        for &(s, d, r, p) in identities.iter().rev() {
            assert!(receipts.insert(CaseKey::new(s, d, r, p).unwrap()));
        }
        let encoded = receipts.encode();
        assert_eq!(
            encoded,
            "case-receipts-v1 0:1:0:0 0:9:0:1 0:9:47:2 0:9:47:3 1:1:0:0 18446744073709551615:9:47:3"
        );
        let parsed = CaseReceipts::decode(&encoded).unwrap();
        for (s, d, r, p) in identities {
            assert!(parsed.contains(CaseKey::new(s, d, r, p).unwrap()));
        }
        assert!(!parsed.contains(CaseKey::new(1, 9, 47, 3).unwrap()));
        assert_eq!(parsed.encode(), encoded);
    }

    #[test]
    fn rejects_partial_malformed_noncanonical_and_duplicate_records_atomically() {
        for malformed in [
            "",
            "case-receipts-v",
            "case-receipts-v2",
            "case-receipts-v1\n",
            "case-receipts-v1 0:1:0:0\r",
            "case-receipts-v1 ",
            " case-receipts-v1",
            "case-receipts-v1  0:1:0:0",
            "case-receipts-v1\t0:1:0:0",
            "case-receipts-v1 0:1:0",
            "case-receipts-v1 0:1:0:0:0",
            "case-receipts-v1 00:1:0:0",
            "case-receipts-v1 +0:1:0:0",
            "case-receipts-v1 0:1:0:-1",
            "case-receipts-v1 0:01:0:0",
            "case-receipts-v1 0:1:01:0",
            "case-receipts-v1 0:1:0:00",
            "case-receipts-v1 0:1:0:１",
            "case-receipts-v1 18446744073709551616:9:47:3",
            "case-receipts-v1 0:0:0:0",
            "case-receipts-v1 0:10:0:0",
            "case-receipts-v1 0:1:48:0",
            "case-receipts-v1 0:1:0:4",
            "case-receipts-v1 0:1:0:0 0:1:0:0",
            "case-receipts-v1 0:1:0:1 0:1:0:0",
            "case-receipts-v1 0:1:0:0 garbage",
            "case-receipts-v1 0:1:0:0 1:1:0:",
            "case-receipts-v1 0:1:0:0\ncase-receipts-v1",
        ] {
            assert!(CaseReceipts::decode(malformed).is_none(), "{malformed:?}");
        }
    }

    #[test]
    fn overflow_does_not_evict_or_decode_as_an_empty_ledger() {
        let mut receipts = CaseReceipts::default();
        assert!(receipts.is_empty());
        assert_eq!(receipts.encode(), CaseReceipts::HEADER);
        assert!(
            CaseReceipts::decode(CaseReceipts::HEADER)
                .unwrap()
                .is_empty()
        );
        for seed in 0..CaseReceipts::MAX_ENTRIES as u64 {
            let key = CaseKey::new(seed, 2, 46, 3).unwrap();
            assert!(receipts.insert(key));
            assert!(!receipts.insert(key));
        }
        let overflow = CaseKey::new(CaseReceipts::MAX_ENTRIES as u64, 2, 46, 3).unwrap();
        assert!(!receipts.insert(overflow));
        assert!(!receipts.contains(overflow));
        let full = receipts.encode();
        assert_eq!(CaseReceipts::decode(&full).unwrap().encode(), full);
        assert!(
            CaseReceipts::decode(&format!("{full} {}:2:46:3", CaseReceipts::MAX_ENTRIES)).is_none()
        );
        assert!(CaseReceipts::decode(&" ".repeat(CaseReceipts::MAX_LINE_BYTES + 1)).is_none());
        assert!(receipts.contains(CaseKey::new(0, 2, 46, 3).unwrap()));
        receipts.clear();
        assert_eq!(receipts.encode(), CaseReceipts::HEADER);
        assert!(receipts.insert(overflow));
    }

    #[test]
    fn exact_removal_keeps_adjacent_receipts_and_releases_only_one_slot() {
        let mut receipts = CaseReceipts::default();
        for seed in 0..CaseReceipts::MAX_ENTRIES as u64 {
            assert!(receipts.insert(CaseKey::new(seed, 2, 46, 3).unwrap()));
        }
        let retired = CaseKey::new(0, 2, 46, 3).unwrap();
        let other = CaseKey::new(0, 2, 46, 2).unwrap();
        assert!(!receipts.remove(other));
        assert!(!receipts.insert(other)); // A missing key did not free capacity.
        assert!(receipts.remove(retired));
        assert!(!receipts.remove(retired));
        assert!(receipts.contains(CaseKey::new(1, 2, 46, 3).unwrap()));
        assert!(receipts.insert(other));
        assert!(!receipts.insert(retired));
        assert_eq!(
            CaseReceipts::decode(&receipts.encode()).unwrap().encode(),
            receipts.encode()
        );
    }

    #[test]
    fn a_full_max_width_ledger_fits_the_exact_input_bound() {
        let mut receipts = CaseReceipts::default();
        for n in 0..CaseReceipts::MAX_ENTRIES as u64 {
            assert!(receipts.insert(CaseKey::new(u64::MAX - n, 9, 47, 3).unwrap()));
        }
        let longest = receipts.encode();
        assert_eq!(longest.len(), CaseReceipts::MAX_LINE_BYTES);
        assert_eq!(CaseReceipts::decode(&longest).unwrap().encode(), longest);
    }
}
