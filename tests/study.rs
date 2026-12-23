mod common;

use app::models::{Review, Term, TermUse, User};
use app::services::term_inbox::{self, NewTerm};
use app::services::{answers, days, drawing::Drawing, points, progress, study};
use common::{fresh, menubar_key, word};
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

/// An owner of the starter deck, at noon in Chicago.
async fn owner(app: &Application) -> laravel::Result<User> {
    app.travel_to("2026-12-22T18:00:00Z".parse::<Timestamp>()?);

    common::owner().await
}

async fn current(user: &User, extra: bool) -> laravel::Result<Option<Term>> {
    match study::snapshot(user, extra).await?["card"]["id"].as_i64() {
        Some(id) => Ok(Some(Term::find_or_fail(id).await?)),
        None => Ok(None),
    }
}

async fn card(user: &User) -> laravel::Result<Term> {
    Ok(current(user, false).await?.expect("a card"))
}

async fn say(term: &Term, answer: &str) -> laravel::Result<Value> {
    study::answer(&fresh(term).await?, Some(answer), false, None).await
}

async fn give_up(term: &Term) -> laravel::Result<Value> {
    study::answer(&fresh(term).await?, None, false, None).await
}

/// Teach the word, then answer correctly on each due date until it reaches this level.
async fn climb(app: &Application, term: &Term, level: i64) -> laravel::Result<()> {
    if fresh(term).await?.level.is_none() {
        give_up(term).await?;
    }
    for _ in 0..10 {
        let now = fresh(term).await?;
        app.travel_to(now.due_at.unwrap());
        if now.level == Some(level) {
            return Ok(());
        }
        say(term, &term.term).await?;
    }
    panic!("{} never reached level {level}.", term.term);
}

#[laravel::test]
async fn every_word_in_the_decks_can_be_answered_and_never_gives_itself_away(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    app.command("vocab:add creative")
        .await
        .assert_successful()
        .assert_error_output_contains("36 added to the inbox, 0 already");
    app.command("vocab:add nothing").await.assert_failed();
    let terms = user.terms().get().await?;
    assert_eq!(terms.len(), 78);
    assert_eq!(
        terms
            .iter()
            .filter(|t| t.picture.is_some() && t.picture_note.is_some())
            .count(),
        44
    );

    for term in &terms {
        let name = &term.term;
        assert_eq!(term.picture.as_deref().and_then(Drawing::problem), None, "{name}");
        assert!(
            term.situation(0).is_some() && term.situation(1).is_some() && term.situation(2).is_none(),
            "{name}"
        );
        assert!(term.effect.is_some(), "{name}");
        let cues = [term.situation(0), term.situation(1), term.weak_prompt.as_deref()];
        for form in std::iter::once(name).chain(term.accepted()) {
            assert_eq!(answers::check(term, form), Review::CORRECT, "{form}");
            let whole = regex::Regex::new(&format!(r"(?i)(^|\W){}(\W|$)", regex::escape(form))).unwrap();
            for cue in cues.into_iter().flatten() {
                assert!(!whole.is_match(cue), "{name} is given away by: {cue}");
            }
        }
        for other in term.alternatives() {
            assert_eq!(answers::check(term, other), Review::ALTERNATIVE, "{other} for {name}");
        }
    }

    Ok(())
}

#[laravel::test]
async fn answers_are_read_kindly_but_not_loosely(app: Application) -> laravel::Result<()> {
    let mut term = word(&owner(&app).await?, "Idempotent").await?;
    term.term = "Trim sheet".into();
    term.accept = Some(Json(vec!["trim texture".into()]));
    term.also = Some(Json(vec!["Tileable".into()]));

    for right in [
        "trim sheet",
        "Use a TRIM-SHEET!",
        "trimsheets",
        "trim sheat",
        "a trim texture",
        "one texture made of strips that is shared, like a trim sheet",
        "trím shéet",
    ] {
        assert_eq!(answers::check(&term, right), Review::CORRECT, "{right}");
    }
    assert_eq!(answers::check(&term, "make it tileable"), Review::ALTERNATIVE);
    for wrong in [
        "sheet",
        "texture",
        "!!",
        "one texture made of strips that many models can share",
    ] {
        assert_eq!(answers::check(&term, wrong), Review::MISS, "{wrong}");
    }

    Ok(())
}

#[laravel::test]
async fn the_card_never_contains_the_word(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    for term in user.terms().get().await? {
        update!(user.terms().filter(Term::id.gt(0)) { status: Term::SKIPPED }).await?;
        update!(user.terms().filter(Term::id.eq(term.id)) { status: Term::ACTIVE, level: 1, due_at: days::now() })
            .await?;
        let shown = study::snapshot(&user, false).await?["card"].clone();
        assert_eq!((&shown["id"], &shown["lesson"]), (&json!(term.id), &Value::Null));
        assert!(!answers::contains(&shown.to_string(), answers::forms(&term)), "{shown}");
        assert!(shown["hints"]["meaning"].is_string(), "{}", term.term);
    }

    Ok(())
}

#[laravel::test]
async fn a_new_word_is_guessed_then_taught_then_recalled(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let term = card(&user).await?;
    let taught = give_up(&term).await?;
    assert_eq!(
        (&taught["result"], &taught["first"], &taught["earned"]),
        (&json!("miss"), &json!(true), &json!(0))
    );
    assert_eq!(taught["term"]["prompt"], term.prompt);

    assert_ne!(card(&user).await?.id, term.id);
    app.travel(10.minutes());
    assert_eq!(card(&user).await?.id, term.id);

    assert_eq!(say(&term, &term.term).await?["earned"], 0); // Minutes later isn't recall.
    app.travel(1.day());
    assert_eq!(say(&term, &term.term).await?["earned"], points::RECALL);
    assert_eq!(points::total(&user).await?, points::RECALL);

    Ok(())
}

#[laravel::test]
async fn a_word_already_known_skips_ahead(app: Application) -> laravel::Result<()> {
    let term = card(&owner(&app).await?).await?;
    say(&term, &term.term).await?;
    assert_eq!(fresh(&term).await?.level, Some(2));

    Ok(())
}

#[laravel::test]
async fn another_word_that_fits_gets_a_second_try(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let term = word(&user, "Tracer bullet").await?;
    climb(&app, &term, 2).await?;

    let first = say(&term, "vertical slice").await?;
    assert_eq!(first, json!({ "result": "alternative", "hint": "T", "words": 2 }));
    assert_eq!(fresh(&term).await?.level, Some(2));

    let earned = points::total(&user).await?;
    let second = study::answer(&fresh(&term).await?, Some("tracer bullet"), true, None).await?;
    assert_eq!(second["result"], "hinted");
    assert_eq!(
        (fresh(&term).await?.level, points::total(&user).await?),
        (Some(2), earned)
    );
    let results = term
        .reviews()
        .order_by(Review::id.desc())
        .limit(2)
        .pluck(Review::result)
        .await?;
    assert_eq!(results, ["hinted", "alternative"]);

    Ok(())
}

#[laravel::test]
async fn a_miss_is_relearned_then_resumes_one_step_down(app: Application) -> laravel::Result<()> {
    let term = word(&owner(&app).await?, "Idempotent").await?;
    climb(&app, &term, 5).await?;
    assert!(fresh(&term).await?.held_days >= 14);

    say(&term, "atomicity of it").await?;
    let missed = fresh(&term).await?;
    assert_eq!((missed.level, missed.held_days), (Some(0), 0));
    for level in [1, 4, 5] {
        app.travel_to(fresh(&term).await?.due_at.unwrap());
        say(&term, "idempotent").await?;
        assert_eq!(fresh(&term).await?.level, Some(level));
    }

    Ok(())
}

#[laravel::test]
async fn a_word_missed_while_relearning_waits_a_day(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let term = card(&user).await?;
    update!(user.terms().filter(Term::id.ne(term.id)) { status: Term::SKIPPED }).await?;
    give_up(&term).await?;
    app.travel(4.hours());
    assert_eq!(card(&user).await?.id, term.id);
    give_up(&term).await?;
    app.travel(23.hours());
    assert!(current(&user, false).await?.is_none());

    app.travel(1.hour());
    study::answer(&card(&user).await?, Some(&term.term), true, None).await?; // A hint isn't recall either.
    app.travel(4.hours());
    assert!(current(&user, false).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn three_new_words_are_taught_then_tested_after_other_cards(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let mut taught = Vec::new();
    for _ in 0..3 {
        let shown = study::snapshot(&user, false).await?["card"].clone();
        let term = Term::find_or_fail(shown["id"].as_i64().unwrap()).await?;
        assert_eq!(shown["lesson"]["term"], term.term);
        study::learn(&term).await?;
        app.travel(20.seconds());
        taught.push(term);
    }

    for term in &taught {
        let shown = card(&user).await?;
        assert_eq!((shown.id, shown.level), (term.id, Some(0)));
        assert_eq!(say(term, &term.term).await?["earned"], 0);
        app.travel(20.seconds());
        study::learn(term).await?; // Resent, which changes nothing.
        assert_eq!(fresh(term).await?.level, Some(1));
    }
    assert!(current(&user, false).await?.is_none());
    assert!(current(&user, true).await?.is_some());

    app.travel(1.day()); // Recalling one makes room for one.
    say(&taught[0], &taught[0].term).await?;
    assert_eq!(study::snapshot(&user, false).await?["learning"], 2);
    app.travel(3.days()); // The two that never stuck stop holding back the rest.
    assert_eq!(study::snapshot(&user, false).await?["learning"], 0);

    Ok(())
}

#[laravel::test]
async fn wrong_tries_get_hints_before_the_answer(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let term = word(&user, "Tracer bullet").await?;
    climb(&app, &term, 1).await?;
    let hints = study::snapshot(&user, false).await?["card"]["hints"].clone();
    assert_eq!(hints, json!({ "meaning": term.definition, "letter": "T", "words": 2 }));

    let before = term.reviews().count().await?;
    let attempt =
        async |said: &str, hints: i64| study::answer(&fresh(&term).await?, Some(said), false, Some(hints)).await;
    assert_eq!(attempt("small start", 0).await?, json!({ "result": "wrong" }));
    assert_eq!(attempt("small start", 1).await?, json!({ "result": "wrong" }));
    assert_eq!(attempt("vertical slice", 1).await?["result"], "alternative");
    assert_eq!(term.reviews().count().await?, before + 1);
    assert_eq!(attempt("tracer bullet", 2).await?["result"], "hinted");

    app.travel(1.day());
    assert_eq!(attempt("small start", 2).await?["result"], "miss");
    app.travel(10.minutes());
    assert_eq!(
        study::answer(&fresh(&term).await?, None, false, Some(0)).await?["result"],
        "miss"
    ); // Gave up.

    Ok(())
}

#[laravel::test]
async fn the_question_stays_the_same_until_a_word_is_recalled_on_two_days(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let term = word(&user, "Be empirical").await?;
    update!(user.terms().filter(Term::id.ne(term.id)) { status: Term::SKIPPED }).await?;
    for (level, kind) in [(1, "situation"), (2, "situation"), (3, "vague"), (4, "held")] {
        climb(&app, &term, level).await?;
        assert_eq!(
            study::snapshot(&user, false).await?["card"]["cue"]["kind"],
            kind,
            "level {level}"
        );
    }

    Ok(())
}

#[laravel::test]
async fn learned_means_recalled_after_fourteen_days_from_a_problem_not_seen_before(
    app: Application,
) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let term = word(&user, "Idempotent").await?;
    climb(&app, &term, 4).await?;
    let snapshot = study::snapshot(&user, false).await?;
    assert_eq!(snapshot["learned"], 0);
    assert_eq!(
        snapshot["card"]["cue"],
        json!({ "kind": "held", "text": term.situation(1) })
    );
    let mut cues = term.reviews().pluck(Review::cue).await?;
    cues.sort();
    cues.dedup();
    assert!(cues.len() > 1 && !cues.contains(&"held".to_owned()), "{cues:?}");

    say(&term, "idempotent").await?;
    assert_eq!(study::snapshot(&user, false).await?["learned"], 1);
    assert_eq!(progress::of(&user).await?["unseen"], json!({ "right": 1, "total": 1 }));

    Ok(())
}

#[laravel::test]
async fn a_repeated_answer_counts_once(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let term = word(&user, "Idempotent").await?;
    climb(&app, &term, 1).await?;
    let stale = fresh(&term).await?; // The same card, open on another screen.
    let counts = async || -> laravel::Result<_> {
        Ok((
            points::total(&user).await?,
            term.reviews().count().await?,
            fresh(&term).await?.level,
        ))
    };

    say(&term, "idempotent").await?;
    let before = counts().await?;
    let again = study::answer(&stale, Some("idempotent"), false, None).await?;
    assert_eq!((&again["result"], &again["earned"]), (&json!("correct"), &json!(0)));
    assert_eq!(counts().await?, before);

    Ok(())
}

#[laravel::test]
async fn mixing_up_two_words_shows_the_difference(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    climb(&app, &word(&user, "Atomic").await?, 1).await?;
    let wrong = say(&word(&user, "Schema").await?, "atomic").await?;
    assert_eq!(wrong["mixed_up"]["term"], "Atomic");

    Ok(())
}

#[laravel::test]
async fn new_words_wait_while_reviews_pile_up(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let ids = user.terms().limit(30).pluck(Term::id).await?;
    let (due_at, reviewed_at) = (laravel::now().plus(20.hours()), laravel::now().minus(1.day()));
    update!(user.terms().filter(Term::id.is_in(ids)) { level: 1, due_at, reviewed_at }).await?;
    let snapshot = study::snapshot(&user, false).await?;
    assert_eq!((&snapshot["card"], &snapshot["paused"]), (&Value::Null, &json!(true)));
    assert!(current(&user, true).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn writing_is_offered_three_times_a_day_and_earns_nothing(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    for (index, offered) in [true, true, true, false].into_iter().enumerate() {
        let term = card(&user).await?;
        assert_eq!(say(&term, &term.term).await?["write"], offered);
        study::practice(&term, &format!("Mine {index}")).await?;
        study::practice(&term, &format!("Mine {index}")).await?; // Resent.
    }
    assert_eq!((TermUse::query().count().await?, points::total(&user).await?), (4, 0));

    Ok(())
}

#[laravel::test]
async fn only_unprompted_detected_uses_earn_points(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let term = word(&user, "Idempotent").await?;
    let at = days::now();

    study::report_use(&term, None).await?;
    assert_eq!(points::total(&user).await?, 0);
    assert!(study::detect_use(&term, at, false).await?.unwrap().unprompted);
    assert!(study::detect_use(&term, at.plus(1.hour()), false).await?.is_none()); // Same word, same day.
    assert_eq!(points::total(&user).await?, points::REAL_USE);

    assert!(
        !study::detect_use(&term, at.plus(24.hours()), true)
            .await?
            .unwrap()
            .unprompted
    ); // Right after /sharpen.
    app.travel(2.days());
    climb(&app, &term, 1).await?;
    assert!(!study::detect_use(&term, days::now(), false).await?.unwrap().unprompted); // Just reviewed.
    assert_eq!(points::total(&user).await?, points::REAL_USE);
    assert_eq!(study::used_days(&user).await?, 3);

    Ok(())
}

#[laravel::test]
async fn everyday_words_are_not_looked_for(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    assert!(word(&user, "Schema").await?.phrases().is_empty());
    assert_eq!(
        word(&user, "Idempotent").await?.phrases(),
        ["Idempotent", "idempotence", "idempotency"]
    );
    assert!(
        !word(&user, "Tracer bullet")
            .await?
            .phrases()
            .contains(&"tracer".to_owned())
    );
    assert!(
        word(&user, "Source of truth")
            .await?
            .phrases()
            .contains(&"single source of truth".to_owned())
    );

    Ok(())
}

#[laravel::test]
async fn the_steering_round_comes_once_a_day_when_caught_up(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    assert_eq!(study::snapshot(&user, false).await?["round"], Value::Null); // A card is waiting.
    while let Some(term) = current(&user, false).await? {
        say(&term, &term.term).await?;
    }
    let round = study::snapshot(&user, false).await?["round"].clone();
    create!(TermUse {
        term_id: round["id"].as_i64().unwrap(),
        kind: TermUse::STEER,
        body: "Mine"
    })
    .await?;
    assert_eq!(study::snapshot(&user, false).await?["round"], Value::Null);

    Ok(())
}

#[laravel::test]
async fn progress_counts_first_tries_by_gap(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let term = word(&user, "Idempotent").await?;
    climb(&app, &term, 2).await?; // Recalled after 1 day.
    say(&term, "no idea").await?; // Missed after 3.
    app.travel(10.minutes());
    say(&term, "idempotent").await?; // A retry, which doesn't count.
    study::detect_use(&term, days::now(), false).await?;

    let report = progress::of(&user).await?;
    let recall: Vec<_> = report["recall"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["right"].as_i64(), r["total"].as_i64()))
        .collect();
    assert_eq!(
        recall,
        [(1, 1), (0, 1), (0, 0), (0, 0)].map(|(right, total)| (Some(right), Some(total)))
    );
    assert_eq!(
        (&report["hardest"][0]["term"], &report["hardest"][0]["misses"]),
        (&json!("Idempotent"), &json!(1))
    );
    assert_eq!(report["weeks"].as_array().unwrap().len(), 8);
    assert_eq!(
        report["weeks"][7],
        json!({ "week": "2026-12-21", "unprompted": 0, "prompted": 1 })
    );

    Ok(())
}

#[laravel::test]
async fn sent_words_come_before_the_starter_deck_once_approved(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let item = NewTerm {
        term: "Ducking".into(),
        definition: "Lowering music under speech.".into(),
        prompt: "p".into(),
        ..NewTerm::default()
    };
    term_inbox::add(&user, vec![item], Some("Audio"), "grok", Term::INBOX).await?;
    assert_ne!(card(&user).await?.term, "Ducking");

    update!(user.terms().filter(Term::key.eq("ducking")) { status: Term::ACTIVE }).await?;
    let cue = study::snapshot(&user, false).await?["card"]["cue"].clone();
    assert_eq!(
        cue,
        json!({ "kind": "meaning", "text": "Lowering music under speech." })
    ); // It has nothing better.

    Ok(())
}

#[laravel::test]
async fn the_picture_comes_with_the_answer_and_not_with_the_question(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    update!(user.terms().filter(Term::key.ne("hitstop")) { status: Term::SKIPPED }).await?;
    let key = menubar_key(&user).await?;

    let study = app.get("/api/study").token(&key).await;
    let id = study.assert_ok().assert_json_missing_path("card.picture").json()["card"]["id"].clone();
    app.post(format!("/api/terms/{id}/answer"))
        .token(&key)
        .json(json!({ "answer": "hitstop" }))
        .await
        .assert_ok()
        .assert_json_path_where("term.picture", |svg: String| svg.starts_with("<svg "));

    Ok(())
}
