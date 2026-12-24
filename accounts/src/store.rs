//! The database. The commands of the owner open it too while the service runs,
//! so nothing of it is kept in memory.

use crate::error::Error;
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, params};
use std::{
    fs,
    path::Path,
    sync::{Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

const FILE: &str = "accounts.db";

pub struct Store(Mutex<Connection>);

/// What is needed to check who somebody is.
pub struct User {
    pub uuid: Uuid,
    pub pwhash: String,
    pub recovery_hash: String,
}

impl Store {
    /// Makes the database when there is none. Only the service does it, so that
    /// a mistake in the folder does not show an empty database to the owner.
    pub fn create(folder: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        fs::create_dir_all(folder)?;
        let mut options = fs::OpenOptions::new();
        options.create(true).append(true);
        // SQLite gives the same permissions to the files that it adds.
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options.open(folder.join(FILE))?;

        let store = Self::open(folder)?;
        store.db().execute_batch(
            "PRAGMA journal_mode = WAL;
            CREATE TABLE IF NOT EXISTS users (
                uuid TEXT NOT NULL PRIMARY KEY,
                username TEXT NOT NULL UNIQUE,
                display_username TEXT NOT NULL,
                pwhash TEXT NOT NULL,
                recovery_hash TEXT NOT NULL,
                created_at INTEGER NOT NULL
            ) STRICT;
            CREATE TABLE IF NOT EXISTS deleted (
                uuid TEXT NOT NULL PRIMARY KEY,
                deleted_at INTEGER NOT NULL
            ) STRICT;",
        )?;
        // For what a process left there if it died before it could do it.
        empty_journal(&store.db());
        Ok(store)
    }

    pub fn open(folder: &Path) -> Result<Self, rusqlite::Error> {
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let db = Connection::open_with_flags(folder.join(FILE), flags)?;
        db.execute_batch("PRAGMA secure_delete = ON;")?;
        Ok(Self(Mutex::new(db)))
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        self.0.lock().expect("nothing panics while it has the lock")
    }

    pub fn user(&self, name: &str) -> Result<Option<User>, Error> {
        let user = self
            .db()
            .prepare_cached("SELECT uuid, pwhash, recovery_hash FROM users WHERE username = ?1")?
            .query_row([name.to_ascii_lowercase()], |row| {
                Ok(User {
                    uuid: read_uuid(row)?,
                    pwhash: row.get(1)?,
                    recovery_hash: row.get(2)?,
                })
            })
            .optional()?;
        Ok(user)
    }

    /// The name, as the player wrote it, and the hash of the password.
    pub fn name_and_pwhash(&self, uuid: Uuid) -> Result<Option<(String, String)>, Error> {
        let found = self
            .db()
            .prepare_cached("SELECT display_username, pwhash FROM users WHERE uuid = ?1")?
            .query_row([uuid.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))
            .optional()?;
        Ok(found)
    }

    pub fn insert(&self, name: &str, pwhash: &str, recovery_hash: &str) -> Result<Uuid, Error> {
        let uuid = Uuid::new_v4();
        // The database decides who was first when two people ask for a name at once.
        let added = self.db().execute(
            "INSERT INTO users
                (uuid, username, display_username, pwhash, recovery_hash, created_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                ON CONFLICT (username) DO NOTHING",
            params![
                uuid.to_string(),
                name.to_ascii_lowercase(),
                name,
                pwhash,
                recovery_hash,
                unix_time(),
            ],
        )?;
        if added == 0 {
            return Err(Error::NameTaken);
        }
        Ok(uuid)
    }

    /// Changes both hashes, or says `false` when the account is not as it was
    /// when `user` was read. So of two requests at once with the same password
    /// or code, only one works.
    pub fn set_hashes(&self, user: &User, pwhash: &str, recovery: &str) -> Result<bool, Error> {
        let db = self.db();
        let changed = db.execute(
            "UPDATE users SET pwhash = ?1, recovery_hash = ?2
                WHERE uuid = ?3 AND pwhash = ?4 AND recovery_hash = ?5",
            params![
                pwhash,
                recovery,
                user.uuid.to_string(),
                user.pwhash,
                user.recovery_hash,
            ],
        )?;
        empty_journal(&db);
        Ok(changed == 1)
    }

    /// Deletes the account, if it is still as it was when `user` was read, and
    /// writes down its uuid.
    pub fn delete(&self, user: &User) -> Result<bool, Error> {
        let mut db = self.db();
        let changes = db.transaction()?;
        let deleted = changes.execute(
            "DELETE FROM users WHERE uuid = ?1 AND pwhash = ?2",
            params![user.uuid.to_string(), user.pwhash],
        )?;
        if deleted == 0 {
            return Ok(false);
        }
        changes.execute(
            "INSERT INTO deleted (uuid, deleted_at) VALUES (?1, ?2)",
            params![user.uuid.to_string(), unix_time()],
        )?;
        changes.commit()?;
        empty_journal(&db);
        Ok(true)
    }

    pub fn rename(&self, name: &str, new_name: &str) -> Result<(), Error> {
        let user = self.user(name)?.ok_or(Error::UnknownUser)?;
        let db = self.db();
        let changed = db.execute(
            "UPDATE OR IGNORE users SET username = ?1, display_username = ?2 WHERE uuid = ?3",
            params![
                new_name.to_ascii_lowercase(),
                new_name,
                user.uuid.to_string(),
            ],
        )?;
        if changed == 0 {
            return Err(Error::NameTaken);
        }
        empty_journal(&db);
        Ok(())
    }

    /// The accounts deleted here whose characters may still be in the game.
    pub fn deleted(&self) -> Result<Vec<Uuid>, Error> {
        let db = self.db();
        let mut query = db.prepare("SELECT uuid FROM deleted ORDER BY deleted_at, uuid")?;
        let uuids = query.query_map([], read_uuid)?.collect::<Result<_, _>>()?;
        Ok(uuids)
    }

    /// Puts these accounts in the list and, if a backup brought them back,
    /// deletes them again.
    pub fn delete_again(&self, uuids: &[Uuid]) -> Result<(), Error> {
        let mut db = self.db();
        let changes = db.transaction()?;
        for uuid in uuids {
            let uuid = uuid.to_string();
            changes.execute("DELETE FROM users WHERE uuid = ?1", [&uuid])?;
            changes.execute(
                "INSERT OR IGNORE INTO deleted (uuid, deleted_at) VALUES (?1, ?2)",
                params![uuid, unix_time()],
            )?;
        }
        changes.commit()?;
        empty_journal(&db);
        Ok(())
    }

    /// Removes all of them from the list or, when one is not there, says which
    /// and removes none.
    pub fn clear_deleted(&self, uuids: &[Uuid]) -> Result<Result<(), Uuid>, Error> {
        let mut db = self.db();
        let changes = db.transaction()?;
        for uuid in uuids {
            if changes.execute("DELETE FROM deleted WHERE uuid = ?1", [uuid.to_string()])? == 0 {
                return Ok(Err(*uuid));
            }
        }
        changes.commit()?;
        empty_journal(&db);
        Ok(Ok(()))
    }
}

/// Takes what was deleted or changed out of the files. `secure_delete` cleans
/// the database, but the journal (WAL) keeps the old data until it is emptied.
fn empty_journal(db: &Connection) {
    // It waits some seconds for whoever is reading, and then says if it gave up.
    let gave_up = db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
        row.get::<_, bool>(0)
    });
    if !matches!(gave_up, Ok(false)) {
        tracing::warn!(?gave_up, "could not empty the journal of the database");
    }
}

/// Reads the uuid in the first column.
fn read_uuid(row: &Row<'_>) -> rusqlite::Result<Uuid> {
    let text: String = row.get(0)?;
    Uuid::parse_str(&text).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, error.into())
    })
}

fn unix_time() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs().cast_signed())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_cleans_what_a_dead_process_left() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::create(folder.path()).unwrap();
        store.insert("somebody", "password", "code").unwrap();
        // It dies after the deletion: these are the files that it leaves.
        store.db().execute("DELETE FROM users", []).unwrap();
        let left = tempfile::tempdir().unwrap();
        for file in fs::read_dir(folder.path()).unwrap() {
            let file = file.unwrap();
            fs::copy(file.path(), left.path().join(file.file_name())).unwrap();
        }
        let is_there = || {
            let mut files = fs::read_dir(left.path()).unwrap();
            files.any(|file| {
                let bytes = fs::read(file.unwrap().path()).unwrap();
                String::from_utf8_lossy(&bytes).contains("somebody")
            })
        };
        assert!(is_there());
        let store = Store::create(left.path()).unwrap();
        assert!(!is_there());
        assert!(store.user("somebody").unwrap().is_none());
    }

    /// With many accounts SQLite moves them between pages, and an old copy
    /// could stay in the space that is left.
    #[test]
    fn nothing_stays_of_who_is_gone() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::create(folder.path()).unwrap();
        let name = |n: usize| format!("Player-{n:03}-");
        // As long as the real ones.
        let hash = |kind: &str, n: usize| format!("{kind}-{n:03}-{}", "x".repeat(86));
        for n in 0..300 {
            store
                .insert(&name(n), &hash("password", n), &hash("code", n))
                .unwrap();
        }
        let read = || -> Vec<String> {
            fs::read_dir(folder.path())
                .unwrap()
                .map(|file| fs::read(file.unwrap().path()).unwrap())
                .map(|bytes| String::from_utf8_lossy(&bytes).to_lowercase())
                .collect()
        };
        let is_in = |files: &[String], text: &str| files.iter().any(|file| file.contains(text));

        // Not in order: 97 and 300 have no common divisor.
        for (count, n) in (0..200).map(|n| n * 97 % 300).enumerate() {
            let user = store.user(&name(n)).unwrap().unwrap();
            match count % 3 {
                0 => assert!(store.set_hashes(&user, "new", "new").unwrap()),
                1 => store.rename(&name(n), &format!("other-{n}")).unwrap(),
                _ => assert!(store.delete(&user).unwrap()),
            }
        }
        let files = read();
        for (count, n) in (0..300).map(|n| n * 97 % 300).enumerate() {
            let (changed, renamed, deleted) = match count {
                200.. => (false, false, false),
                _ => (count % 3 == 0, count % 3 == 1, count % 3 == 2),
            };
            let name = name(n).to_lowercase();
            assert_eq!(is_in(&files, &name), !renamed && !deleted, "{name}");
            for kind in ["password", "code"] {
                let hash = hash(kind, n);
                assert_eq!(is_in(&files, &hash), !changed && !deleted, "{hash}");
            }
        }

        let uuids = store.deleted().unwrap();
        assert!(uuids.iter().all(|uuid| is_in(&files, &uuid.to_string())));
        assert_eq!(store.clear_deleted(&uuids), Ok(Ok(())));
        let files = read();
        assert!(!uuids.iter().any(|uuid| is_in(&files, &uuid.to_string())));
    }
}
