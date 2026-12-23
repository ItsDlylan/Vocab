//! The Model Context Protocol server that the Grok bot and Claude use to send words and read progress.

use laravel::prelude::*;
use laravel::url;
use laravel::validation::{Validate, ValidationError};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::images;
use crate::config::vocab::LEARNED_DAYS;
use crate::models::{Term, Topic, TopicOption, User};
use crate::services::term_inbox::{self, NewTerm};
use crate::services::{grok_bot, study, topics};

const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Vocab teaches its owner precise words for prompting AI agents. Before writing a new list, call get-progress so you can avoid terms they have and build on ones they miss. Send lists with add-terms; the owner approves each term before studying it. For words that can be seen, make an image with add-image. Call log-use only when the owner tells you they used a term in a real prompt.";

#[derive(Deserialize)]
struct Call {
    name: String,
    #[serde(default)]
    arguments: Option<Value>,
}

/// Answers one JSON-RPC message. Nothing is streamed, so every reply is plain JSON.
pub async fn handle(user: Authenticated<User>, Json(message): Json<Value>) -> laravel::Result<Response> {
    let method = message["method"].as_str();
    let (Some(method), Some(id)) = (method, message.get("id")) else {
        // Notifications have no id and get no answer.
        return Ok(match method {
            Some(_) => StatusCode::ACCEPTED.into_response(),
            None => Json(error(&Value::Null, -32600, "Send one JSON-RPC 2.0 request.")).into_response(),
        });
    };
    let params = &message["params"];

    let reply = match method {
        "initialize" => result(id, initialize(params)),
        "ping" => result(id, json!({})),
        "tools/list" => result(id, json!({ "tools": tools() })),
        "tools/call" => match serde_json::from_value::<Call>(params.clone()) {
            Ok(call) => match run(&user, &call).await? {
                Some(outcome) => result(id, content(outcome)),
                None => error(id, -32602, &format!("There is no tool named {}.", call.name)),
            },
            Err(_) => error(id, -32602, "Name the tool to call."),
        },
        _ => error(id, -32601, &format!("The method {method} is not available.")),
    };

    Ok(Json(reply).into_response())
}

fn result(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn content(outcome: Result<Value, String>) -> Value {
    let (text, failed) = match outcome {
        Ok(value) => (value.to_string(), false),
        Err(problem) => (problem, true),
    };

    json!({ "content": [{ "type": "text", "text": text }], "isError": failed })
}

fn initialize(params: &Value) -> Value {
    let asked = params["protocolVersion"].as_str();
    let version = VERSIONS
        .into_iter()
        .find(|version| Some(*version) == asked)
        .unwrap_or(VERSIONS[0]);

    json!({
        "protocolVersion": version,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": "Vocab", "version": env!("CARGO_PKG_VERSION") },
        "instructions": INSTRUCTIONS,
    })
}

/// What a tool returns: a result, or a problem for the model to read and fix.
type Outcome = Result<Value, String>;

/// Returns `None` if there is no such tool.
async fn run(user: &User, call: &Call) -> laravel::Result<Option<Outcome>> {
    let arguments = call.arguments.clone().unwrap_or_else(|| json!({}));

    Ok(Some(match call.name.as_str() {
        "add-terms" => match read::<AddTerms>(arguments).await? {
            Ok(input) => add_terms(user, input).await?,
            Err(problem) => Err(problem),
        },
        "suggest-topics" => match read::<SuggestTopics>(arguments).await? {
            Ok(input) => suggest_topics(user, input).await?,
            Err(problem) => Err(problem),
        },
        "get-progress" => Ok(get_progress(user).await?),
        "log-use" => match read::<LogUse>(arguments).await? {
            Ok(input) => log_use(user, input).await?,
            Err(problem) => Err(problem),
        },
        "add-image" => match read::<AddImage>(arguments).await? {
            Ok(input) => add_image(user, input).await?,
            Err(problem) => Err(problem),
        },
        _ => return Ok(None),
    }))
}

async fn read<T: DeserializeOwned + Validate + Sync>(arguments: Value) -> laravel::Result<Result<T, String>> {
    let input: T = match serde_json::from_value(arguments) {
        Ok(input) => input,
        Err(problem) => return Ok(Err(problem.to_string())),
    };

    match input.validate().await {
        Ok(()) => Ok(Ok(input)),
        Err(ValidationError::Failed(error)) => Err(error),
        Err(ValidationError::Invalid(errors)) => {
            let lines: Vec<String> = errors
                .errors()
                .into_iter()
                .flat_map(|(field, messages)| {
                    messages
                        .iter()
                        .map(move |message| format!("{field}: {message}"))
                        .collect::<Vec<_>>()
                })
                .collect();
            Ok(Err(lines.join("\n")))
        }
    }
}

#[laravel::input]
struct AddTerms {
    #[validate(required, max_length(120))]
    topic: String,
    #[validate(required, max_items(50))]
    terms: Vec<NewTerm>,
    request_id: Option<i64>,
}

async fn add_terms(user: &User, input: AddTerms) -> laravel::Result<Outcome> {
    if let Some(index) = input
        .terms
        .iter()
        .position(|term| term.situations.as_ref().is_none_or(|list| list.len() != 2))
    {
        return Ok(Err(format!("terms.{index}.situations: Give two situations.")));
    }

    let asked = grok_bot::topic_asked(user, input.request_id).await?;
    let topic = asked.unwrap_or(input.topic);
    let result = term_inbox::add(user, input.terms, Some(&topic), "grok", Term::INBOX).await?;
    grok_bot::answered(user, input.request_id, result.added.len()).await?;

    Ok(Ok(json!(result)))
}

#[laravel::input]
struct SuggestTopics {
    request_id: i64,
    #[validate(required, max_items(4))]
    topics: Vec<TopicOption>,
}

async fn suggest_topics(user: &User, input: SuggestTopics) -> laravel::Result<Outcome> {
    let count = input.topics.len();
    if !grok_bot::shaped(user, input.request_id, input.topics).await? {
        return Ok(Err(format!(
            "There is no topic idea with request_id {}.",
            input.request_id
        )));
    }

    Ok(Ok(json!({ "suggested": count })))
}

#[laravel::input]
struct AddImage {
    #[validate(required, max_length(120))]
    term: String,
}

/// Gives out a link to send the file to, because a tool call can't carry one.
async fn add_image(user: &User, input: AddImage) -> laravel::Result<Outcome> {
    let Some(term) = user
        .terms()
        .filter(Term::key.eq(Term::key_for(&input.term)))
        .first()
        .await?
    else {
        return Ok(Err(format!(
            "\"{}\" is not in the collection. Send it with add-terms first.",
            input.term
        )));
    };
    let link = url::temporary_signed_route(images::store, images::LINK_MINUTES.minutes(), term.id)?;

    Ok(Ok(json!({
        "term": term.term,
        "definition": term.definition,
        "upload_url": link,
        "how": format!("Within {} minutes, run: curl --fail-with-body -T image.png '<upload_url>'", images::LINK_MINUTES),
    })))
}

async fn get_progress(user: &User) -> laravel::Result<Value> {
    let terms = user.terms().order_by(Term::key).get().await?;
    let named = |status: &str, wanted: &dyn Fn(&Term) -> bool| -> Vec<&str> {
        terms
            .iter()
            .filter(|t| t.status == status && wanted(t))
            .map(|t| t.term.as_str())
            .collect()
    };
    let described = user.topics().order_by(Topic::name).get().await?;
    let described: Vec<Value> = described
        .iter()
        .map(|topic| json!({ "name": topic.name, "goal": topic.goal, "covers": topic.covers }))
        .collect();

    Ok(json!({
        "days_used_in_last_30": study::used_days(user).await?,
        "topics": topics::sorted_names(user).await?,
        "topic_details": described,
        "needs_image": terms
            .iter()
            .filter(|t| t.status != Term::SKIPPED && t.picture.is_some() && t.image.is_none())
            .map(|t| &t.term)
            .collect::<Vec<_>>(),
        "learned": named(Term::ACTIVE, &|t| t.held_days >= LEARNED_DAYS),
        "learning": named(Term::ACTIVE, &|t| t.level > Some(0) && t.held_days < LEARNED_DAYS),
        "missed_last_time": named(Term::ACTIVE, &|t| t.level == Some(0)),
        "not_started": named(Term::ACTIVE, &|t| t.level.is_none()),
        "waiting_for_approval": named(Term::INBOX, &|_| true),
        "skipped": named(Term::SKIPPED, &|_| true),
    }))
}

#[laravel::input]
struct LogUse {
    #[validate(required, max_length(120))]
    term: String,
    #[validate(max_length(5000))]
    prompt: Option<String>,
}

async fn log_use(user: &User, input: LogUse) -> laravel::Result<Outcome> {
    let key = Term::key_for(&input.term);
    let Some(term) = user
        .terms()
        .filter(Term::is_active() & Term::key.eq(key))
        .first()
        .await?
    else {
        return Ok(Err(format!("\"{}\" is not in the active collection.", input.term)));
    };
    study::report_use(&term, input.prompt.as_deref()).await?;

    Ok(Ok(
        json!({ "logged": term.term, "days_used_in_last_30": study::used_days(user).await? }),
    ))
}

fn tools() -> Value {
    let text = |description: &str| json!({ "type": "string", "description": description });
    let texts = |max: u8, description: &str| json!({ "type": "array", "maxItems": max, "items": { "type": "string" }, "description": description });

    json!([
        {
            "name": "add-terms",
            "title": "Add Terms",
            "description": "Send a vocabulary list to the inbox. Terms already in the collection are left as they are and reported as duplicates.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "topic": text("The kind of work the words are for, such as \"3D texturing\", \"Website UI\" or \"Game UI\". The owner browses by topic, so reuse a name from get-progress when one fits, and keep different kinds of work apart."),
                    "request_id": { "type": "integer", "description": "Required when this list answers a webhook request: the request_id it came with. Leave it out for your own daily lists." },
                    "terms": {
                        "type": "array",
                        "minItems": 1,
                        "maxItems": 50,
                        "items": {
                            "type": "object",
                            "properties": {
                                "term": text("The word or phrase, without formatting."),
                                "definition": text("One or two plain sentences."),
                                "effect": text("One sentence on what the term gets a model to do that the weak prompt does not. Name concrete behavior, such as \"Existence checks and a second-run test, instead of a warning not to run it twice.\""),
                                "situations": {
                                    "type": "array",
                                    "minItems": 2,
                                    "maxItems": 2,
                                    "items": { "type": "string" },
                                    "description": "Two different real problems that the term solves, one or two sentences each, for the owner to name the term from. Never use the term, or a form of it, in them."
                                },
                                "accept": texts(10, "Other forms and true synonyms that should count as naming the term."),
                                "also": texts(10, "Different terms that could also fit those problems, so naming one gets a second try."),
                                "picture": text("For a term you can see, such as one about UI, shaders, 3D, layout, motion or light: an SVG drawing of what it means, under 6,000 characters. Leave it out for abstract terms. Use <svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 320 180\">, a #22262a background, #eceeec and #8f989f for shapes, #ffe169 for the part that matters and #ff8a7a for what goes wrong. Two halves often work best: without the idea on the left, with it on the right, and a short label under each at font-size 10. No scripts, links or outside images. It is shown after the owner answers, until the term has an image from add-image. Sending a term they already have adds the picture if it has none."),
                                "picture_note": text("One or two plain sentences to remember the picture by."),
                                "prompt": text("An example prompt that uses the term."),
                                "weak_prompt": text("The vague way to ask for the same thing without knowing the term."),
                                "category": text("A group within the topic, such as \"Color\"."),
                                "source_title": { "type": "string" },
                                "source_url": text("An http or https link.")
                            },
                            "required": ["term", "definition", "situations", "prompt"]
                        }
                    }
                },
                "required": ["topic", "terms"]
            }
        },
        {
            "name": "suggest-topics",
            "title": "Suggest Topics",
            "description": "Answer a webhook request to turn the owner's rough idea into topics. The owner picks one, and its name becomes the title that words are generated from. Only call this with a request_id from such a request.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "request_id": { "type": "integer", "description": "The request_id that the webhook request came with." },
                    "topics": {
                        "type": "array",
                        "minItems": 1,
                        "maxItems": 4,
                        "items": {
                            "type": "object",
                            "properties": {
                                "name": text("The title: two to six plain words that say exactly what kind of work the words are for. At most 120 characters."),
                                "goal": text("One sentence on what the owner could ask an AI agent for after learning the words. At most 500 characters."),
                                "covers": text("One or two sentences on what belongs in the topic and what doesn't. At most 1,000 characters."),
                                "examples": texts(5, "Three to five terms it would teach that the owner doesn't have yet.")
                            },
                            "required": ["name", "goal", "covers", "examples"]
                        }
                    }
                },
                "required": ["request_id", "topics"]
            }
        },
        {
            "name": "add-image",
            "title": "Add Image",
            "description": "Get a one-time link for the image of a term the owner can see, such as one about UI, shaders, 3D, layout, motion or light. First generate a landscape image that shows what the term means at a glance: one clear subject, the effect exaggerated enough to remember, and no words in it, because it is a memory aid. Then call this and upload the file to the link. PNG, JPEG or WebP, up to 4 MB. Uploading again replaces the image. get-progress lists the terms that need one under needs_image.",
            "inputSchema": { "type": "object", "properties": { "term": text("A term already in the collection.") }, "required": ["term"] }
        },
        {
            "name": "get-progress",
            "title": "Get Progress",
            "description": "See which terms the owner has learned, is still learning, keeps missing, has not started or chose to skip, plus how often they use words for real the topics their words are filed under, and what the owner wants from the topics they described.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "log-use",
            "title": "Log Use",
            "description": "Record that the owner used a term in a real prompt. Only call this when they tell you so.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "term": { "type": "string" },
                    "prompt": text("The prompt they used it in, if they shared it.")
                },
                "required": ["term"]
            }
        }
    ])
}
