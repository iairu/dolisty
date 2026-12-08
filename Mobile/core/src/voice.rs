//! Spoken quick add: the cleanup lives in the shared core
//! (`dolisty::core::voice`), so the desktop and web builds use it too.

/// Turn dictated text into quick-add text: "Call Anna tomorrow at 9 a.m.
/// priority one." → "Call Anna tomorrow at 9am p1".
#[uniffi::export]
pub fn normalise_spoken(text: String) -> String {
    dolisty::core::voice::normalise_spoken(&text)
}
