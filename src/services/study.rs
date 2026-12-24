//! Picks what to study, checks answers and schedules the next review.

use std::collections::HashSet;

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use super::{answers, days, grok_bot, points, suggestions};
use crate::config::vocab::{INTERVALS, LEARNED_DAYS, LEARNING_DAYS, vocab};
use crate::models::{Review, Term, TermUse, User};

/// Prompts to write per day before the app stops offering.
const WRITE_PER_DAY: u64 = 3;

/// Hints given before an answer: none, the meaning, then the first letter and word count.
const LAST_HINT: i64 = 2;

/// The level from which a word's question varies: it has been recalled on two different days.
const VARIED_LEVEL: i64 = 3;

/// A word being relearned returns early once this many other cards have come between.
const CARDS_BETWEEN: u64 = 2;

const MINUTES_PER_DAY: i64 = 1440;

/// Everything a study screen needs. `extra` ignores the limits on new words.
pub async fn snapshot(user: &User, extra: bool) -> laravel::Result<Value> {
    let active = || user.terms().filter(Term::is_active());
    let card = card(user, extra).await?;
    let next_due = active()
        .filter(Term::level.is_not_null())
        .order_by(Term::due_at)
        .first()
        .await?;
    let caught_up = card.is_none();

    Ok(json!({
        "card": card,
        "due": active().filter(Term::due_at.le(days::now())).count().await?,
        "learned": active().filter(Term::is_learned()).count().await?,
        "started": active().filter(Term::level.is_not_null()).count().await?,
        "total": active().count().await?,
        "inbox": user.terms().filter(Term::status.eq(Term::INBOX)).count().await?,
        "used_days": used_days(user).await?,
        "next_due": next_due.and_then(|term| term.due_at),
        "paused": load(user).await? >= vocab().max_cards,
        "learning": learning(user).await?,
        "learning_limit": vocab().learning,
        "points": points::total(user).await?,
        "grok": grok_bot::status(user).await?,
        // These name words, so they wait until no card is asking for one.
        "recent": if caught_up { recent(user).await? } else { Vec::new() },
        "suggestion": if caught_up { suggestions::current(user).await? } else { None },
        "round": if caught_up { round(user).await? } else { None },
    }))
}

/// Check a typed answer and schedule the word before anything is revealed.
/// `hinted` marks a try after a hint. `hints` counts the hints shown, and leaves a wrong try open while more remain.
/// Older menu bar apps don't send it.
pub async fn answer(term: &Term, answer: Option<&str>, hinted: bool, hints: Option<i64>) -> laravel::Result<Value> {
    let last_hint = hints.map_or(hinted, |hints| hints >= LAST_HINT);
    let hinted = hinted || hints > Some(0);
    let answer = answer.map(str::trim).filter(|answer| !answer.is_empty());
    let cue = cue(term).await?.0;
    let gap = term.reviewed_at.map(|at| at.diff_in_minutes(&days::now()));
    let checked = answer.map_or(Review::MISS, |answer| answers::check(term, answer));
    let log = async |result: &str| {
        create!(Review {
            term_id: term.id,
            cue,
            answer: answer.map(shorten),
            result,
            level: term.level,
            gap_minutes: gap
        })
        .await
    };

    if checked == Review::ALTERNATIVE && !last_hint {
        log(checked).await?;

        return Ok(json!({ "result": checked, "hint": first_letter(&term.term), "words": count_words(&term.term) }));
    }
    if checked == Review::MISS && answer.is_some() && hints.is_some() && !last_hint {
        return Ok(json!({ "result": "wrong" }));
    }
    let result = match checked {
        Review::CORRECT if hinted => Review::HINTED,
        Review::CORRECT => Review::CORRECT,
        _ => Review::MISS,
    };

    let mut earned = 0;
    if schedule(term, result, gap).await? {
        log(result).await?;
        // A retry minutes after seeing the answer isn't recall.
        if result == Review::CORRECT && term.level >= Some(1) {
            earned = points::RECALL;
            points::award(term, earned).await?;
        }
    }

    let shown = Term::query().with(Term::trials).find_or_fail(term.id).await?;
    let missed = result == Review::MISS;

    Ok(json!({
        "result": result,
        "first": term.level.is_none(),
        "earned": earned,
        "term": shown.reveal(),
        "next_due": shown.due_at,
        "mixed_up": match answer {
            Some(answer) if missed => mixed_up(term, answer).await?,
            _ => None,
        },
        "write": !missed && written_today(term.user_id).await? < WRITE_PER_DAY,
    }))
}

/// Start a new word once its lesson is done. It is tested after a couple of other cards.
pub async fn learn(term: &Term) -> laravel::Result<()> {
    let now = days::now();
    update!(Term::query().filter(Term::id.eq(term.id) & Term::level.is_null()) {
        level: 0,
        due_at: now.plus(INTERVALS[0].minutes()),
        introduced_at: now,
        reviewed_at: now,
    })
    .await?;

    Ok(())
}

/// Keep a prompt written while studying, unless it is a resent copy.
pub async fn practice(term: &Term, body: &str) -> laravel::Result<()> {
    let same = TermUse::term_id.eq(term.id) & TermUse::kind.eq(TermUse::PRACTICE) & TermUse::body.eq(body);
    if !TermUse::query().filter(same).exists().await? {
        create!(TermUse {
            term_id: term.id,
            kind: TermUse::PRACTICE,
            body
        })
        .await?;
    }

    Ok(())
}

/// Record a use the owner told us about. It earns nothing, because nothing checked it.
pub async fn report_use(term: &Term, body: Option<&str>) -> laravel::Result<TermUse> {
    // Sending a suggested prompt settles that suggestion.
    if let Some(body) = body.filter(|body| !body.is_empty()) {
        use crate::models::Suggestion;

        update!(term.suggestions().filter(Suggestion::used_at.is_null() & Suggestion::prompt.eq(body)) { used_at: laravel::now() }).await?;
    }

    create!(TermUse {
        term_id: term.id,
        kind: TermUse::REAL,
        source: TermUse::REPORTED,
        body: body.map(str::to_owned)
    })
    .await
}

/// Record a word found in a real prompt, once per word per day. Only the word and the time arrive here.
/// `prompted` means the Mac knows of a recent reminder, such as /sharpen.
pub async fn detect_use(term: &Term, at: Timestamp, prompted: bool) -> laravel::Result<Option<TermUse>> {
    use crate::models::Suggestion;

    let day = days::start_of_day(at)?;
    let next_day = days::midnight(days::date(at)?.plus(1.day()))?;
    let same_day = TermUse::created_at.ge(day) & TermUse::created_at.lt(next_day);
    if term
        .uses()
        .filter(TermUse::source.eq(TermUse::DETECTED) & same_day)
        .exists()
        .await?
    {
        return Ok(None);
    }

    let before = at.minus(24.hours());
    let shown = [TermUse::PRACTICE, TermUse::STEER];
    let reminded = prompted
        || term
            .reviews()
            .filter(Review::created_at.between(before, at))
            .exists()
            .await?
        || term
            .suggestions()
            .filter(Suggestion::created_at.between(before, at))
            .exists()
            .await?
        || term
            .uses()
            .filter(TermUse::kind.is_in(shown) & TermUse::created_at.between(before, at))
            .exists()
            .await?;

    let found = create!(TermUse {
        term_id: term.id,
        kind: TermUse::REAL,
        source: TermUse::DETECTED,
        unprompted: !reminded,
        created_at: at,
        updated_at: at,
    })
    .await?;
    if !reminded {
        points::award(term, points::REAL_USE).await?;
    }

    Ok(Some(found))
}

/// How many of the last 30 days had a real use. Missing a day costs nothing.
pub async fn used_days(user: &User) -> laravel::Result<usize> {
    let since = days::midnight(days::date(days::now())?.minus(29.days()))?;
    let times = TermUse::query()
        .filter(TermUse::kind.eq(TermUse::REAL) & TermUse::created_at.ge(since))
        .filter(TermUse::term_id.is_in(user.terms().select_column(Term::id)))
        .pluck(TermUse::created_at)
        .await?;

    Ok(times
        .into_iter()
        .map(days::date)
        .collect::<laravel::Result<HashSet<_>>>()?
        .len())
}

/// Returns false if the card was no longer due, so a repeat can't count twice.
async fn schedule(term: &Term, result: &str, gap: Option<i64>) -> laravel::Result<bool> {
    let now = days::now();
    let top = INTERVALS.len() as i64 - 1;
    let (next, resume) = match (result, term.level) {
        // Relearn first, then pick up one step below where it was lost.
        (Review::MISS, Some(level)) if level > 2 => (0, Some(level - 1)),
        (Review::MISS, _) => (0, term.resume_level),
        // Needing a hint repeats the same wait.
        (Review::HINTED, level) => (level.unwrap_or(1), term.resume_level),
        (_, None) => (2, None), // Already knew it.
        (_, Some(0)) => (1, term.resume_level),
        (_, Some(level)) => (term.resume_level.unwrap_or(level + 1).min(top), None),
    };
    // A failed relearning waits a day, so the same few words can't hold back new ones.
    let wait = match (result, term.level) {
        (Review::MISS | Review::HINTED, Some(0)) => MINUTES_PER_DAY,
        _ => INTERVALS[next as usize],
    };
    let held_days = match result {
        Review::MISS => 0,
        Review::HINTED => term.held_days,
        _ => term.held_days.max(gap.unwrap_or(0) / MINUTES_PER_DAY),
    };

    // `card` may bring a word being relearned back early.
    let soon = Term::level.eq(0) & Term::due_at.le(now.plus(INTERVALS[0].minutes()));
    let still_due = Term::due_at.is_null() | Term::due_at.le(now) | soon;
    let changed = update!(Term::query().filter(Term::id.eq(term.id)).filter(still_due) {
        level: next,
        resume_level: resume,
        held_days,
        due_at: now.plus(wait.minutes()),
        introduced_at: term.introduced_at.unwrap_or(now),
        reviewed_at: now,
    })
    .await?;

    Ok(changed > 0)
}

/// The question. The word itself stays on the server until it is answered, unless it is new and this is its lesson.
async fn card(user: &User, extra: bool) -> laravel::Result<Option<Value>> {
    let due = user
        .terms()
        .filter(Term::is_active() & Term::due_at.le(days::now()))
        .order_by(Term::due_at)
        .order_by(Term::id)
        .first()
        .await?;
    let mut next = due;
    if next.is_none() {
        next = early(user).await?;
    }
    if next.is_none() {
        next = next_new(user, extra).await?;
    }
    let Some(term) = next else {
        return Ok(None);
    };
    let (kind, text) = cue(&term).await?;
    let is_new = term.level.is_none();
    // The meaning is no hint if it is the question, or names the word.
    let meaning =
        Some(&term.definition).filter(|text| kind != "meaning" && !answers::contains(text, answers::forms(&term)));
    let hints = json!({ "meaning": meaning, "letter": first_letter(&term.term), "words": count_words(&term.term) });
    let lesson = if is_new {
        Some(Term::query().with(Term::trials).find_or_fail(term.id).await?.reveal())
    } else {
        None
    };

    Ok(Some(json!({
        "id": term.id,
        "topic": term.topic,
        "is_new": is_new,
        "lesson": lesson,
        "hints": hints,
        "cue": { "kind": kind, "text": text },
    })))
}

/// A word being relearned, once enough other cards have come after it.
async fn early(user: &User) -> laravel::Result<Option<Term>> {
    let soon = days::now().plus(INTERVALS[0].minutes());
    let relearning = user
        .terms()
        .filter(Term::is_active() & Term::level.eq(0) & Term::due_at.le(soon))
        .order_by(Term::due_at)
        .order_by(Term::id)
        .get()
        .await?;
    for term in relearning {
        let Some(at) = term.reviewed_at else { continue };
        if user.terms().filter(Term::reviewed_at.gt(at)).count().await? >= CARDS_BETWEEN {
            return Ok(Some(term));
        }
    }

    Ok(None)
}

/// What to answer from, as its kind and text. It stays the same until the word has been recalled on two days,
/// then changes between reviews, so one sentence can't become the thing you memorize.
async fn cue(term: &Term) -> laravel::Result<(&'static str, String)> {
    let mut cues: Vec<_> = [("situation", term.situation(0)), ("vague", term.weak_prompt.as_deref())]
        .into_iter()
        .filter_map(|(kind, text)| text.filter(|text| !text.is_empty()).map(|text| (kind, text)))
        .collect();
    let seen = term
        .reviews()
        .filter(Review::result.ne(Review::ALTERNATIVE) & Review::level.ge(VARIED_LEVEL))
        .pluck(Review::cue)
        .await?;
    let varied = term.level >= Some(VARIED_LEVEL);

    if let Some(held) = term.situation(1).filter(|_| varied) {
        if seen.iter().any(|cue| cue == "held") {
            cues.push(("held", held));
        } else if term
            .level
            .is_some_and(|level| INTERVALS[level as usize] >= LEARNED_DAYS * MINUTES_PER_DAY)
        {
            // A problem never seen before shows whether the word works outside its cards.
            return Ok(("held", held.to_owned()));
        }
    }
    if cues.is_empty() {
        cues.push(("meaning", &term.definition));
    }
    let turn = if varied { seen.len() + 1 } else { 0 };
    let (kind, text) = cues[turn % cues.len()];

    Ok((kind, text.to_owned()))
}

async fn next_new(user: &User, extra: bool) -> laravel::Result<Option<Term>> {
    let limits = vocab();
    if !extra && (learning(user).await? >= limits.learning || load(user).await? >= limits.max_cards) {
        return Ok(None);
    }

    // Words you were sent come before the starter deck.
    user.terms()
        .filter(Term::is_active() & Term::level.is_null())
        .order_by(db::raw!("CASE WHEN origin = 'starter' THEN 1 ELSE 0 END"))
        .order_by(Term::id)
        .first()
        .await
}

/// Words started lately and not yet recalled on a later day.
async fn learning(user: &User) -> laravel::Result<u64> {
    user.terms()
        .filter(Term::is_active() & Term::level.lt(2))
        .filter(Term::held_days.eq(0) & Term::resume_level.is_null())
        .filter(Term::introduced_at.gt(days::now().minus(LEARNING_DAYS.days())))
        .count()
        .await
}

/// Cards answered today plus those due within a day.
async fn load(user: &User) -> laravel::Result<u64> {
    let answered = Review::query()
        .filter(Review::term_id.is_in(user.terms().select_column(Term::id)))
        .filter(Review::created_at.ge(days::today()?) & Review::result.ne(Review::ALTERNATIVE))
        .count()
        .await?;
    let due = user
        .terms()
        .filter(Term::is_active() & Term::due_at.le(days::now().plus(24.hours())))
        .count()
        .await?;

    Ok(answered + due)
}

/// The studied word they named instead, to show the difference.
async fn mixed_up(term: &Term, answer: &str) -> laravel::Result<Option<Value>> {
    // A sentence can hold another word by chance.
    if answers::is_sentence(answer) {
        return Ok(None);
    }
    let studied = Term::query()
        .filter(Term::user_id.eq(term.user_id) & Term::is_active())
        .filter(Term::id.ne(term.id) & Term::level.is_not_null())
        .get()
        .await?;

    Ok(studied
        .iter()
        .find(|other| answers::names(answer, [&other.term]))
        .map(|other| json!({ "term": other.term, "definition": other.definition })))
}

async fn written_today(user_id: i64) -> laravel::Result<u64> {
    TermUse::query()
        .filter(TermUse::kind.eq(TermUse::PRACTICE) & TermUse::created_at.ge(days::today()?))
        .filter(TermUse::term_id.is_in(Term::query().filter(Term::user_id.eq(user_id)).select_column(Term::id)))
        .count()
        .await
}

/// Today's word to steer Claude with: one already recalled, steered with least.
async fn round(user: &User) -> laravel::Result<Option<Value>> {
    let steered_today = TermUse::kind.eq(TermUse::STEER) & TermUse::created_at.ge(days::today()?);
    if user
        .terms()
        .filter(Term::uses.exists_where(steered_today))
        .exists()
        .await?
    {
        return Ok(None);
    }

    let term = user
        .terms()
        .filter(Term::is_active() & Term::level.ge(2) & Term::weak_prompt.is_not_null())
        .with(Term::trials)
        .order_by(Term::uses.count_where(TermUse::kind.eq(TermUse::STEER)))
        .order_by(Term::reviewed_at.desc())
        .order_by(Term::id.desc())
        .first()
        .await?;

    Ok(term.map(|term| term.reveal()))
}

async fn recent(user: &User) -> laravel::Result<Vec<Value>> {
    let terms = user
        .terms()
        .filter(Term::is_active() & Term::reviewed_at.is_not_null())
        .with(Term::trials)
        .order_by(Term::reviewed_at.desc())
        .order_by(Term::id.desc())
        .limit(8)
        .get()
        .await?;

    Ok(terms.iter().map(Term::reveal).collect())
}

/// Fits the answer column, which holds 200 characters.
fn shorten(answer: &str) -> String {
    match answer.char_indices().nth(197) {
        Some((end, _)) => format!("{}...", answer[..end].trim_end()),
        None => answer.to_owned(),
    }
}

fn first_letter(term: &str) -> String {
    term.chars().take(1).collect::<String>().to_uppercase()
}

fn count_words(term: &str) -> usize {
    term.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'')
        .filter(|word| !word.is_empty())
        .count()
}
