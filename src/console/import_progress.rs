use std::collections::HashMap;
use std::path::{Path, PathBuf};

use laravel::config::database::ConnectionConfig;
use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::db::{self, DatabaseManager};
use laravel::model::create;
use laravel::time::Timestamp;

use crate::models::{ApiKey, Review, Suggestion, Term, TermUse, Topic, Trial, User, WordRequest};

const SOURCE: &str = "import";

#[derive(db::FromRow)]
struct OldKey {
    name: String,
    hash: String,
    ability: String,
    last_used_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

struct Old {
    users: Vec<User>,
    keys: Vec<OldKey>,
    topics: Vec<Topic>,
    terms: Vec<Term>,
    uses: Vec<TermUse>,
    reviews: Vec<Review>,
    trials: Vec<Trial>,
    suggestions: Vec<Suggestion>,
    requests: Vec<WordRequest>,
}

/// Copy the account, words and progress from another copy's SQLite file, or from the earlier PHP version's.
#[command("vocab:import")]
pub async fn import_progress(
    /// The path to the SQLite file, which is only read.
    path: PathBuf,
    database: Inject<DatabaseManager>,
    console: &mut Console,
) -> laravel::Result<()> {
    if User::query().exists().await? {
        return Err(laravel::Error::msg(
            "This database already has an account. Import into an empty one.",
        ));
    }

    let copy = copy_of(&path, &database).await?;
    database.add_connection(SOURCE, ConnectionConfig::new(format!("sqlite://{}", copy.display())));
    let old = db::using_connection(SOURCE, async {
        // Databases from before generated images lack this column.
        let images = db::query!("SELECT COUNT(*) FROM pragma_table_info('terms') WHERE name = 'image'").scalar::<i64>();
        if images.await? == Some(0) {
            db::query!("ALTER TABLE terms ADD COLUMN image TEXT")
                .statement()
                .await?;
        }
        read().await
    })
    .await;
    database.remove_connection(SOURCE);
    std::fs::remove_file(&copy)?;
    let old = old?;
    let [account] = old.users.as_slice() else {
        return Err(laravel::Error::msg(format!(
            "Expected one account in the old database and found {}.",
            old.users.len()
        )));
    };

    db::transaction(async |_| write(&old, account).await).await?;

    console.success(format!(
        "Imported {} words, {} reviews and {} points.",
        old.terms.len(),
        old.reviews.len(),
        account.points
    ));

    Ok(())
}

/// The original stays untouched, even if it is open in a running server.
async fn copy_of(path: &Path, database: &DatabaseManager) -> laravel::Result<PathBuf> {
    let original = database.connect(ConnectionConfig::new(format!(
        "sqlite://{}?mode=ro",
        path.canonicalize()?.display()
    )))?;
    let copy = std::env::temp_dir().join(format!("vocab-import-{}.sqlite", laravel::str::random(12)));
    let target = copy.display().to_string();
    db::query!(original.outside_transaction(), "VACUUM INTO {target}")
        .statement()
        .await?;

    Ok(copy)
}

async fn read() -> laravel::Result<Old> {
    let php = db::query!("SELECT COUNT(*) FROM sqlite_master WHERE name = 'personal_access_tokens'")
        .scalar::<i64>()
        .await?
        > Some(0);
    let keys = if php {
        db::query!(
            "SELECT name, token AS hash, abilities AS ability, last_used_at, created_at, updated_at
             FROM personal_access_tokens ORDER BY id"
        )
    } else {
        db::query!("SELECT name, hash, ability, last_used_at, created_at, updated_at FROM api_keys ORDER BY id")
    };
    let keys = keys.select_as::<OldKey>().await?;

    // Copies from before topics could be described don't have the table.
    let described = db::query!("SELECT COUNT(*) FROM sqlite_master WHERE name = 'topics'")
        .scalar::<i64>()
        .await?
        > Some(0);

    Ok(Old {
        topics: if described {
            Topic::query().order_by(Topic::id).get().await?
        } else {
            Vec::new()
        },
        users: User::query().order_by(User::id).get().await?,
        keys,
        terms: Term::query().order_by(Term::id).get().await?,
        uses: TermUse::query().order_by(TermUse::id).get().await?,
        reviews: Review::query().order_by(Review::id).get().await?,
        trials: Trial::query().order_by(Trial::id).get().await?,
        suggestions: Suggestion::query().order_by(Suggestion::id).get().await?,
        requests: WordRequest::query().order_by(WordRequest::id).get().await?,
    })
}

async fn write(old: &Old, account: &User) -> laravel::Result<()> {
    /// Copies a row with its original times.
    macro_rules! copy {
        ($model:ident, $row:expr $(, $field:ident: $value:expr)*) => {
            create!($model { $($field: $value,)* created_at: $row.created_at, updated_at: $row.updated_at, ..$row.replicate() }).await?
        };
    }

    // The webhook is encrypted with this copy's APP_KEY, which another copy can't read.
    let user = copy!(User, account, grok_webhook_url: None::<String>, grok_webhook_key: None::<String>);
    for key in &old.keys {
        let ability = if key.ability.contains(ApiKey::MENUBAR) {
            ApiKey::MENUBAR
        } else {
            ApiKey::GROK
        };
        create!(ApiKey {
            user_id: user.id,
            name: &key.name,
            ability,
            hash: &key.hash,
            last_used_at: key.last_used_at,
            created_at: key.created_at,
            updated_at: key.updated_at,
        })
        .await?;
    }
    for request in &old.requests {
        copy!(WordRequest, request, user_id: user.id);
    }

    for topic in &old.topics {
        copy!(Topic, topic, user_id: user.id);
    }

    let mut ids = HashMap::new();
    for term in &old.terms {
        ids.insert(term.id, copy!(Term, term, user_id: user.id).id);
    }
    for row in &old.uses {
        copy!(TermUse, row, term_id: ids[&row.term_id]);
    }
    for row in &old.reviews {
        copy!(Review, row, term_id: ids[&row.term_id]);
    }
    for row in &old.trials {
        copy!(Trial, row, term_id: ids[&row.term_id]);
    }
    for row in &old.suggestions {
        copy!(Suggestion, row, term_id: ids[&row.term_id]);
    }

    Ok(())
}
