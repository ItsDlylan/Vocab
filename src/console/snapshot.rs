use laravel::console::{Console, command};

use crate::services::snapshot;

/// Fetch the database file from storage, replacing the local one.
#[command("snapshot:restore")]
pub async fn restore(console: &mut Console) -> laravel::Result<()> {
    match snapshot::restore(&snapshot::database_file()).await? {
        true => console.success("Restored the database from storage."),
        false => console.info("Nothing is stored yet, so this starts with an empty database."),
    }

    Ok(())
}

/// Copy the local database file to storage, replacing the stored one.
#[command("snapshot:save")]
pub async fn save(console: &mut Console) -> laravel::Result<()> {
    snapshot::save().await?;
    console.success("Saved the database to storage.");

    Ok(())
}
