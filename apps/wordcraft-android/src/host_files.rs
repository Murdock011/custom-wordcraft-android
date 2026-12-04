//! The framework's file service on Android: the system picker (Storage Access Framework) through
//! the request queue in `files.rs`.
//!
//! A document the user picked is known by its *location* (`files::location`): its `content://`
//! URI and its name. The app treats a location as the document's path. Kotlin copies a picked
//! document to a cache file; [`AndroidFiles::read`] reads that copy. A location with no copy yet
//! (Recent after a restart) is copied on demand: the read waits for Kotlin, which runs on the
//! Android main thread, not on this one.
//!
//! Saves go through [`Files::save`] ([`Files::browser_saves`] is true): the bytes go to a cache
//! file, and Kotlin copies them over the open document (plain Save) or to a document the user
//! picks (Save As, a first save, an export).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use craft::host::{FileError, Files, PendingPick, PickId, PickKind, PickRequest, Picked, WriteIntent};
use craft::platform::open::IntakeSender;

use crate::files::{self, Done, Request};

/// How long a read of a location waits for Kotlin to copy the document.
const READ_WAIT: Duration = Duration::from_secs(20);

#[derive(Default)]
struct State {
    next: u64,
    /// Open picks waiting for the system picker, oldest first.
    opening: Vec<(PickId, PickRequest)>,
    /// Saves waiting for Kotlin: the ticket is the pick's id. Kept for `pending_pick`.
    saving: Vec<(PickId, PickRequest)>,
    answers: Vec<(PickId, Picked)>,
    /// Cache copies of picked documents, by location.
    copies: HashMap<String, PathBuf>,
}

#[derive(Default)]
pub struct AndroidFiles {
    state: Mutex<State>,
}

impl AndroidFiles {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn next_id(state: &mut State) -> PickId {
        state.next += 1;
        PickId(state.next)
    }

    /// Takes what Kotlin reported since the last frame: picked documents answer the oldest open
    /// pick, finished saves answer their save. A document no pick asked for (shared to the app,
    /// opened from another app) goes to `intake`, as a file the system asked the app to open.
    pub fn poll(&self, intake: &IntakeSender) {
        let opened = files::drain_opened_copies();
        let saved = files::drain_saved();
        let cancelled = files::take_open_cancelled();
        let mut state = self.state();
        let mut unasked = Vec::new();
        for (loc, copy) in opened {
            state.copies.insert(loc.clone(), copy);
            if state.opening.is_empty() {
                unasked.push(PathBuf::from(loc));
            } else {
                let (id, _) = state.opening.remove(0);
                state.answers.push((id, Picked::Paths(vec![PathBuf::from(loc)])));
            }
        }
        for _ in 0..cancelled {
            if !state.opening.is_empty() {
                let (id, _) = state.opening.remove(0);
                state.answers.push((id, Picked::Cancelled));
            }
        }
        if !unasked.is_empty() {
            intake.open(unasked);
        }
        for (ticket, done) in saved {
            let Some(at) = state.saving.iter().position(|(id, _)| id.0 == ticket) else { continue };
            let (id, request) = state.saving.remove(at);
            let picked = match done {
                Done::Saved(Some(loc)) => Picked::Saved { path: PathBuf::from(loc), file_type: None },
                // An export: the document stays where it was.
                Done::Saved(None) => Picked::Downloaded(request.file_name.unwrap_or_default()),
                Done::Cancelled => Picked::Cancelled,
                Done::Failed(e) => Picked::Failed(e),
            };
            state.answers.push((id, picked));
        }
    }

    /// Waits for Kotlin's copy of the document at `loc` (`files::Request::Read`).
    fn copy_of(&self, loc: &str) -> Option<PathBuf> {
        if let Some(p) = self.state().copies.get(loc) {
            return Some(p.clone());
        }
        if !files::read_location(loc) {
            return None;
        }
        let start = Instant::now();
        // A failed copy says why on the status line: stop waiting then.
        while start.elapsed() < READ_WAIT && !files::has_notices() {
            std::thread::sleep(Duration::from_millis(50));
            for (got, copy) in files::drain_opened_copies() {
                self.state().copies.insert(got, copy);
            }
            if let Some(p) = self.state().copies.get(loc) {
                return Some(p.clone());
            }
        }
        None
    }
}

/// A new cache file for bytes that Kotlin copies out.
fn cache_file(tag: &str) -> PathBuf {
    let dir = files::DIR.get().cloned().unwrap_or_else(std::env::temp_dir);
    dir.join(format!("{tag}.bin"))
}

impl Files for AndroidFiles {
    fn pick(&self, request: PickRequest) -> PickId {
        let mut state = self.state();
        let id = Self::next_id(&mut state);
        match request.kind {
            PickKind::Open | PickKind::OpenMany => {
                files::request(Request::Open { purpose: request.purpose.clone() });
                state.opening.push((id, request));
            }
            // Saves go through `save`; folders have no picker here.
            PickKind::Folder | PickKind::Save => {
                state.answers.push((id, Picked::Unavailable("not available on Android".into())));
            }
        }
        id
    }

    fn take_answer(&self, id: PickId) -> Option<Picked> {
        let mut state = self.state();
        let at = state.answers.iter().position(|(a, _)| *a == id)?;
        Some(state.answers.remove(at).1)
    }

    fn forget(&self, id: PickId) {
        let mut state = self.state();
        state.answers.retain(|(a, _)| *a != id);
        state.opening.retain(|(a, _)| *a != id);
        state.saving.retain(|(a, _)| *a != id);
    }

    fn pending_pick(&self) -> Option<PendingPick> {
        let state = self.state();
        let (_, request) = state.opening.first().or_else(|| state.saving.first())?;
        Some(PendingPick { request: request.clone(), sheet: false })
    }

    fn read_metadata(&self, path: &Path) -> Result<(bool, u64), FileError> {
        let loc = path.to_string_lossy();
        if files::parse_location(&loc).is_some() {
            let copy = self.copy_of(&loc).ok_or_else(|| FileError::NotFound(path.to_path_buf()))?;
            let meta = std::fs::metadata(&copy)?;
            return Ok((meta.is_file(), meta.len()));
        }
        let meta = std::fs::metadata(path)?;
        Ok((meta.is_file(), meta.len()))
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        let loc = path.to_string_lossy();
        if files::parse_location(&loc).is_some() {
            let copy =
                self.copy_of(&loc).ok_or_else(|| FileError::Other("The document could not be read. Open it again from the file picker.".into()))?;
            return Ok(std::fs::read(copy)?);
        }
        Ok(std::fs::read(path)?)
    }

    fn write(&self, path: &Path, bytes: &[u8], _intent: WriteIntent) -> Result<bool, FileError> {
        let loc = path.to_string_lossy().into_owned();
        let Some((uri, name)) = files::parse_location(&loc) else {
            std::fs::write(path, bytes)?;
            return Ok(false);
        };
        let ticket = {
            let mut state = self.state();
            Self::next_id(&mut state).0
        };
        let copy = cache_file(&format!("write-{ticket}"));
        std::fs::write(&copy, bytes)?;
        files::request(Request::Write { ticket, name: name.into(), uri: uri.into(), path: copy.to_string_lossy().into_owned() });
        Ok(false)
    }

    fn exists(&self, path: &Path) -> bool {
        files::parse_location(&path.to_string_lossy()).is_none() && path.exists()
    }

    fn last_folder(&self, _purpose: &str) -> Option<PathBuf> {
        None
    }

    fn save(&self, request: PickRequest, bytes: Vec<u8>) -> PickId {
        let mut state = self.state();
        let id = Self::next_id(&mut state);
        let name = request.file_name.clone().unwrap_or_else(|| "document".into());
        let copy = cache_file(&format!("save-{}", id.0));
        if let Err(e) = std::fs::write(&copy, &bytes) {
            state.answers.push((id, Picked::Failed(e.to_string())));
            return id;
        }
        let path = copy.to_string_lossy().into_owned();
        // Plain Save of a picked document writes over it; Save As, a first save and exports ask.
        match files::save_target().filter(|_| !request.save_as && !files::is_export(&name)) {
            Some(uri) => files::request(Request::Write { ticket: id.0, name, uri, path }),
            None => files::request(Request::Save { ticket: id.0, name, path }),
        }
        state.saving.push((id, request));
        id
    }

    fn can_pick(&self) -> bool {
        true
    }

    fn browser_saves(&self) -> bool {
        true
    }
}
