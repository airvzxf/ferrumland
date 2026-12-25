//! The command line of the account service.

use clap::{Args, Parser};
use ferrumland_accounts::{
    dates::Dates,
    limits::Limits,
    service::{Service, owner},
    store::Store,
    web,
};
use std::{
    error::Error,
    fs,
    future::Future,
    io::{self, IsTerminal},
    net::SocketAddr,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::Arc,
    time::{Instant, SystemTime},
};
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

/// The accounts of the players of Ferrumland.
///
/// The commands other than `serve` are for the owner. They work on the same
/// data while the service runs.
#[derive(Parser)]
#[command(version)]
enum Command {
    /// Answers the game, and shows the page to create and manage accounts
    Serve {
        /// Where to listen. A proxy on the same machine has to add HTTPS
        #[arg(long, default_value = "127.0.0.1:19253")]
        listen: SocketAddr,
        #[command(flatten)]
        data: Data,
        /// Words that names cannot have, in the format of the game: a RON file
        /// with a list of strings
        #[arg(long)]
        banned_words: Option<PathBuf>,
    },
    /// Changes the name of an account, for example an offensive one
    Rename {
        name: String,
        new_name: String,
        #[command(flatten)]
        data: Data,
    },
    /// Deletes an account at once, without the days that the page gives to
    /// cancel it
    Delete {
        name: String,
        #[command(flatten)]
        data: Data,
    },
    /// Deletes the accounts whose players asked for it 14 days ago, and the
    /// ones that nobody used in 24 months
    DeleteDue {
        #[command(flatten)]
        data: Data,
    },
    /// Prints a line for each account: its uuid, the last day that it was used,
    /// 1 if it waits to be deleted, and when that was asked for or cancelled
    Dates {
        /// Reads those lines, and gives to each account the newest dates
        #[arg(long)]
        merge: bool,
        #[command(flatten)]
        data: Data,
    },
    /// Prints the uuids of the deleted accounts whose characters may still be
    /// in the game
    Deleted {
        /// Removes these from the list, after deleting their characters
        #[arg(long, value_name = "UUID", num_args = 1..)]
        clear: Vec<Uuid>,
        /// Puts these in the list, and deletes their accounts if a restored
        /// backup brought them back
        #[arg(long, value_name = "UUID", num_args = 1.., conflicts_with = "clear")]
        add: Vec<Uuid>,
        #[command(flatten)]
        data: Data,
    },
}

#[derive(Args)]
struct Data {
    /// The folder with the database
    #[arg(long = "data", value_name = "DIR")]
    folder: PathBuf,
}

impl Data {
    fn open(&self) -> Result<Store, Box<dyn Error>> {
        Store::open(&self.folder, Box::new(SystemTime::now))
            .map_err(|error| format!("cannot open the data in {:?}: {error}", self.folder).into())
    }
}

fn main() -> ExitCode {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    // To stderr: what the commands print is for other programs too.
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(io::stderr)
        .with_ansi(io::stderr().is_terminal())
        .init();

    match run(Command::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        },
    }
}

fn run(command: Command) -> Result<(), Box<dyn Error>> {
    match command {
        Command::Serve {
            listen,
            data,
            banned_words,
        } => serve(listen, &data.folder, banned_words.as_deref())?,
        Command::Rename {
            name,
            new_name,
            data,
        } => owner::rename(&data.open()?, &name, &new_name)?,
        Command::Delete { name, data } => owner::delete(&data.open()?, &name)?,
        Command::DeleteDue { data } => owner::delete_due(&data.open()?)?,
        Command::Dates { merge: false, data } => {
            for dates in data.open()?.dates()? {
                println!("{dates}");
            }
        },
        Command::Dates { merge: true, data } => {
            // All of them, before anything changes.
            let dates = read_dates(&io::read_to_string(io::stdin())?)?;
            data.open()?.merge_dates(&dates)?;
        },
        Command::Deleted { clear, add, data } => {
            let store = data.open()?;
            if !add.is_empty() {
                store.delete_again(&add)?;
            } else if clear.is_empty() {
                for uuid in store.deleted()? {
                    println!("{uuid}");
                }
            } else if let Err(uuid) = store.clear_deleted(&clear)? {
                return Err(format!("{uuid} is not in the list. Nothing was removed.").into());
            }
        },
    }
    Ok(())
}

#[tokio::main]
async fn serve(
    listen: SocketAddr,
    folder: &Path,
    banned_words: Option<&Path>,
) -> Result<(), Box<dyn Error>> {
    let banned_words = match banned_words {
        Some(path) => read_words(path)
            .map_err(|error| format!("cannot read the banned words in {path:?}: {error}"))?,
        None => Vec::new(),
    };
    let store = Store::create(folder, Box::new(SystemTime::now))
        .map_err(|error| format!("cannot open the data in {folder:?}: {error}"))?;
    let clock = Box::new(Instant::now);
    let service = Arc::new(Service::new(store, banned_words, Limits::default(), clock));

    let stop = stop_signal()?;
    let listener = TcpListener::bind(listen)
        .await
        .map_err(|error| format!("cannot listen on {listen}: {error}"))?;
    info!("listening on {}", listener.local_addr()?);
    web::serve(listener, service, stop).await?;
    info!("closed");
    Ok(())
}

fn read_dates(lines: &str) -> Result<Vec<Dates>, String> {
    let read = |(n, line): (usize, &str)| {
        let error = |()| format!("line {} is not valid. Nothing was changed.", n + 1);
        line.parse().map_err(error)
    };
    lines.lines().enumerate().map(read).collect()
}

fn read_words(path: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    Ok(ron::from_str(&fs::read_to_string(path)?)?)
}

/// Ends when somebody asks the service to close.
#[cfg(unix)]
fn stop_signal() -> io::Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{SignalKind, signal};
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = terminate.recv() => (),
            _ = interrupt.recv() => (),
        }
    })
}

#[cfg(not(unix))]
fn stop_signal() -> io::Result<impl Future<Output = ()>> {
    Ok(async {
        let _ = tokio::signal::ctrl_c().await;
    })
}
