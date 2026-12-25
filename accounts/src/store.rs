//! The database. The commands of the owner open it too while the service runs,
//! so nothing of it is kept in memory.

use crate::{
    dates::{Dates, Day},
    error::Error,
    names,
};
use rusqlite::{
    Connection, OpenFlags, OptionalExtension, Row, Transaction, TransactionBehavior, params,
};
use std::{
    fs,
    path::Path,
    sync::{Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

const FILE: &str = "accounts.db";

/// How many days there are to cancel a deletion, after the one when it was
/// asked for.
const WAIT: i64 = 14;
/// After how many days without use an account is deleted: 24 months.
const UNUSED: i64 = 730;

/// What tells the time that the database keeps.
pub type Clock = Box<dyn Fn() -> SystemTime + Send + Sync>;

pub struct Store {
    db: Mutex<Connection>,
    clock: Clock,
}

/// What is needed to check who somebody is.
pub struct User {
    pub uuid: Uuid,
    pub pwhash: String,
    pub recovery_hash: String,
    /// When the account waits to be deleted, the last day to cancel it.
    pub waits_until: Option<Day>,
}

/// How many accounts [`Store::delete_due`] deleted, and why.
#[derive(Debug, PartialEq, Eq)]
pub struct Due {
    /// Their players asked for it.
    pub asked: usize,
    /// Nobody used them for too long.
    pub unused: usize,
}

impl Store {
    /// Makes the database when there is none. Only the service does it, so that
    /// a mistake in the folder does not show an empty database to the owner.
    pub fn create(folder: &Path, clock: Clock) -> Result<Self, Box<dyn std::error::Error>> {
        fs::create_dir_all(folder)?;
        let mut options = fs::OpenOptions::new();
        options.create(true).append(true);
        // SQLite gives the same permissions to the files that it adds.
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options.open(folder.join(FILE))?;

        let store = Self::connect(folder, clock)?;
        // The columns that came later are in `add_columns`.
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
        store.add_columns()?;
        // For what a process left there if it died before it could do it.
        empty_journal(&store.db());
        Ok(store)
    }

    pub fn open(folder: &Path, clock: Clock) -> Result<Self, rusqlite::Error> {
        let store = Self::connect(folder, clock)?;
        // Not only the service: the commands open an old backup before it.
        store.add_columns()?;
        Ok(store)
    }

    fn connect(folder: &Path, clock: Clock) -> Result<Self, rusqlite::Error> {
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let db = Connection::open_with_flags(folder.join(FILE), flags)?;
        db.execute_batch("PRAGMA secure_delete = ON;")?;
        Ok(Self {
            db: Mutex::new(db),
            clock,
        })
    }

    /// Adds what a database made by an older version of this program lacks.
    fn add_columns(&self) -> Result<(), rusqlite::Error> {
        let today = Day::of(self.now());
        let mut db = self.db();
        // Nobody else can write from here to the end, so of two processes at once the
        // second one finds the columns.
        let changes = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        // A number that is for this, and starts as 0. Looking for the columns is not
        // safe: SQLite may answer with what it read before the transaction.
        let version: i64 = changes.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version == 0 {
            // - The day of the last use, as in `Day`. The hour is not needed.
            // - 1 while the account waits to be deleted.
            // - When that was asked for or cancelled the last time, in Unix seconds.
            changes.execute_batch(
                "ALTER TABLE users ADD COLUMN last_used INTEGER;
                ALTER TABLE users ADD COLUMN delete_requested INTEGER NOT NULL DEFAULT 0;
                ALTER TABLE users ADD COLUMN request_changed_at INTEGER;
                PRAGMA user_version = 1;",
            )?;
        }
        // For the accounts of before, the time without use starts now. Every time,
        // because an older version could run again and create others.
        changes.execute(
            "UPDATE users SET last_used = ?1
                WHERE last_used IS NULL",
            [today.0],
        )?;
        changes.commit()
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        self.db
            .lock()
            .expect("nothing panics while it has the lock")
    }

    /// In Unix seconds.
    fn now(&self) -> i64 {
        (self.clock)()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_secs().cast_signed())
    }

    pub fn user(&self, name: &str) -> Result<Option<User>, Error> {
        let user = self
            .db()
            .prepare_cached(
                "SELECT uuid, pwhash, recovery_hash,
                    iif(delete_requested, request_changed_at, NULL)
                    FROM users WHERE username = ?1",
            )?
            .query_row([name.to_ascii_lowercase()], |row| {
                Ok(User {
                    uuid: read_uuid(row)?,
                    pwhash: row.get(1)?,
                    recovery_hash: row.get(2)?,
                    waits_until: row.get::<_, Option<i64>>(3)?.map(last_day),
                })
            })
            .optional()?;
        Ok(user)
    }

    /// The name, as the player wrote it.
    pub fn name(&self, uuid: Uuid) -> Result<Option<String>, Error> {
        let name = self
            .db()
            .prepare_cached("SELECT display_username FROM users WHERE uuid = ?1")?
            .query_row([uuid.to_string()], |row| row.get(0))
            .optional()?;
        Ok(name)
    }

    /// If the account still has this hash of the password, and does not wait to
    /// be deleted.
    pub fn can_enter(&self, uuid: Uuid, pwhash: &str) -> Result<bool, Error> {
        let can = self
            .db()
            .prepare_cached(
                "SELECT 1 FROM users WHERE uuid = ?1 AND pwhash = ?2 AND delete_requested = 0",
            )?
            .exists([&uuid.to_string(), pwhash])?;
        Ok(can)
    }

    pub fn insert(&self, name: &str, pwhash: &str, recovery_hash: &str) -> Result<Uuid, Error> {
        let uuid = Uuid::new_v4();
        let now = self.now();
        // The database decides who was first when two people ask for a name at once.
        let added = self.db().execute(
            "INSERT INTO users
                (uuid, username, display_username, pwhash, recovery_hash, created_at, last_used)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                ON CONFLICT (username) DO NOTHING",
            params![
                uuid.to_string(),
                name.to_ascii_lowercase(),
                name,
                pwhash,
                recovery_hash,
                now,
                Day::of(now).0,
            ],
        )?;
        if added == 0 {
            return Err(Error::NameTaken);
        }
        Ok(uuid)
    }

    /// Changes both hashes, or says `false` when the account is not as it was
    /// when `user` was read, or waits to be deleted. So of two requests at once
    /// with the same password or code, only one works.
    pub fn set_hashes(&self, user: &User, pwhash: &str, recovery: &str) -> Result<bool, Error> {
        let today = Day::of(self.now());
        let db = self.db();
        let changed = db.execute(
            "UPDATE users SET pwhash = ?1, recovery_hash = ?2, last_used = ?3
                WHERE uuid = ?4 AND pwhash = ?5 AND recovery_hash = ?6 AND delete_requested = 0",
            params![
                pwhash,
                recovery,
                today.0,
                user.uuid.to_string(),
                user.pwhash,
                user.recovery_hash,
            ],
        )?;
        empty_journal(&db);
        Ok(changed == 1)
    }

    /// Writes down that somebody entered the game with the account today. Only
    /// the first time of the day there is something to write.
    pub fn mark_used(&self, user: &User) -> Result<(), Error> {
        let today = Day::of(self.now());
        self.db()
            .prepare_cached(
                "UPDATE users SET last_used = ?1
                    WHERE uuid = ?2 AND pwhash = ?3 AND delete_requested = 0
                        AND last_used IS NOT ?1",
            )?
            .execute(params![today.0, user.uuid.to_string(), user.pwhash])?;
        Ok(())
    }

    /// Asks for the deletion of the account, and gives the last day to cancel
    /// it, or nothing when the account is not as it was when `user` was read.
    /// If it waits already, only gives the day.
    ///
    /// Each change is newer than the one before, even in the same second or
    /// when the clock goes back: `merge_dates` has to know which was the last.
    pub fn ask_deletion(&self, user: &User) -> Result<Option<Day>, Error> {
        let asked_at = self
            .db()
            .prepare_cached(
                "UPDATE users SET
                    request_changed_at = iif(delete_requested, request_changed_at,
                        max(?1, ifnull(request_changed_at + 1, ?1))),
                    delete_requested = 1
                    WHERE uuid = ?2 AND pwhash = ?3 AND recovery_hash = ?4
                    RETURNING request_changed_at",
            )?
            .query_one(
                params![
                    self.now(),
                    user.uuid.to_string(),
                    user.pwhash,
                    user.recovery_hash,
                ],
                |row| row.get(0),
            )
            .optional()?;
        Ok(asked_at.map(last_day))
    }

    /// Cancels the deletion of the account and changes both hashes, or says
    /// `false` when it is not as it was when `user` was read, or does not wait.
    /// The time is as in [`ask_deletion`](Self::ask_deletion).
    pub fn cancel_deletion(
        &self,
        user: &User,
        pwhash: &str,
        recovery: &str,
    ) -> Result<bool, Error> {
        let now = self.now();
        let db = self.db();
        let changed = db.execute(
            "UPDATE users SET pwhash = ?1, recovery_hash = ?2, last_used = ?3,
                delete_requested = 0, request_changed_at = max(?4, request_changed_at + 1)
                WHERE uuid = ?5 AND pwhash = ?6 AND recovery_hash = ?7 AND delete_requested = 1",
            params![
                pwhash,
                recovery,
                Day::of(now).0,
                now,
                user.uuid.to_string(),
                user.pwhash,
                user.recovery_hash,
            ],
        )?;
        empty_journal(&db);
        Ok(changed == 1)
    }

    /// Deletes the account at once, if it is still as it was when `user` was
    /// read, and writes down its uuid.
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
            params![user.uuid.to_string(), self.now()],
        )?;
        changes.commit()?;
        empty_journal(&db);
        Ok(true)
    }

    /// Deletes the accounts that waited for it long enough, and the ones that
    /// nobody uses, and writes down their uuids.
    pub fn delete_due(&self) -> Result<Due, Error> {
        let now = self.now();
        let today = Day::of(now);
        let mut db = self.db();
        // Nobody can use an account, or cancel its deletion, from here to the end.
        let changes = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let waiting: Vec<(Uuid, i64)> = changes
            .prepare("SELECT uuid, request_changed_at FROM users WHERE delete_requested = 1")?
            .query_map([], |row| Ok((read_uuid(row)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?;
        let asked: Vec<Uuid> = waiting
            .into_iter()
            .filter(|(_, asked_at)| today > last_day(*asked_at))
            .map(|(uuid, _)| uuid)
            .collect();
        // An account that waits is not here: the page promised its player a day.
        let unused: Vec<(Uuid, String)> = changes
            .prepare(
                "SELECT uuid, username FROM users
                    WHERE delete_requested = 0 AND ?1 - last_used > ?2",
            )?
            .query_map([today.0, UNUSED], |row| Ok((read_uuid(row)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?;
        // Only the owner gives these names, and the admin may not play.
        let unused: Vec<Uuid> = unused
            .into_iter()
            .filter(|(_, name)| !names::is_reserved(name))
            .map(|(uuid, _)| uuid)
            .collect();
        delete_all(&changes, &asked, now)?;
        delete_all(&changes, &unused, now)?;
        changes.commit()?;
        empty_journal(&db);
        Ok(Due {
            asked: asked.len(),
            unused: unused.len(),
        })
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
        delete_all(&changes, uuids, self.now())?;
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

    /// The dates of all the accounts.
    pub fn dates(&self) -> Result<Vec<Dates>, Error> {
        let db = self.db();
        let mut query = db.prepare(
            "SELECT uuid, last_used, delete_requested, request_changed_at FROM users ORDER BY uuid",
        )?;
        let dates = query.query_map([], |row| {
            Ok(Dates {
                uuid: read_uuid(row)?,
                last_used: row.get(1)?,
                delete_requested: row.get(2)?,
                request_changed_at: row.get(3)?,
            })
        })?;
        Ok(dates.collect::<Result<_, _>>()?)
    }

    /// Gives to each account that exists the newest of its dates and of these.
    /// They can come in any order, and more than once.
    pub fn merge_dates(&self, dates: &[Dates]) -> Result<(), Error> {
        let mut db = self.db();
        let changes = db.transaction()?;
        for new in dates {
            let uuid = new.uuid.to_string();
            changes.execute(
                "UPDATE users SET last_used = ?2
                    WHERE uuid = ?1 AND ?2 > ifnull(last_used, -1)",
                params![uuid, new.last_used],
            )?;
            // Of a request and a cancellation in the same second, the cancellation stays:
            // it is the one that loses nothing.
            changes.execute(
                "UPDATE users SET delete_requested = ?2, request_changed_at = ?3
                    WHERE uuid = ?1 AND (?3 > ifnull(request_changed_at, -1)
                        OR (?3 = request_changed_at AND ?2 < delete_requested))",
                params![uuid, new.delete_requested, new.request_changed_at],
            )?;
        }
        changes.commit()?;
        Ok(())
    }
}

/// The last day to cancel a deletion that was asked for at this moment.
fn last_day(asked_at: i64) -> Day { Day(Day::of(asked_at).0 + WAIT) }

/// Deletes these accounts, if they exist, and puts them in the list.
fn delete_all(changes: &Transaction<'_>, uuids: &[Uuid], now: i64) -> rusqlite::Result<()> {
    for uuid in uuids {
        let uuid = uuid.to_string();
        changes.execute("DELETE FROM users WHERE uuid = ?1", [&uuid])?;
        changes.execute(
            "INSERT OR IGNORE INTO deleted (uuid, deleted_at) VALUES (?1, ?2)",
            params![uuid, now],
        )?;
    }
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::{
            Arc,
            atomic::{AtomicI64, Ordering},
        },
        time::Duration,
    };
    use tempfile::TempDir;

    const DAY: i64 = 24 * 60 * 60;
    /// 2026-12-24, at 00:00 UTC.
    const START: i64 = 20_811 * DAY;

    /// A clock that only moves when asked.
    #[derive(Clone)]
    struct Time(Arc<AtomicI64>);

    impl Time {
        fn new() -> Self { Self(Arc::new(AtomicI64::new(START))) }

        fn set(&self, time: i64) { self.0.store(time, Ordering::SeqCst); }

        fn clock(&self) -> Clock {
            let time = self.0.clone();
            Box::new(move || {
                let seconds = time.load(Ordering::SeqCst).cast_unsigned();
                UNIX_EPOCH + Duration::from_secs(seconds)
            })
        }
    }

    fn store() -> (Store, Time, TempDir) {
        let (folder, time) = (tempfile::tempdir().unwrap(), Time::new());
        let store = Store::create(folder.path(), time.clock()).unwrap();
        (store, time, folder)
    }

    fn user(store: &Store, name: &str) -> User { store.user(name).unwrap().unwrap() }

    /// The dates of an account, as the command prints them.
    fn dates(store: &Store, name: &str) -> String {
        let uuid = user(store, name).uuid;
        let dates = store.dates().unwrap();
        let dates = dates.iter().find(|dates| dates.uuid == uuid).unwrap();
        dates.to_string()[37..].to_owned()
    }

    /// The database as the first version of this program made it, with these
    /// accounts.
    fn old_database(folder: &Path, names: &[&str]) -> Connection {
        let db = Connection::open(folder.join(FILE)).unwrap();
        db.execute_batch(
            "PRAGMA secure_delete = ON;
            PRAGMA journal_mode = WAL;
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
        )
        .unwrap();
        for name in names {
            old_insert(&db, name, "password", "code");
        }
        db
    }

    /// How that version created an account.
    fn old_insert(db: &Connection, name: &str, pwhash: &str, recovery_hash: &str) {
        let added = db.execute(
            "INSERT INTO users
                (uuid, username, display_username, pwhash, recovery_hash, created_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                ON CONFLICT (username) DO NOTHING",
            params![
                Uuid::new_v4().to_string(),
                name.to_ascii_lowercase(),
                name,
                pwhash,
                recovery_hash,
                1_790_000_000,
            ],
        );
        assert_eq!(added.unwrap(), 1);
    }

    #[test]
    fn an_old_database_gets_the_columns() {
        let (folder, time) = (tempfile::tempdir().unwrap(), Time::new());
        old_database(folder.path(), &["One", "Two"]);
        // As the script does with a backup: a command opens it before the service.
        let store = Store::open(folder.path(), time.clock()).unwrap();
        for name in ["one", "two"] {
            assert_eq!(dates(&store, name), "20811 0 -");
            assert!(user(&store, name).waits_until.is_none());
        }
        assert_eq!(
            store.name(user(&store, "one").uuid).unwrap().unwrap(),
            "One"
        );
        store.ask_deletion(&user(&store, "one")).unwrap().unwrap();

        // The old version runs again, and creates an account.
        old_insert(&store.db(), "Three", "password", "code");
        assert_eq!(dates(&store, "three"), "- 0 -");
        time.set(START + 5 * DAY);
        let store = Store::open(folder.path(), time.clock()).unwrap();
        assert_eq!(dates(&store, "one"), format!("20811 1 {START}"));
        assert_eq!(dates(&store, "two"), "20811 0 -");
        assert_eq!(dates(&store, "three"), "20816 0 -");
        time.set(START + 6 * DAY);
        let store = Store::create(folder.path(), time.clock()).unwrap();
        assert_eq!(dates(&store, "three"), "20816 0 -");

        // A new database has the same columns.
        let columns = |store: &Store| -> Vec<(String, String, bool, Option<String>)> {
            let db = store.db();
            let mut query = db.prepare("PRAGMA table_info(users)").unwrap();
            let columns = query.query_map([], |row| {
                Ok((row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?))
            });
            columns.unwrap().collect::<Result<_, _>>().unwrap()
        };
        let (new, ..) = self::store();
        assert_eq!(columns(&new).len(), 9);
        assert_eq!(columns(&new), columns(&store));
    }

    #[test]
    fn many_can_open_an_old_database_at_once() {
        for _ in 0..20 {
            let (folder, time) = (tempfile::tempdir().unwrap(), Time::new());
            old_database(folder.path(), &["somebody"]);
            let start = std::sync::Barrier::new(8);
            std::thread::scope(|scope| {
                for n in 0..8 {
                    let (folder, time, start) = (folder.path(), &time, &start);
                    scope.spawn(move || {
                        start.wait();
                        let store = match n {
                            0 => Store::create(folder, time.clock()).unwrap(),
                            _ => Store::open(folder, time.clock()).unwrap(),
                        };
                        assert_eq!(dates(&store, "somebody"), "20811 0 -");
                    });
                }
            });
        }
    }

    #[test]
    fn a_use_is_written_once_a_day() {
        let (store, time, _folder) = store();
        store.insert("somebody", "password", "code").unwrap();
        let changes = || store.db().total_changes();
        let before = changes();
        let account = user(&store, "somebody");
        time.set(START + DAY - 1);
        store.mark_used(&account).unwrap();
        assert_eq!(changes(), before);
        time.set(START + DAY);
        for _ in 0..3 {
            store.mark_used(&account).unwrap();
            assert_eq!(changes(), before + 1);
            assert_eq!(dates(&store, "somebody"), "20812 0 -");
        }

        // Asking for the deletion is not a use, and neither is what comes after.
        time.set(START + 2 * DAY);
        store.ask_deletion(&account).unwrap().unwrap();
        store.mark_used(&account).unwrap();
        let asked = START + 2 * DAY;
        assert_eq!(dates(&store, "somebody"), format!("20812 1 {asked}"));

        time.set(START + 3 * DAY);
        assert!(store.cancel_deletion(&account, "new", "code").unwrap());
        let cancelled = START + 3 * DAY;
        assert_eq!(dates(&store, "somebody"), format!("20814 0 {cancelled}"));
        time.set(START + 4 * DAY);
        assert!(!store.set_hashes(&account, "x", "x").unwrap());
        assert!(
            store
                .set_hashes(&user(&store, "somebody"), "x", "x")
                .unwrap()
        );
        assert_eq!(dates(&store, "somebody"), format!("20815 0 {cancelled}"));
    }

    /// Also in the same second, or when the clock goes back: if not, a backup
    /// could bring back what the player changed after it.
    #[test]
    fn each_change_of_a_request_is_newer_than_the_one_before() {
        let (store, time, _folder) = store();
        store.insert("somebody", "password", "code").unwrap();
        let now = || store.dates().unwrap().remove(0);
        let mut before = vec![now()];
        for (n, (clock, changed_at)) in [
            (0, 0),
            (0, 1),
            (0, 2),
            (-50, 3),
            (-DAY, 4),
            (100, 100),
            (100, 101),
            (99, 102),
        ]
        .into_iter()
        .enumerate()
        {
            time.set(START + clock);
            let account = user(&store, "somebody");
            let asks = n % 2 == 0;
            if asks {
                store.ask_deletion(&account).unwrap().unwrap();
            } else {
                let pwhash = format!("password {n}");
                assert!(store.cancel_deletion(&account, &pwhash, "code").unwrap());
            }
            let request = |dates: Dates| (dates.delete_requested, dates.request_changed_at);
            let expected = (asks, Some(START + changed_at));
            assert_eq!(request(now()), expected, "{n}");
            // None of the copies of before wins.
            store.merge_dates(&before).unwrap();
            assert_eq!(request(now()), expected, "{n}");
            before.push(now());
        }
    }

    #[test]
    fn a_deletion_is_final_after_the_last_day() {
        // At any hour of the day, there is time until the same moment.
        for asked_at in [START, START + 12_345, START + DAY - 1] {
            let (store, time, _folder) = store();
            time.set(asked_at);
            let uuids = ["early", "late"].map(|name| {
                let uuid = store.insert(name, "password", "code").unwrap();
                let last_day = store.ask_deletion(&user(&store, name)).unwrap();
                assert_eq!(last_day.unwrap().to_string(), "2027-01-07");
                uuid
            });
            let none = Due {
                asked: 0,
                unused: 0,
            };
            time.set(START + 15 * DAY - 1);
            assert_eq!(store.delete_due().unwrap(), none);
            // Who asks again changes nothing.
            let account = user(&store, "late");
            let last_day = store.ask_deletion(&account).unwrap().unwrap();
            assert_eq!(last_day.to_string(), "2027-01-07");
            assert_eq!(dates(&store, "late"), format!("20811 1 {asked_at}"));
            let account = user(&store, "early");
            assert!(store.cancel_deletion(&account, "new", "code").unwrap());

            time.set(START + 15 * DAY);
            assert_eq!(store.delete_due().unwrap(), Due { asked: 1, ..none });
            assert!(store.user("late").unwrap().is_none());
            assert_eq!(store.deleted().unwrap(), uuids[1..]);
            assert_eq!(store.delete_due().unwrap(), none);
            assert!(store.user("early").unwrap().is_some());
        }
    }

    #[test]
    fn an_account_without_use_is_deleted_after_24_months() {
        let (store, time, _folder) = store();
        for name in ["unused", "used", "Admin", "ferrum_land", "admin2"] {
            store.insert(name, "password", "code").unwrap();
        }
        time.set(START + DAY - 1);
        // It asks for it on the last days: only its own date counts.
        store.insert("asks", "password", "code").unwrap();
        time.set(START + 725 * DAY);
        store.ask_deletion(&user(&store, "asks")).unwrap().unwrap();

        let due = |asked, unused| Due { asked, unused };
        time.set(START + 731 * DAY - 1);
        store.insert("new", "password", "code").unwrap();
        store.mark_used(&user(&store, "used")).unwrap();
        assert_eq!(store.delete_due().unwrap(), due(0, 0));
        time.set(START + 731 * DAY);
        assert_eq!(store.delete_due().unwrap(), due(0, 2));
        for (name, stays) in [
            ("unused", false),
            ("admin2", false),
            ("used", true),
            ("asks", true),
            ("new", true),
            // Only the owner gives these names.
            ("admin", true),
            ("ferrum_land", true),
        ] {
            assert_eq!(store.user(name).unwrap().is_some(), stays, "{name}");
        }
        assert_eq!(store.deleted().unwrap().len(), 2);

        time.set(START + 740 * DAY - 1);
        assert_eq!(store.delete_due().unwrap(), due(0, 0));
        // They are like any other when somebody asks for it.
        store.ask_deletion(&user(&store, "admin")).unwrap().unwrap();
        time.set(START + 740 * DAY);
        assert_eq!(store.delete_due().unwrap(), due(1, 0));
        assert!(store.user("asks").unwrap().is_none());
        time.set(START + 754 * DAY);
        assert_eq!(store.delete_due().unwrap(), due(1, 0));
        assert!(store.user("admin").unwrap().is_none());
        assert!(store.user("ferrum_land").unwrap().is_some());
    }

    #[test]
    fn dates_are_merged_in_any_order() {
        let options: Vec<(Option<i64>, bool, Option<i64>)> = vec![
            (None, false, None),
            (Some(20_800), false, None),
            (Some(20_805), true, Some(100)),
            (Some(20_803), false, Some(100)),
            (Some(20_801), true, Some(200)),
            (Some(20_806), false, Some(150)),
        ];
        let (store, _, _folder) = store();
        let uuid = store.insert("somebody", "password", "code").unwrap();
        store.insert("another", "password", "code").unwrap();
        let set = |(last_used, delete_requested, request_changed_at): (_, bool, _)| {
            let changed = store.db().execute(
                "UPDATE users SET last_used = ?1, delete_requested = ?2, request_changed_at = ?3
                    WHERE username = 'somebody'",
                params![last_used, delete_requested, request_changed_at],
            );
            assert_eq!(changed.unwrap(), 1);
        };
        let line = |(last_used, delete_requested, request_changed_at)| Dates {
            uuid,
            last_used,
            delete_requested,
            request_changed_at,
        };
        let unknown = Dates {
            uuid: Uuid::nil(),
            ..line(options[4])
        };
        for one in &options {
            for two in &options {
                // The newest of each. With the same second, the cancellation.
                let request = |(_, asked, at): (_, bool, Option<i64>)| (at, !asked);
                let (at, kept) = request(*one).max(request(*two));
                let expected = line((one.0.max(two.0), !kept, at)).to_string();
                for (here, there) in [(one, two), (two, one)] {
                    set(*here);
                    for _ in 0..2 {
                        let lines = [unknown.clone(), line(*there)];
                        store.merge_dates(&lines).unwrap();
                        assert_eq!(dates(&store, "somebody"), expected[37..]);
                    }
                    set((None, false, None));
                    let mut lines = [line(*here), line(*there), line(*here)];
                    store.merge_dates(&lines).unwrap();
                    assert_eq!(dates(&store, "somebody"), expected[37..]);
                    lines.reverse();
                    store.merge_dates(&lines).unwrap();
                    assert_eq!(dates(&store, "somebody"), expected[37..]);
                }
            }
        }
        assert_eq!(dates(&store, "another"), "20811 0 -");
        assert_eq!(store.dates().unwrap().len(), 2);
    }

    #[test]
    fn a_start_cleans_what_a_dead_process_left() {
        let (store, time, folder) = store();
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
        let store = Store::create(left.path(), time.clock()).unwrap();
        assert!(!is_there());
        assert!(store.user("somebody").unwrap().is_none());
    }

    /// With many accounts SQLite moves them between pages, and an old copy
    /// could stay in the space that is left.
    #[test]
    fn nothing_stays_of_who_is_gone() {
        let (folder, time) = (tempfile::tempdir().unwrap(), Time::new());
        let name = |n: usize| format!("Player-{n:03}-");
        // As long as the real ones.
        let hash = |kind: &str, n: usize| format!("{kind}-{n:03}-{}", "x".repeat(86));
        // In an old database, because the new columns move the accounts too.
        let db = old_database(folder.path(), &[]);
        for n in 0..300 {
            old_insert(&db, &name(n), &hash("password", n), &hash("code", n));
        }
        drop(db);
        let store = Store::create(folder.path(), time.clock()).unwrap();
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
            let user = user(&store, &name(n));
            match count % 3 {
                0 => {
                    if count % 2 == 0 {
                        store.ask_deletion(&user).unwrap().unwrap();
                        assert!(store.cancel_deletion(&user, "new", "new").unwrap());
                    } else {
                        assert!(store.set_hashes(&user, "new", "new").unwrap());
                    }
                },
                1 => store.rename(&name(n), &format!("other-{n}")).unwrap(),
                _ => match count % 4 {
                    0 => assert!(store.delete(&user).unwrap()),
                    1 => {
                        // As if nobody had used it for long.
                        let sql = "UPDATE users SET last_used = 0 WHERE uuid = ?1";
                        store.db().execute(sql, [user.uuid.to_string()]).unwrap();
                    },
                    _ => {
                        store.ask_deletion(&user).unwrap().unwrap();
                    },
                },
            }
        }
        time.set(START + 15 * DAY);
        let due = store.delete_due().unwrap();
        assert!(due.asked > 20 && due.unused > 10, "{due:?}");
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
