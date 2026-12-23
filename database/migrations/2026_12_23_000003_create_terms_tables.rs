use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("terms", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("term").length(120);
            table.string("key").length(120); // Lowercased term, to catch duplicates.
            table.string("topic").length(120).nullable();
            table.string("category").length(120).nullable();
            table.text("definition");
            table.text("effect").nullable(); // What the word gets a model to do differently.
            table.text("weak_prompt").nullable();
            table.text("prompt");
            table.json("situations").nullable(); // Problems the word solves. The second is held back for the 14-day test.
            table.json("accept").nullable(); // Other ways to say it that count as right.
            table.json("also").nullable(); // Different words that fit the same problems.
            table.boolean("common").default(false); // An everyday word, so finding it in a prompt proves nothing.
            table.text("picture").nullable(); // An SVG drawing, only ever shown through an <img> tag.
            table.string("picture_note").length(300).nullable();
            table.string("source_title").nullable();
            table.string("source_url").length(2048).nullable();
            table.string("origin").length(20); // starter, deck, grok or import
            table.string("status").length(20); // inbox, active or skipped
            table.big_integer("level").nullable(); // Null until first studied.
            table.big_integer("resume_level").nullable(); // Where to pick up after relearning.
            table.big_integer("held_days").default(0); // Longest gap survived since the last miss.
            table.timestamp("due_at").nullable();
            table.timestamp("introduced_at").nullable();
            table.timestamp("reviewed_at").nullable();
            table.timestamps();
            table.unique(["user_id", "key"]);
            table.index(["user_id", "status", "due_at"]);
        })
        .await?;

    tx.schema()
        .create("term_uses", |table| {
            table.id();
            table.foreign_id("term_id").constrained().cascade_on_delete();
            table.string("kind").length(20); // practice, steer or real
            table.string("source").length(20).default("reported"); // detected or reported
            table.boolean("unprompted").default(false); // Detected, with no reminder from Vocab in the day before.
            table.text("body").nullable();
            table.json("outcome").nullable(); // For a steering round.
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("reviews", |table| {
            table.id();
            table.foreign_id("term_id").constrained().cascade_on_delete();
            table.string("cue").length(20); // situation, vague, held or meaning
            table.string("answer").length(200).nullable();
            table.string("result").length(20); // correct, hinted, alternative or miss
            table.big_integer("level").nullable(); // Before the answer; null on first sight.
            table.big_integer("gap_minutes").nullable(); // Since the last review.
            table.timestamps();
            table.index(["term_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("trials", |table| {
            table.id();
            table.foreign_id("term_id").constrained().cascade_on_delete();
            table.string("model").length(60);
            table.big_integer("tries");
            for arm in ["vague", "word", "plain"] {
                table.big_integer(format!("{arm}_hits"));
                table.text(format!("{arm}_reply"));
            }
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("suggestions", |table| {
            table.id();
            table.foreign_id("term_id").constrained().cascade_on_delete();
            table.string("origin").length(20); // daily or asked
            table.string("project");
            table.text("place");
            table.text("why");
            table.text("prompt");
            table.timestamp("used_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("word_requests", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("topic").length(120).nullable(); // Null lets Grok choose.
            table.big_integer("count");
            table.big_integer("added").nullable();
            table.timestamp("answered_at").nullable();
            table.timestamps();
        })
        .await
}
