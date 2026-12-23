use laravel::config::filesystems::{Filesystems, LaravelCloudDisk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    // Set FILESYSTEM_DISK=bucket to use it.
    if let Some(name) = env.get::<String>("VOCAB_BUCKET") {
        let setting = |name| env.get::<String>(name).unwrap_or_default();
        filesystems.add_disk(
            "bucket",
            LaravelCloudDisk::new(
                name,
                setting("VOCAB_BUCKET_ENDPOINT"),
                setting("VOCAB_BUCKET_KEY"),
                setting("VOCAB_BUCKET_SECRET"),
            ),
        );
    }

    filesystems
}
