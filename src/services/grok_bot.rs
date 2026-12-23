//! Asks the owner's Grok bot for words by starting a routine through its webhook.
//! The bot answers later by calling add-terms on our MCP server.

use laravel::http::client::reqwest::redirect::Policy;
use laravel::http::client::{self, Error};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::models::{User, WordRequest};

#[laravel::input]
#[validate(authenticated)]
pub struct AskGrok {
    #[validate(max_length(120))]
    pub topic: Option<String>,
    #[validate(required, between(1, 20))]
    pub count: i64,
}

/// Fails with a validation error on `grok` when the bot can't be asked.
pub async fn ask(user: &User, ask: &AskGrok) -> laravel::Result<WordRequest> {
    let (Some(url), Some(key)) = (&user.grok_webhook_url, &user.grok_webhook_key) else {
        invalid!(grok => "Connect the Grok webhook in Settings first.");
    };
    if user.word_requests().filter(WordRequest::is_waiting()).exists().await? {
        invalid!(grok => "Grok is still working on your last request.");
    }

    let request = create!(WordRequest {
        user_id: user.id,
        topic: ask.topic.clone(),
        count: ask.count
    })
    .await?;
    let sent = client::post(url.as_str())
        .configure_transport(|transport| transport.redirect(Policy::none()))
        .token(key.as_str())
        .timeout(15.seconds())
        .json(json!({
            "event": "words_requested",
            "request_id": request.id,
            "topic": request.topic,
            "count": request.count,
            "task": task(&request),
        }))
        .await;

    let problem = match sent {
        Ok(response) if response.successful() => return Ok(request),
        Ok(response) => match response.status().as_u16() {
            401 | 403 => "Grok didn't accept the webhook key. Copy it again from the routine.".to_owned(),
            404 => "Grok doesn't recognize the webhook address. Copy it again from the routine.".to_owned(),
            429 => "Grok is over its hourly limit. Try again later.".to_owned(),
            status => format!("Grok didn't start (error {status}). Check that the routine isn't paused."),
        },
        Err(Error::Connection(_)) => "Couldn't reach Grok. Try again in a minute.".to_owned(),
        Err(error) => {
            request.delete().await?;
            return Err(error.into());
        }
    };
    request.delete().await?;

    invalid!(grok => problem);
}

/// Close the request that a list answers. A list without an id is the bot's own, such as the daily one.
pub async fn answered(user: &User, request_id: Option<i64>, added: usize) -> laravel::Result<()> {
    let Some(id) = request_id else { return Ok(()) };
    if let Some(mut request) = user.word_requests().filter(WordRequest::id.eq(id)).first().await? {
        let added = request.added.unwrap_or(0) + added as i64;
        update!(request {
            answered_at: laravel::now(),
            added
        })
        .await?;
    }

    Ok(())
}

/// What the UI needs to offer a request and follow it.
pub async fn status(user: &User) -> laravel::Result<Value> {
    let last = user.word_requests().order_by(WordRequest::id.desc()).first().await?;

    Ok(json!({
        "connected": user.grok_webhook_url.is_some() && user.grok_webhook_key.is_some(),
        "last": last.map(|last| json!({
            "id": last.id,
            "topic": last.topic,
            "count": last.count,
            "added": last.added,
            "state": last.state(),
        })),
    }))
}

fn task(request: &WordRequest) -> String {
    let about = match &request.topic {
        Some(topic) => format!("about the topic in the \"topic\" field ({topic})"),
        None => "on a topic you choose from their progress".to_owned(),
    };

    format!(
        "Vocab's owner wants {} new terms {about}. In the Vocab connector, call get-progress first and avoid every term it lists. \
         Then call add-terms once with request_id {}, under the matching name from its topics list if there is one. \
         Give every term a definition, an effect, two situations, an example prompt and a weak_prompt, a picture if the term is something you can see, \
         and a source where you have one. \
         Then, if you can generate images, make one for each term that can be seen and send it with add-image.",
        request.count, request.id
    )
}
