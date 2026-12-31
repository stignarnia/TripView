use anyhow::{Result, ensure};
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};

/// Documents and pictures, each under the hash of its contents: the same file is kept once, and never changes.
pub struct Files(PathBuf);

impl Files {
    /// A browser has no folders, and none of the files either.
    #[cfg(target_family = "wasm")]
    pub fn open(folder: PathBuf) -> Result<Self> { Ok(Self(folder)) }
    #[cfg(not(target_family = "wasm"))]
    pub fn open(folder: PathBuf) -> Result<Self> { use anyhow::Context; fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?; Ok(Self(folder)) }
    fn path(&self, id: &str) -> Result<PathBuf> {
        let hash = id.strip_prefix("file:").unwrap_or_default();
        ensure!(hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()), "not a file id: {id}");
        Ok(self.0.join(hash))
    }
    /// The id these contents have, wherever they are.
    pub fn id_of(bytes: &[u8]) -> String { format!("file:{}", Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect::<String>()) }
    /// How large it is here. None if it is not on this device, or if that is no file id.
    pub fn size(&self, id: &str) -> Option<u64> { fs::metadata(self.path(id).ok()?).ok().map(|m| m.len()) }
    /// Returns the id of the file's record.
    pub fn put(&self, bytes: &[u8]) -> Result<String> {
        let id = Self::id_of(bytes);
        let path = self.path(&id)?;
        // Written aside first, so that a crash cannot leave half a file under a good name.
        if !path.exists() { let part = path.with_extension("part"); fs::write(&part, bytes)?; fs::rename(part, path)? }
        Ok(id)
    }
    /// Takes it off this device.
    pub fn remove(&self, id: &str) -> Result<()> { match fs::remove_file(self.path(id)?) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()), _ => Ok(()) } }
    /// None if it has not been downloaded to this device.
    pub fn get(&self, id: &str) -> Result<Option<Vec<u8>>> {
        match fs::read(self.path(id)?) { Ok(b) => Ok(Some(b)), Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None), Err(e) => Err(e.into()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_same_file_is_kept_once() {
        let dir = std::env::temp_dir().join(format!("tripview-files-{:x}", getrandom::u64().unwrap()));
        let f = Files::open(dir.clone()).unwrap();
        let id = f.put(b"abc").unwrap();
        assert_eq!(id, "file:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!((f.put(b"abc").unwrap(), fs::read_dir(&dir).unwrap().count()), (id.clone(), 1));
        assert_eq!(f.get(&id).unwrap().as_deref(), Some(&b"abc"[..]));
        assert_eq!(f.get(&format!("file:{}", "0".repeat(64))).unwrap(), None);
        assert!(f.get("file:../../etc/passwd").is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
