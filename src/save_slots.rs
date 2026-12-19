// SPDX-License-Identifier: GPL-3.0-only
//! A title-screen reset changes a single active-profile pointer. Every gameplay
//! reader (including classic and its legacy fallbacks) stays within that profile.
//! Sound, display and controls are deliberately outside the pointer.
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const ACTIVE: &str = "active-game-v1.txt";
const SLOTS: &str = "profiles-v1";
pub const ARENA: &str = "arena-checkpoint-v9.txt";
pub const TOWN: &str = "town-profile-v1.txt";
pub const CLASSIC: &str = "checkpoint-v2.txt";

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid Sparkshaft profile selector",
    )
}
fn real_dir(path: &Path) -> io::Result<()> {
    fs::symlink_metadata(path)?
        .is_dir()
        .then_some(())
        .ok_or_else(invalid)
}

pub fn active(base: &Path) -> io::Result<PathBuf> {
    let pointer = base.join(ACTIVE);
    match fs::symlink_metadata(&pointer) {
        // Only installations predating the selector (or a clean install) read the
        // old flat layout. A broken or malformed selector must never resurrect it.
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(base.to_owned()),
        Err(err) => return Err(err),
        Ok(meta) if !meta.is_file() || meta.len() > 57 => return Err(invalid()),
        Ok(_) => {}
    }
    let raw = fs::read_to_string(pointer)?;
    let id = raw.strip_suffix('\n').unwrap_or(&raw);
    if id.len() != 56 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(invalid());
    }
    let slots = base.join(SLOTS);
    real_dir(&slots)?;
    let next = slots.join(id);
    real_dir(&next)?;
    Ok(next)
}

/// Prepare a complete first checkpoint, then atomically commit the selector.
/// The caller must not replace any in-memory game state until this succeeds.
pub fn start(base: &Path, checkpoint: &str) -> io::Result<PathBuf> {
    static NONCE: AtomicU64 = AtomicU64::new(0);
    fs::create_dir_all(base)?;
    let slots = base.join(SLOTS);
    match fs::create_dir(&slots) {
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => real_dir(&slots)?,
        result => result?,
    }
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let (id, dir) = loop {
        let id = format!(
            "{time:032x}{:08x}{:016x}",
            std::process::id(),
            NONCE.fetch_add(1, Ordering::Relaxed)
        );
        let dir = slots.join(&id);
        match fs::create_dir(&dir) {
            Ok(()) => break (id, dir),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    };
    let arena = dir.join(ARENA);
    let result = (|| {
        super::save_to(&arena, checkpoint)?;
        // File contents are flushed in save_to on every platform. Windows
        // does not support POSIX directory fsync through std::fs::File.
        #[cfg(unix)]
        {
            fs::File::open(&dir)?.sync_all()?;
            fs::File::open(&slots)?.sync_all()?;
        }
        super::save_to(&base.join(ACTIVE), &format!("{id}\n"))
    })();
    if let Err(e) = result {
        // Only our unpublished, freshly created directory is eligible for cleanup.
        let _ = fs::remove_file(arena);
        let _ = fs::remove_dir(dir);
        return Err(e);
    }
    // rename already committed; an fsync failure cannot truthfully be reported as
    // "nothing changed". Surface the durability warning without reopening the old slot.
    #[cfg(unix)]
    if let Err(e) = fs::File::open(base).and_then(|d| d.sync_all()) {
        eprintln!("Sparkshaft: failed to sync active profile directory: {e}");
    }
    Ok(dir)
}
