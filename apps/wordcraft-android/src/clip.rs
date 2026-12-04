//! Plain-text clipboard shared with Android's `ClipboardManager`.
//!
//! Rust never calls Kotlin: a copy queues its text for `MainActivity.kt`, which polls
//! [`take_outgoing`] and sets the system clip. Kotlin sends the system clip's text through
//! [`from_system`] when it changes or the window regains focus, so Paste reads [`text`] without
//! waiting on the UI thread. No Android or egui dependency, so it runs in host tests.

use std::sync::Mutex;

/// What Paste reads: the last copy here or the last clip Android reported.
static TEXT: Mutex<Option<String>> = Mutex::new(None);
/// A copy that Kotlin has not put on the system clipboard yet.
static OUTGOING: Mutex<Option<String>> = Mutex::new(None);

/// A copy in WordCraft: paste it here at once and hand it to Android.
pub fn copied(t: String) {
    if let Ok(mut v) = TEXT.lock() {
        *v = Some(t.clone());
    }
    if let Ok(mut v) = OUTGOING.lock() {
        *v = Some(t);
    }
}

/// Kotlin: the system clipboard's text (another app's copy, or our own echoed back).
pub fn from_system(t: String) {
    if let Ok(mut v) = TEXT.lock() {
        *v = Some(t);
    }
}

/// The text Paste inserts.
pub fn text() -> Option<String> {
    TEXT.lock().ok().and_then(|v| v.clone())
}

/// For Kotlin's poll: the copy to set on the system clipboard, prefixed with `c`, or empty when
/// there is none (a copied picture sets empty text, which must still clear the clip).
pub fn take_outgoing() -> String {
    OUTGOING.lock().ok().and_then(|mut v| v.take()).map(|t| format!("c{t}")).unwrap_or_default()
}

/// The framework's clipboard on Android: plain text through [`copied`] and [`text`].
#[cfg(target_os = "android")]
pub struct AndroidClipboard;

#[cfg(target_os = "android")]
impl craft::platform::clipboard::ClipboardBackend for AndroidClipboard {
    fn write(&mut self, flavors: &[craft::platform::clipboard::Flavor]) -> Result<usize, craft::platform::clipboard::ClipboardError> {
        use craft::platform::clipboard::TEXT;
        match flavors.iter().position(|f| f.mime == TEXT) {
            Some(i) => {
                copied(String::from_utf8_lossy(&flavors[i].data).into_owned());
                Ok(i)
            }
            // Only text reaches Android's clipboard: anything else empties it.
            None => {
                copied(String::new());
                Ok(0)
            }
        }
    }

    fn read(&mut self, mimes: &[&str], limit: u64) -> Result<Option<craft::platform::clipboard::Flavor>, craft::platform::clipboard::ClipboardError> {
        use craft::platform::clipboard::{ClipboardError, Flavor, TEXT};
        if !mimes.contains(&TEXT) {
            return Ok(None);
        }
        let Some(t) = text().filter(|t| !t.is_empty()) else { return Ok(None) };
        if t.len() as u64 > limit {
            return Err(ClipboardError::TooLarge { limit });
        }
        Ok(Some(Flavor { mime: TEXT.into(), data: t.into_bytes() }))
    }

    fn read_image(&mut self, _limit: u64) -> Result<Option<craft::platform::clipboard::ClipboardImage>, craft::platform::clipboard::ClipboardError> {
        Ok(None)
    }

    fn read_files(&mut self, _limit: usize) -> Result<Option<Vec<std::path::PathBuf>>, craft::platform::clipboard::ClipboardError> {
        Ok(None)
    }

    fn has(&mut self, mimes: &[&str]) -> bool {
        mimes.contains(&craft::platform::clipboard::TEXT) && text().is_some_and(|t| !t.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_reaches_paste_and_android_once_then_system_clip_wins() {
        copied(String::new());
        assert_eq!(take_outgoing(), "c", "an empty copy still clears the system clip");
        copied("Zebra".into());
        assert_eq!(text().as_deref(), Some("Zebra"));
        assert_eq!(take_outgoing(), "cZebra");
        assert_eq!(take_outgoing(), "");
        from_system("from Settings".into());
        assert_eq!(text().as_deref(), Some("from Settings"));
    }
}
