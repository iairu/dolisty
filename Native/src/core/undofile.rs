//! The undo steps on the disk (see `core::history`), in a file of their own
//! beside the data file, or the browser's storage in the web app. With app
//! lock on they are encrypted with the same passcode.

use super::history::History;
use super::lock;
use super::model::AppData;
use super::store::Store;

#[cfg(target_arch = "wasm32")]
const WEB_UNDO: &str = "dolisty.undo";

impl Store {
    /// Keep the undo steps for the next start. They are a convenience, so
    /// nobody is told when that does not work; steps that no longer fit the
    /// passcode or the data must not stay behind, though.
    pub fn save_history(&self, history: &History, data: &AppData) {
        self.write_history(&history.save(data));
    }

    /// The same with the steps from [`History::save`]. No steps: no file.
    pub(crate) fn write_history(&self, steps: &[u8]) {
        if steps.is_empty() {
            return self.remove_history();
        }
        let bytes = match self.key() {
            Some(key) => key.seal(steps),
            None => steps.to_vec(),
        };
        if self.write_undo(&bytes).is_err() {
            self.remove_history();
        }
    }

    /// The undo steps from before, for the `data` just loaded.
    pub fn load_history(&self, data: &AppData) -> History {
        let Some(bytes) = self.read_undo() else {
            return History::default();
        };
        let steps = match (self.key(), lock::is_locked(&bytes)) {
            (Some(key), true) => key.open(&bytes).unwrap_or_default(),
            (None, false) => bytes,
            // From before the lock was turned on or off.
            _ => return History::default(),
        };
        History::load(&steps, data)
    }
}

#[cfg(target_arch = "wasm32")]
impl Store {
    fn read_undo(&self) -> Option<Vec<u8>> {
        let text = crate::web::read_key(WEB_UNDO)?;
        Some(lock::from_text(&text).unwrap_or_else(|| text.into_bytes()))
    }
    fn write_undo(&self, bytes: &[u8]) -> Result<(), String> {
        let text = if lock::is_locked(bytes) {
            lock::to_text(bytes)
        } else {
            String::from_utf8_lossy(bytes).into_owned()
        };
        crate::web::write_key(WEB_UNDO, &text)
    }
    pub(crate) fn remove_history(&self) {
        crate::web::remove_key(WEB_UNDO);
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Store {
    fn undo_file(&self) -> std::path::PathBuf {
        self.dir.join("undo.jsonl")
    }
    fn read_undo(&self) -> Option<Vec<u8>> {
        std::fs::read(self.undo_file()).ok()
    }
    fn write_undo(&self, bytes: &[u8]) -> std::io::Result<()> {
        super::safe_write::write(&self.undo_file(), bytes)
    }
    pub(crate) fn remove_history(&self) {
        let _ = std::fs::remove_file(self.undo_file());
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::super::model::Task;
    use super::*;

    #[test]
    fn steps_are_locked_with_the_data() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::new(dir.path().to_path_buf());
        let mut data = AppData::default();
        let mut history = History::default();
        data.tasks.push(Task::new("Secret plan"));
        history.checkpoint("Delete task", &data);
        data.tasks.clear();
        store.save(&data).unwrap();
        store.save_history(&history, &data);
        let read = |s: &Store| std::fs::read(s.undo_file()).ok();
        assert!(String::from_utf8(read(&store).unwrap())
            .unwrap()
            .contains("Secret plan"));

        // Turning the lock on leaves no readable steps behind.
        store.set_passcode_rounds(Some("2468"), &data, 10).unwrap();
        assert!(read(&store).is_none());
        store.save_history(&history, &data);
        assert!(lock::is_locked(&read(&store).unwrap()));
        assert!(!Store::new(dir.path().into()).load_history(&data).can_undo());
        let mut other = Store::new(dir.path().to_path_buf());
        assert!(other.unlock("2468"));
        let mut back = other.load_history(&data);
        assert_eq!(back.undo(&mut data).as_deref(), Some("Delete task"));
        assert_eq!(data.tasks[0].title, "Secret plan");

        // Nothing to undo: no file.
        store.save_history(&History::default(), &data);
        assert!(read(&store).is_none());
    }
}
