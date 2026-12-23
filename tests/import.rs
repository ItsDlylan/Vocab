use app::models::{Review, Term, User};
use laravel::config::database::ConnectionConfig;
use laravel::db;
use laravel::testing::prelude::*;

const OLD: &str = include_str!("fixtures/php-version.sql");

/// The key that the old database holds as a hash.
const KEY: &str = "3|secret";

/// Runs the SQL in a new file, outside the test's transaction so the command can read it.
async fn old_file(app: &Application, name: &str, sql: &'static str) -> laravel::Result<std::path::PathBuf> {
    let file = std::env::temp_dir().join(format!("vocab-{name}-{}.sqlite", std::process::id()));
    remove(&file);
    let database = app.resolve::<db::DatabaseManager>().await;
    let config = ConnectionConfig::new(format!("sqlite://{}?mode=rwc", file.display()));
    database
        .connect(config)?
        .outside_transaction()
        .query(sql)
        .unprepared()
        .await?;

    Ok(file)
}

fn remove(file: &std::path::Path) {
    for suffix in ["", "-shm", "-wal"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", file.display()));
    }
}

#[laravel::test]
async fn progress_from_the_php_version_is_copied_once(app: Application) -> laravel::Result<()> {
    let file = old_file(&app, "php", OLD).await?;
    let import = format!("vocab:import {}", file.display());

    app.command(&import)
        .await
        .assert_successful()
        .assert_error_output_contains("Imported 1 words, 1 reviews and 140 points.");
    app.command(&import).await.assert_failed();

    let user = User::query().first_or_fail().await?;
    assert_eq!((user.points, user.password.0.starts_with("$2y$")), (140, true));
    let term = user.terms().first_or_fail().await?;
    assert_eq!(
        (term.level, term.held_days, term.situation(1)),
        (Some(4), 7, Some("Two"))
    );
    assert_eq!(term.due_at, Some("2026-12-20T10:00:00Z".parse()?));
    assert_eq!(term.created_at, "2026-12-01T09:00:00Z".parse()?);
    assert_eq!(term.reviews().filter(Review::gap_minutes.eq(10080)).count().await?, 1);
    assert_eq!(Term::query().count().await?, 1);
    app.get("/api/study").token(KEY).await.assert_ok();
    remove(&file);

    Ok(())
}

#[laravel::test]
async fn progress_can_move_between_two_copies(app: Application) -> laravel::Result<()> {
    let file = old_file(&app, "copy", include_str!("fixtures/rust-version.sql")).await?;
    app.command(&format!("vocab:import {}", file.display()))
        .await
        .assert_successful();

    let user = User::query().first_or_fail().await?;
    assert_eq!((user.points, user.terms().first_or_fail().await?.level), (60, Some(3)));
    assert_eq!(user.topics().first_or_fail().await?.goal.as_deref(), Some("Good water"));
    app.get("/api/study").token(KEY).await.assert_ok();
    remove(&file);

    Ok(())
}
