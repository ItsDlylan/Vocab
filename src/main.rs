use std::process::ExitCode;

// mimalloc handles a server's many small, short-lived allocations across threads faster than the system allocator...
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    let setting = |name| std::env::var(name).unwrap_or_default();
    let serving = std::env::args().nth(1).is_none_or(|command| command == "serve");
    if serving
        && setting("VOCAB_SNAPSHOT") == "true"
        && let Err(error) = app::services::snapshot::prepare(&setting("DATABASE_URL"))
    {
        eprintln!("The stored database could not be loaded: {error}");
        return ExitCode::FAILURE;
    }

    app::configure().run()
}
