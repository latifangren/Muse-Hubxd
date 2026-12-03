use atomic_write_file::AtomicWriteFile;
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub const DEFAULT_ID: Uuid = Uuid::from_u128(0x5b9e6a7f20324d19a86fd32a6b4219c5);

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Account {
    pub id: Uuid,
    pub name: String,
    pub archived: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Metadata {
    version: u32,
    accounts: Vec<Account>,
}

pub fn parse_id(id: &str) -> Result<Uuid, String> {
    Uuid::parse_str(id).map_err(|_| "ID akun harus berupa UUID yang valid.".into())
}

pub fn validate_name(name: &str) -> Result<String, String> {
    if name.chars().any(char::is_control) {
        return Err("Nama akun tidak boleh mengandung karakter kontrol.".into());
    }
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 60 {
        return Err("Nama akun harus berisi 1–60 karakter.".into());
    }
    Ok(name.to_owned())
}

fn validate_metadata(metadata: &Metadata) -> Result<(), String> {
    if metadata.version != 1 {
        return Err("Versi data akun tidak didukung; data tidak diubah.".into());
    }
    let mut ids = HashSet::new();
    for account in &metadata.accounts {
        if !ids.insert(account.id) {
            return Err("Data akun berisi UUID duplikat; data tidak diubah.".into());
        }
        if validate_name(&account.name)? != account.name {
            return Err("Nama pada data akun tidak valid; data tidak diubah.".into());
        }
    }
    if !ids.contains(&DEFAULT_ID) {
        return Err("Akun utama tidak ditemukan pada data; data tidak diubah.".into());
    }
    Ok(())
}

fn persist(path: &Path, metadata: &Metadata) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(metadata)
        .map_err(|_| "Data akun tidak dapat disiapkan.".to_owned())?;
    // AtomicWriteFile flushes and syncs the temporary file before replacing the
    // destination, including atomic replacement of an existing file on Windows.
    let mut file = AtomicWriteFile::open(path).map_err(|_| {
        "Data akun tidak dapat ditulis. Periksa izin dan ruang penyimpanan.".to_owned()
    })?;
    file.write_all(&bytes)
        .and_then(|_| file.commit())
        .map_err(|_| "Data akun gagal disimpan; perubahan tidak diterapkan.".to_owned())
}

pub struct AccountStore {
    path: PathBuf,
    metadata: Metadata,
    // The exclusive lock lives as long as the app state, not just during writes.
    _process_lock: File,
}

impl AccountStore {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        fs::create_dir_all(data_dir)
            .map_err(|_| "Direktori data aplikasi tidak dapat dibuat.".to_owned())?;
        let process_lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(data_dir.join("accounts.lock"))
            .map_err(|_| "Kunci data aplikasi tidak dapat dibuka.".to_owned())?;
        process_lock.try_lock_exclusive().map_err(|_| {
            "Muse Hub sedang digunakan proses lain, atau data tidak dapat dikunci. Tutup instance lain lalu coba lagi."
                .to_owned()
        })?;
        let path = data_dir.join("accounts.json");
        let metadata = match fs::read(&path) {
            Ok(bytes) => {
                let metadata: Metadata = serde_json::from_slice(&bytes)
                    .map_err(|_| "Data akun rusak; data tidak direset atau diubah.".to_owned())?;
                validate_metadata(&metadata)?;
                metadata
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let metadata = Metadata {
                    version: 1,
                    accounts: vec![Account {
                        id: DEFAULT_ID,
                        name: "Akun utama".into(),
                        archived: false,
                    }],
                };
                persist(&path, &metadata)?;
                metadata
            }
            Err(_) => return Err("Data akun tidak dapat dibaca; data tidak diubah.".into()),
        };
        Ok(Self {
            path,
            metadata,
            _process_lock: process_lock,
        })
    }

    pub fn accounts(&self) -> &[Account] {
        &self.metadata.accounts
    }

    pub fn account(&self, id: Uuid) -> Result<&Account, String> {
        self.accounts()
            .iter()
            .find(|account| account.id == id)
            .ok_or_else(|| "Akun tidak ditemukan.".into())
    }

    pub fn require_openable(&self, id: Uuid) -> Result<Account, String> {
        let account = self.account(id)?;
        if account.archived {
            return Err("Pulihkan akun yang diarsipkan sebelum membukanya.".into());
        }
        Ok(account.clone())
    }

    fn commit_with(
        &mut self,
        next: Metadata,
        write: impl FnOnce(&Path, &Metadata) -> Result<(), String>,
    ) -> Result<(), String> {
        write(&self.path, &next)?;
        self.metadata = next;
        Ok(())
    }

    pub fn create(&mut self, name: &str) -> Result<(), String> {
        let name = validate_name(name)?;
        let mut next = self.metadata.clone();
        next.accounts.push(Account {
            id: Uuid::new_v4(),
            name,
            archived: false,
        });
        self.commit_with(next, persist)
    }

    pub fn rename(&mut self, id: Uuid, name: &str) -> Result<(), String> {
        let name = validate_name(name)?;
        self.update(id, |account| account.name = name)
    }

    pub fn set_archived(&mut self, id: Uuid, archived: bool) -> Result<(), String> {
        self.update(id, |account| account.archived = archived)
    }

    fn update(&mut self, id: Uuid, update: impl FnOnce(&mut Account)) -> Result<(), String> {
        self.account(id)?;
        let mut next = self.metadata.clone();
        let account = next
            .accounts
            .iter_mut()
            .find(|account| account.id == id)
            .unwrap();
        update(account);
        self.commit_with(next, persist)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialize_and_round_trip_mutations() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = AccountStore::load(dir.path()).unwrap();
        assert_eq!(store.accounts()[0].id, DEFAULT_ID);
        assert_eq!(store.accounts()[0].name, "Akun utama");
        store.create("  Kedua 🐈  ").unwrap();
        let id = store.accounts()[1].id;
        assert_eq!(id.get_version_num(), 4);
        store.rename(id, "Baru").unwrap();
        store.set_archived(id, true).unwrap();
        assert!(store.require_openable(id).is_err());
        drop(store);
        let mut store = AccountStore::load(dir.path()).unwrap();
        assert_eq!(store.account(id).unwrap().name, "Baru");
        assert!(store.account(id).unwrap().archived);
        store.set_archived(id, false).unwrap();
        assert!(store.require_openable(id).is_ok());
        drop(store);
        assert!(
            !AccountStore::load(dir.path())
                .unwrap()
                .account(id)
                .unwrap()
                .archived
        );
    }

    #[test]
    fn validate_names_and_ids() {
        assert_eq!(validate_name("  Nama 🐈 ").unwrap(), "Nama 🐈");
        assert!(validate_name(&"🐈".repeat(60)).is_ok());
        for name in [
            "".into(),
            "   ".into(),
            "a\nb".into(),
            "\tA".into(),
            "x\u{7f}".into(),
            "🐈".repeat(61),
        ] {
            assert!(validate_name(&name).is_err());
        }
        for id in ["../default", "../../accounts.json", "/tmp", "not-a-uuid"] {
            assert!(parse_id(id).is_err());
        }
        assert_eq!(parse_id(&DEFAULT_ID.to_string()).unwrap(), DEFAULT_ID);
    }

    #[test]
    fn invalid_files_are_never_reset() {
        let default =
            serde_json::json!({"id": DEFAULT_ID, "name": "Akun utama", "archived": false});
        let cases = [
            "{broken".to_owned(),
            serde_json::json!({"version": 2, "accounts": [default.clone()]}).to_string(),
            serde_json::json!({"version": 1, "accounts": [default.clone(), default]}).to_string(),
            serde_json::json!({"version": 1, "accounts": []}).to_string(),
            serde_json::json!({"version": 1, "accounts": [{"id": "../bad", "name": "x", "archived": false}]}).to_string(),
        ];
        for bytes in cases {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("accounts.json");
            fs::write(&path, &bytes).unwrap();
            assert!(AccountStore::load(dir.path()).is_err());
            assert_eq!(fs::read_to_string(path).unwrap(), bytes);
        }
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("accounts.json")).unwrap();
        assert!(AccountStore::load(dir.path()).is_err());
        assert!(dir.path().join("accounts.json").is_dir());
    }

    #[test]
    fn failed_commit_does_not_publish_memory_or_change_file() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = AccountStore::load(dir.path()).unwrap();
        let before = fs::read(&store.path).unwrap();
        let old = store.metadata.clone();
        let mut next = old.clone();
        next.accounts[0].name = "Changed".into();
        assert!(
            store
                .commit_with(next, |_, _| Err("disk failure".into()))
                .is_err()
        );
        assert_eq!(store.metadata, old);
        assert_eq!(fs::read(&store.path).unwrap(), before);
    }

    #[test]
    fn second_instance_cannot_read_or_initialize_until_lock_released() {
        let dir = tempfile::tempdir().unwrap();
        let first = AccountStore::load(dir.path()).unwrap();
        assert!(
            AccountStore::load(dir.path())
                .err()
                .unwrap()
                .contains("proses lain")
        );
        drop(first);
        assert!(AccountStore::load(dir.path()).is_ok());
    }
}
