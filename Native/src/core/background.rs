//! Where the pictures behind the pages are kept: a `backgrounds` folder
//! beside the data file, or the browser's storage in the web app. They stay
//! on this device.

use super::store::Store;
use std::io;

#[cfg(target_arch = "wasm32")]
const WEB_BACKGROUND: &str = "dolisty.background.";

#[cfg(target_arch = "wasm32")]
impl Store {
    /// Keep a picture (as a JPEG). Returns its stored name.
    pub fn keep_background(&self, jpeg: &[u8]) -> io::Result<String> {
        let name = format!("{}.jpg", super::model::new_id());
        crate::web::write_key(
            &format!("{WEB_BACKGROUND}{name}"),
            &crate::web::base64_encode(jpeg),
        )
        .map_err(io::Error::other)?;
        Ok(name)
    }
    pub fn read_background(&self, name: &str) -> Option<Vec<u8>> {
        let text = crate::web::read_key(&format!("{WEB_BACKGROUND}{name}"))?;
        Some(crate::web::base64_decode(&text))
    }
    pub fn remove_background(&self, name: &str) {
        crate::web::remove_key(&format!("{WEB_BACKGROUND}{name}"));
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Store {
    /// The file of a stored picture. The name comes from the settings, so
    /// only its last part counts: it never leads out of the folder.
    fn background_path(&self, name: &str) -> Option<std::path::PathBuf> {
        let file = std::path::Path::new(name).file_name()?;
        Some(self.dir.join("backgrounds").join(file))
    }

    /// Keep a picture (as a JPEG). Returns its stored name.
    pub fn keep_background(&self, jpeg: &[u8]) -> io::Result<String> {
        let name = format!("{}.jpg", super::model::new_id());
        let path = self
            .background_path(&name)
            .ok_or(io::ErrorKind::InvalidInput)?;
        std::fs::create_dir_all(self.dir.join("backgrounds"))?;
        std::fs::write(path, jpeg)?;
        Ok(name)
    }
    pub fn read_background(&self, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.background_path(name)?).ok()
    }
    pub fn remove_background(&self, name: &str) {
        if let Some(path) = self.background_path(name) {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn pictures_stay_in_their_folder() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().to_path_buf());
        std::fs::write(dir.path().join("data.json"), "{}").unwrap();
        let name = store.keep_background(b"picture").unwrap();
        assert_eq!(
            store.read_background(&name).as_deref(),
            Some(&b"picture"[..])
        );
        assert!(store.read_background("../data.json").is_none());
        store.remove_background("../data.json");
        assert!(dir.path().join("data.json").exists());
        store.remove_background(&name);
        assert!(store.read_background(&name).is_none());
        store.remove_background("");
        store.remove_background("..");
    }
}
