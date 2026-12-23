//! Once a day, look for one place to use a word in the project picked last.

use crate::{claude, list_projects, server, set_study, state};
use chrono::{DateTime, Local, Timelike};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tauri_plugin_notification::NotificationExt;

/// Wait this long after a failed check, and give up for the day after a few.
const RETRY: i64 = 60 * 60;
const TRIES: u8 = 3;

/// How today's check is going.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    day: String,
    tries: u8,
    /// Unix seconds of the last try.
    at: i64,
    done: bool,
    /// What the last check said, for the settings screen.
    pub result: String,
}

impl Progress {
    fn due(&self, now: DateTime<Local>) -> bool {
        (9..21).contains(&now.hour())
            && (self.day != day(now) || (!self.done && self.tries < TRIES && now.timestamp() - self.at >= RETRY))
    }

    /// Counted before Claude starts, so a crash can't cause a run every few minutes.
    fn start(&mut self, now: DateTime<Local>) {
        if self.day != day(now) {
            *self = Self { day: day(now), ..Self::default() };
        }
        self.tries = self.tries.saturating_add(1);
        self.at = now.timestamp();
    }
}

fn day(now: DateTime<Local>) -> String {
    now.format("%Y-%m-%d").to_string()
}

/// Called every few minutes; checks at most once a day unless a check fails.
pub fn poll(app: &AppHandle) {
    let ready = {
        let state = state(app);
        let config = state.config.lock().unwrap();
        config.connected() && config.daily && !config.project.is_empty() && config.check.due(Local::now())
    };
    if ready {
        let _ = check(app);
    }
}

/// Check now. Returns what happened, in words for the owner.
pub fn check(app: &AppHandle) -> Result<String, String> {
    let state = state(app);
    let Ok(_running) = state.checking.try_lock() else {
        return Err("Claude is already checking.".into());
    };
    {
        let mut config = state.config.lock().unwrap();
        config.check.start(Local::now());
        config.save()?;
    }
    let result = look(app);
    let mut config = state.config.lock().unwrap();
    match &result {
        Ok(Outcome { message, done }) => {
            config.check.done = *done;
            // Having no words yet costs nothing, so it doesn't use up a try.
            if !done {
                config.check.tries -= 1;
            }
            config.check.result = message.clone();
        }
        Err(e) => config.check.result = e.clone(),
    }
    config.save()?;
    result.map(|o| o.message)
}

struct Outcome {
    message: String,
    /// Whether Claude answered, so there is nothing left to do today.
    done: bool,
}

fn look(app: &AppHandle) -> Result<Outcome, String> {
    let projects = list_projects(app.clone());
    let project = projects.all.into_iter().find(|p| p.path == projects.last).ok_or("Pick a project first.")?;
    let server = server(app)?;
    let terms = server.candidates()?;
    if terms.is_empty() {
        return Ok(Outcome { message: "No words to check yet. Study a few first.".into(), done: false });
    }

    let login = state(app).config.lock().unwrap().login_for(&project.path);
    let Some((term, fit)) = claude::find_any(&project.path, login.as_deref(), &terms, &claude::Cancel::default())? else {
        return Ok(Outcome { message: format!("Nothing in {} suits your current words today.", project.name), done: true });
    };
    let snapshot = server.suggest(term.id, "daily", &project.name, &fit)?;
    set_study(app, server::study(&snapshot));
    let _ = app.emit("suggestion", ());

    let title = format!("Use \"{}\" in {}", term.term, project.name);
    let _ = app.notification().builder().title(&title).body(&fit.why).show();
    Ok(Outcome { message: format!("Found a place to use \"{}\" in {}.", term.term, project.name), done: true })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn checks_once_a_day_and_retries_failures_a_few_times() {
        let at = |day, hour, minute| Local.with_ymd_and_hms(2026, 12, day, hour, minute, 0).unwrap();
        let mut p = Progress::default();
        assert!(!p.due(at(1, 8, 59)) && p.due(at(1, 9, 0)) && !p.due(at(1, 21, 0)));

        p.start(at(1, 9, 0));
        assert!(!p.due(at(1, 9, 59)) && p.due(at(1, 10, 0)));
        p.start(at(1, 10, 0));
        p.start(at(1, 11, 0));
        assert!(!p.due(at(1, 15, 0)));

        assert!(p.due(at(2, 9, 0)));
        p.start(at(2, 9, 0));
        assert_eq!(p.tries, 1);
        p.done = true;
        assert!(!p.due(at(2, 20, 0)) && p.due(at(3, 9, 0)));
    }
}
