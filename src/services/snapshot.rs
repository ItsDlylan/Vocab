//! Keeps the SQLite file safe on servers that lose their disk whenever they sleep or restart.
//!
//! The file is copied to storage after each change, and `prepare` fetches it before the server starts.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use laravel::config::database::ConnectionConfig;
use laravel::db::{self, DatabaseManager};
use laravel::prelude::*;
use laravel::storage::{self, NotFound};

use crate::config::vocab::vocab;

const FILE: &str = "vocab.sqlite";
const MAX_BYTES: u64 = 512 * 1024 * 1024;

/// One extra copy per day is kept this long, in case a bad change gets saved.
const DAILY_COPIES: i64 = 30;

static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The stored copy that the open database is based on.
static VERSION: Mutex<Option<String>> = Mutex::new(None);

/// A change that has not reached storage yet.
static BEHIND: AtomicBool = AtomicBool::new(false);

static RELOADS: AtomicU64 = AtomicU64::new(0);

pub async fn turn() -> tokio::sync::MutexGuard<'static, ()> {
    TURN.lock().await
}

pub fn is_behind() -> bool {
    BEHIND.load(Ordering::Relaxed)
}

/// Fetches the stored file and brings its tables up to date, as separate runs of this program.
/// Runs before the server starts, so a failure here stops it from starting empty.
pub fn prepare(database_url: &str) -> std::io::Result<()> {
    for arguments in [&["snapshot:restore"][..], &["migrate", "--force"]] {
        let status = Command::new(std::env::current_exe()?)
            .args(arguments)
            .env("DATABASE_URL", database_url)
            .status()?;
        if !status.success() {
            return Err(std::io::Error::other(format!("`{}` failed", arguments.join(" "))));
        }
    }

    Ok(())
}

/// Copies the stored file to the database's path, unless nothing has been stored yet.
pub async fn restore(file: &Path) -> laravel::Result<bool> {
    let Some(version) = stored_version().await? else {
        return Ok(false);
    };
    let bytes = storage::get_with_limit(FILE, MAX_BYTES).await?;
    std::fs::write(file, &bytes)?;
    std::fs::write(version_file(file), version)?;

    Ok(true)
}

/// Loads newer data if another copy of the server saved some, such as the old one during a deploy.
pub async fn catch_up() -> laravel::Result<()> {
    let file = database_file();
    if VERSION.lock().unwrap().is_none() {
        *VERSION.lock().unwrap() = std::fs::read_to_string(version_file(&file)).ok();
    }
    let stored = stored_version().await?;
    if stored.is_none() || stored == *VERSION.lock().unwrap() {
        return Ok(());
    }

    tracing::warn!("The stored database is newer, so it is loaded again");
    let fresh = file.with_extension(format!("{}.sqlite", RELOADS.fetch_add(1, Ordering::Relaxed)));
    let url = format!("sqlite://{}?mode=rwc&journal_mode=wal", fresh.display());
    let prepared = url.clone();
    tokio::task::spawn_blocking(move || prepare(&prepared)).await??;
    let database = laravel::container::resolve::<DatabaseManager>().await?;
    database.add_connection("sqlite", ConnectionConfig::new(url));
    *VERSION.lock().unwrap() = std::fs::read_to_string(version_file(&fresh)).ok();
    BEHIND.store(false, Ordering::Relaxed);

    Ok(())
}

/// Copies the database to storage. If that fails, the next request tries again.
pub async fn save() -> laravel::Result<()> {
    BEHIND.store(true, Ordering::Relaxed);
    let copy = std::env::temp_dir().join(format!("vocab-{}.sqlite", laravel::str::random(12)));
    let path = copy.display().to_string();
    // A plain copy of the file could miss changes that are still in the write-ahead log.
    db::query!("VACUUM INTO {path}").statement().await?;
    let bytes = std::fs::read(&copy);
    std::fs::remove_file(&copy)?;
    let bytes = bytes?;

    storage::put(FILE, &bytes[..]).await?;
    *VERSION.lock().unwrap() = stored_version().await?;
    BEHIND.store(false, Ordering::Relaxed);

    let today = laravel::now().timestamp();
    storage::put(&daily(&today.to_string()), &bytes[..]).await?;
    storage::delete(&daily(&today.minus(DAILY_COPIES.days()).to_string())).await?;

    Ok(())
}

pub fn database_file() -> PathBuf {
    let url = vocab().database_url;
    let path = url
        .trim_start_matches("sqlite://")
        .split('?')
        .next()
        .unwrap_or_default();

    PathBuf::from(path)
}

async fn stored_version() -> laravel::Result<Option<String>> {
    match storage::metadata(FILE).await {
        Ok(metadata) => Ok(Some(format!("{:?} {}", metadata.last_modified, metadata.size))),
        Err(error) if error.is::<NotFound>() => Ok(None),
        Err(error) => Err(error),
    }
}

fn version_file(file: &Path) -> PathBuf {
    file.with_extension("version")
}

fn daily(time: &str) -> String {
    format!("daily/{}.sqlite", &time[..10])
}
