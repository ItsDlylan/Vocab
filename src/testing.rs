use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests. They use SQLite in memory, not the `.env` file's database,
/// unless the shell sets `DB_CONNECTION` and `DATABASE_URL`.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    let shell = |name, fallback: &str| std::env::var(name).unwrap_or_else(|_| fallback.to_owned());

    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .with_env("DB_CONNECTION", shell("DB_CONNECTION", "sqlite"))
        .with_env("DATABASE_URL", shell("DATABASE_URL", "sqlite::memory:"))
        .refresh_database()
}
