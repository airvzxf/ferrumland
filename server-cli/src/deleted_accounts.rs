//! The command that deletes the characters of deleted accounts.

use common::uuid::Uuid;
use server::persistence::deleted_accounts;
use std::path::Path;

/// Returns the exit code, which is 0 only if every account is done.
///
/// Standard output is for the program that takes the accounts out of its list,
/// so it only has the uuids of the ones that are done. The rest goes to
/// standard error.
pub fn delete_characters(db_dir: &Path, accounts: &[Uuid]) -> i32 {
    let (mut deleted, mut failed) = (0, 0);
    let result =
        deleted_accounts::delete_characters(db_dir, accounts, |account, result| match result {
            Ok(characters) => {
                deleted += characters;
                println!("{account}");
            },
            Err(error) => {
                failed += 1;
                eprintln!("{account} keeps its characters: {error}");
            },
        });

    match result {
        Ok(()) => eprintln!("Deleted characters: {deleted}. Accounts that failed: {failed}."),
        Err(refusal) => {
            eprintln!("Nothing was deleted: {refusal}.");
            return 1;
        },
    }
    i32::from(failed > 0)
}

#[cfg(test)]
mod tests {
    use crate::cli::{ArgvApp, ArgvCommand};
    use clap::{Parser, error::ErrorKind};

    const ACCOUNT: &str = "00000000-0000-0000-0000-00000000000a";

    fn parse(accounts: &[&str]) -> Result<Vec<String>, ErrorKind> {
        let args = ["veloren-server-cli", "delete-characters"];
        match ArgvApp::try_parse_from(args.iter().chain(accounts)) {
            Ok(ArgvApp {
                command: Some(ArgvCommand::DeleteCharacters { accounts }),
                ..
            }) => Ok(accounts.iter().map(ToString::to_string).collect()),
            Ok(_) => panic!("it is another command"),
            Err(error) => Err(error.kind()),
        }
    }

    #[test]
    fn takes_only_uuids_and_at_least_one() {
        assert_eq!(parse(&[ACCOUNT, ACCOUNT]).unwrap(), [ACCOUNT, ACCOUNT]);
        assert_eq!(parse(&[]), Err(ErrorKind::MissingRequiredArgument));
        assert_eq!(
            parse(&[ACCOUNT, "somebody"]),
            Err(ErrorKind::ValueValidation)
        );
    }
}
