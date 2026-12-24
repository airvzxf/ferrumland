//! Deletes the characters of deleted accounts, while the server is stopped.
//!
//! The account service only keeps a list of the accounts that it deleted: the
//! characters are here, in the database of the game.

use super::{character, embedded, error::PersistenceError};
use common::{character::CharacterId, uuid::Uuid};
use itertools::Itertools;
use rusqlite::{Connection, ErrorCode, OpenFlags, Transaction};
use std::{
    fmt,
    path::{Path, PathBuf},
    time::Duration,
};

/// Why nothing was deleted, for any account.
#[derive(Debug)]
pub enum Refusal {
    NoDatabase(PathBuf),
    ServerRunning,
    OtherVersion,
    Database(rusqlite::Error),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDatabase(path) => write!(f, "there is no database in {}", path.display()),
            Self::ServerRunning => {
                write!(f, "the server is running, because its database is in use")
            },
            Self::OtherVersion => write!(
                f,
                "the database is not the one of this version: the server has to start once with \
                 this version first"
            ),
            Self::Database(error) => write!(f, "cannot use the database: {error}"),
        }
    }
}

impl From<rusqlite::Error> for Refusal {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Self::ServerRunning,
            _ => Self::Database(error),
        }
    }
}

/// Deletes every character of these accounts, for ever.
///
/// `report` gets each account as soon as it is done, with the number of
/// characters that it had, or with the reason why it keeps all of them.
pub fn delete_characters(
    db_dir: &Path,
    accounts: &[Uuid],
    mut report: impl FnMut(Uuid, Result<usize, PersistenceError>),
) -> Result<(), Refusal> {
    let mut connection = open_alone(db_dir)?;
    check_version(&mut connection)?;

    // What `establish_connection` sets and `delete_character` needs.
    rusqlite::vtab::array::load_module(&connection)?;
    connection.pragma_update(None, "foreign_keys", "ON")?;

    // Writes zeros over what it deletes.
    connection.pragma_update(None, "secure_delete", "ON")?;
    // In this locking mode, a commit leaves the journal in the folder, with a copy
    // of what was deleted, until the connection closes. This empties it each
    // time, in case the program is killed before that.
    connection.pragma_update(None, "journal_size_limit", 0)?;

    for &account in accounts.iter().unique() {
        report(account, delete_characters_of(account, &mut connection));
    }
    Ok(())
}

/// Opens the database for this process alone, until the connection closes.
///
/// `establish_connection` puts back the journal mode when the server starts.
fn open_alone(db_dir: &Path) -> Result<Connection, Refusal> {
    let path = db_dir.join("db.sqlite");
    if !path.is_file() {
        return Err(Refusal::NoDatabase(path));
    }

    // Without the flag that creates the file.
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    connection.busy_timeout(Duration::from_millis(250))?;

    // SQLite refuses to leave WAL while another connection is open, and the server
    // keeps its own open for its whole life.
    connection.pragma_update(None, "locking_mode", "EXCLUSIVE")?;
    let journal_mode: String =
        connection.pragma_update_and_check(None, "journal_mode", "DELETE", |row| row.get(0))?;
    if !journal_mode.eq_ignore_ascii_case("delete") {
        return Err(Refusal::ServerRunning);
    }
    // If it was not in WAL, nothing is locked yet. The lock stays after the
    // transaction, because of the locking mode.
    connection.execute_batch("BEGIN EXCLUSIVE; COMMIT")?;

    Ok(connection)
}

/// `delete_character` only knows the tables of this version.
fn check_version(connection: &mut Connection) -> Result<(), Refusal> {
    let runner = embedded::migrations::runner();
    let newest = runner.get_migrations().iter().map(|m| m.version()).max();
    // It is also an error if no server has ever made the tables.
    let applied = runner
        .get_last_applied_migration(connection)
        .ok()
        .flatten()
        .map(|m| m.version());

    if applied == newest {
        Ok(())
    } else {
        Err(Refusal::OtherVersion)
    }
}

/// All the characters of the account or, if one fails, none.
fn delete_characters_of(
    account: Uuid,
    connection: &mut Connection,
) -> Result<usize, PersistenceError> {
    let account = account.to_string();
    // Dropping it without a commit undoes everything.
    let mut transaction = connection.transaction()?;

    let characters = character_ids(&account, &transaction)?;
    for id in &characters {
        character::delete_character(&account, *id, &mut transaction)?;
    }
    // `delete_character` says nothing when it ignores a request.
    if !character_ids(&account, &transaction)?.is_empty() {
        return Err(PersistenceError::OtherError(
            "some characters are still there".to_owned(),
        ));
    }

    transaction.commit()?;
    Ok(characters.len())
}

fn character_ids(
    account: &str,
    transaction: &Transaction,
) -> Result<Vec<CharacterId>, PersistenceError> {
    let ids = transaction
        .prepare_cached("SELECT character_id FROM character WHERE player_uuid = ?1")?
        .query_map([account], |row| row.get(0).map(CharacterId))?
        .collect::<Result<_, _>>()?;
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::{
        ConnectionMode, DatabaseSettings, PersistedComponents, SqlLogMode, VelorenConnection,
        establish_connection, run_migrations,
    };
    use common::comp::{
        ActiveAbilities, BASE_ABILITY_LIMIT, Body, Content, Inventory, Item, Pet, SkillSet, Stats,
        humanoid, quadruped_small,
    };
    use rusqlite::types::Value;
    use std::fs;
    use tempfile::TempDir;

    /// The tables that `delete_character` changes.
    const TABLES: [&str; 6] = [
        "ability_set",
        "body",
        "character",
        "item",
        "pet",
        "skill_group",
    ];

    const GONE: Uuid = Uuid::from_u128(1);
    const STAYS: Uuid = Uuid::from_u128(2);

    /// A folder with the database of a server, open as the server does.
    fn server() -> (TempDir, VelorenConnection) {
        let folder = tempfile::tempdir().unwrap();
        let settings = DatabaseSettings {
            db_dir: folder.path().to_owned(),
            sql_log_mode: SqlLogMode::Disabled,
        };
        run_migrations(&settings);
        let connection = establish_connection(&settings, ConnectionMode::ReadWrite);
        (folder, connection)
    }

    fn create(server: &mut VelorenConnection, account: Uuid, name: &str, pets: usize) {
        let body = Body::Humanoid(humanoid::Body::random());
        let mut inventory = Inventory::with_empty();
        inventory
            .push(Item::new_from_asset_expect("common.items.food.cheese"))
            .unwrap();
        let abilities = ActiveAbilities::default_limited(BASE_ABILITY_LIMIT);

        let mut transaction = server.connection.transaction().unwrap();
        let (id, _) = character::create_character(
            &account.to_string(),
            name,
            PersistedComponents {
                body,
                hardcore: None,
                stats: Stats::new(Content::Plain(name.to_owned()), body),
                skill_set: SkillSet::default(),
                inventory: inventory.clone(),
                waypoint: None,
                pets: Vec::new(),
                active_abilities: abilities.clone(),
                map_marker: None,
            },
            &mut transaction,
        )
        .unwrap();

        // Pets are only saved after the character exists.
        let pet = Body::QuadrupedSmall(quadruped_small::Body::random());
        let pets = (0..pets)
            .map(|_| (Pet::default(), pet, Stats::empty(pet)))
            .collect();
        character::update(
            id,
            SkillSet::default(),
            inventory,
            pets,
            None,
            abilities,
            None,
            &mut transaction,
        )
        .unwrap();
        transaction.commit().unwrap();
    }

    /// Takes out what hangs from the last character, so that deleting it fails.
    fn damage_last_character(server: &VelorenConnection) {
        server
            .execute_batch(
                "PRAGMA foreign_keys = OFF;
                DELETE FROM item WHERE parent_container_item_id =
                    (SELECT MAX(character_id) FROM character);",
            )
            .unwrap();
    }

    /// Every row of the tables, to compare them.
    fn rows(connection: &Connection) -> Vec<(&'static str, Vec<Vec<Value>>)> {
        TABLES
            .iter()
            .map(|table| {
                let mut query = connection
                    .prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))
                    .unwrap();
                let columns = query.column_count();
                let rows = query
                    .query_map([], |row| (0..columns).map(|i| row.get(i)).collect())
                    .unwrap()
                    .collect::<Result<_, _>>()
                    .unwrap();
                (*table, rows)
            })
            .collect()
    }

    fn rows_in(folder: &TempDir) -> Vec<(&'static str, Vec<Vec<Value>>)> {
        rows(&Connection::open(folder.path().join("db.sqlite")).unwrap())
    }

    /// The accounts that are done, with their characters, and the ones that
    /// failed.
    fn run(folder: &TempDir, accounts: &[Uuid]) -> (Vec<(Uuid, usize)>, Vec<Uuid>) {
        let (mut done, mut failed) = (Vec::new(), Vec::new());
        delete_characters(folder.path(), accounts, |account, result| match result {
            Ok(characters) => done.push((account, characters)),
            Err(_) => failed.push(account),
        })
        .unwrap();
        (done, failed)
    }

    fn refusal(folder: &Path) -> Refusal {
        delete_characters(folder, &[GONE], |account, _| panic!("{account} was tried")).unwrap_err()
    }

    fn is_in_a_file(folder: &TempDir, text: &str) -> bool {
        fs::read_dir(folder.path()).unwrap().any(|entry| {
            fs::read(entry.unwrap().path())
                .unwrap()
                .windows(text.len())
                .any(|bytes| bytes == text.as_bytes())
        })
    }

    #[test]
    fn deletes_everything_of_the_account_and_nothing_else() {
        let (folder, mut server) = server();
        create(&mut server, STAYS, "Stays", 1);
        let before = rows(&server);
        create(&mut server, GONE, "GoneFirst", 1);
        create(&mut server, GONE, "GoneSecond", 0);
        for ((table, before), (_, after)) in before.iter().zip(rows(&server)) {
            assert!(before.len() < after.len(), "nothing new in {table}");
        }
        drop(server);
        assert!(is_in_a_file(&folder, "GoneFirst"));

        assert_eq!(run(&folder, &[GONE]), (vec![(GONE, 2)], vec![]));

        // Before anything else opens the database and cleans its folder.
        for text in ["GoneFirst", "GoneSecond", &GONE.to_string()] {
            assert!(!is_in_a_file(&folder, text), "{text} is still in a file");
        }
        assert!(is_in_a_file(&folder, "Stays"));
        assert_eq!(rows_in(&folder), before);
    }

    // If the program is killed then, what is in the files stays there.
    #[test]
    fn nothing_is_left_when_an_account_is_reported() {
        let (folder, mut server) = server();
        let accounts = [(GONE, "GoneFirst"), (Uuid::from_u128(3), "GoneSecond")];
        for (account, name) in accounts {
            create(&mut server, account, name, 0);
        }
        drop(server);

        let mut names = accounts.iter().map(|(_, name)| name);
        delete_characters(
            folder.path(),
            &accounts.map(|(account, _)| account),
            |_, result| {
                assert_eq!(result.unwrap(), 1);
                let name = names.next().unwrap();
                assert!(!is_in_a_file(&folder, name), "{name} is still in a file");
                let journal = fs::metadata(folder.path().join("db.sqlite-journal")).unwrap();
                assert_eq!(journal.len(), 0);
            },
        )
        .unwrap();
        assert_eq!(names.next(), None);
    }

    #[test]
    fn an_account_without_characters_is_a_success() {
        let (folder, mut server) = server();
        create(&mut server, GONE, "Gone", 0);
        drop(server);

        // The list of the account service cannot clear the same uuid twice.
        let unknown = Uuid::from_u128(3);
        assert_eq!(
            run(&folder, &[unknown, GONE, GONE]),
            (vec![(unknown, 0), (GONE, 1)], vec![])
        );
        assert_eq!(run(&folder, &[GONE]), (vec![(GONE, 0)], vec![]));
    }

    #[test]
    fn an_account_that_fails_does_not_stop_the_next_one() {
        let (folder, mut server) = server();
        create(&mut server, STAYS, "Whole", 1);
        create(&mut server, STAYS, "Damaged", 0);
        damage_last_character(&server);
        let before = rows(&server);
        create(&mut server, GONE, "Gone", 0);
        drop(server);

        assert_eq!(run(&folder, &[STAYS, GONE]), (vec![(GONE, 1)], vec![STAYS]));
        assert_eq!(rows_in(&folder), before);
    }

    #[test]
    fn refuses_while_the_server_is_running() {
        let (folder, mut server) = server();
        create(&mut server, GONE, "Gone", 0);
        let before = rows(&server);

        assert!(matches!(refusal(folder.path()), Refusal::ServerRunning));

        assert_eq!(rows(&server), before);
        let journal_mode: String = server
            .pragma_query_value(None, "journal_mode", |row| row.get(0))
            .unwrap();
        assert_eq!(journal_mode, "wal");
    }

    #[test]
    fn a_server_cannot_start_in_the_middle() {
        let (folder, server) = server();
        drop(server);

        // The second time, the database is not in WAL any more.
        for _ in 0..2 {
            let alone = open_alone(folder.path()).unwrap();
            let server = Connection::open(folder.path().join("db.sqlite")).unwrap();
            server.busy_timeout(Duration::ZERO).unwrap();
            let error = server
                .pragma_update(None, "journal_mode", "WAL")
                .unwrap_err();
            assert_eq!(error.sqlite_error_code(), Some(ErrorCode::DatabaseBusy));
            drop(alone);
        }
    }

    #[test]
    fn refuses_without_a_database_and_creates_nothing() {
        let folder = tempfile::tempdir().unwrap();
        for db_dir in [folder.path(), &folder.path().join("saves")] {
            assert!(matches!(refusal(db_dir), Refusal::NoDatabase(_)));
        }
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
    }

    #[test]
    fn refuses_the_tables_of_another_version() {
        let (folder, mut server) = server();
        create(&mut server, GONE, "Gone", 0);
        server
            .execute_batch(
                "DELETE FROM refinery_schema_history WHERE version =
                    (SELECT MAX(version) FROM refinery_schema_history)",
            )
            .unwrap();
        let before = rows(&server);
        drop(server);

        assert!(matches!(refusal(folder.path()), Refusal::OtherVersion));
        assert_eq!(rows_in(&folder), before);
    }
}
