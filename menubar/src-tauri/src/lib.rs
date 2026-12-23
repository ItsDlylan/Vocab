mod claude;
mod config;
mod daily;
mod logins;
mod projects;
mod server;
mod trial;

use chrono::{Local, Timelike};
use config::Config;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use server::{Card, Server};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, Rect, WebviewWindow, WindowEvent};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

const PANEL: &str = "panel";
const TRAY: &str = "tray";
/// How often to ask the server what is due.
const POLL: Duration = Duration::from_secs(5 * 60);

struct AppState {
    config: Mutex<Config>,
    /// The card last seen, for the menu bar title.
    card: Mutex<Option<Card>>,
    panel: Mutex<PanelState>,
    /// The Claude run in progress, if any.
    claude: Mutex<Option<claude::Cancel>>,
    /// Held while the daily check runs.
    checking: Mutex<()>,
}

#[derive(Default)]
struct PanelState {
    hidden_at: Option<Instant>,
    /// Whether the panel was open when the mouse went down on the tray icon.
    open_on_press: bool,
}

#[derive(Serialize)]
struct Projects {
    all: Vec<projects::Project>,
    /// Path of the one to preselect; empty if none.
    last: String,
}

#[derive(Serialize, Deserialize)]
struct Settings {
    reminder_hours: i64,
    word_in_menu_bar: bool,
    launch_at_login: bool,
    server: String,
    daily: bool,
    /// Path of the project to check daily; empty if none is picked.
    project: String,
    /// What the last daily check said.
    #[serde(skip_deserializing)]
    last_check: String,
}

#[derive(Serialize)]
struct Logins {
    rules: Vec<logins::Rule>,
    /// Extra logins found on this Mac.
    available: Vec<PathBuf>,
}

/// Advice, plus why it couldn't be kept in the library, if so.
#[derive(Serialize)]
struct Found {
    #[serde(flatten)]
    advice: claude::Advice,
    unsaved: Option<String>,
}

/// A test result, plus why it couldn't be kept, if so.
#[derive(Serialize)]
struct Tested {
    #[serde(flatten)]
    trial: trial::Trial,
    unsaved: Option<String>,
}

fn state(app: &AppHandle) -> tauri::State<'_, AppState> {
    app.state::<AppState>()
}

fn server(app: &AppHandle) -> Result<Server, String> {
    let state = state(app);
    let config = state.config.lock().unwrap();
    if !config.connected() {
        return Err("Not connected yet.".into());
    }
    Ok(Server { url: config.server.clone(), key: config.key.clone() })
}

/// Remember the current card and show its term beside the tray icon (macOS only).
fn set_card(app: &AppHandle, card: Option<Card>) {
    *state(app).card.lock().unwrap() = card;
    refresh_title(app);
}

fn refresh_title(app: &AppHandle) {
    let title = {
        let state = state(app);
        let show = state.config.lock().unwrap().word_in_menu_bar;
        let card = state.card.lock().unwrap();
        // Don't give away the answer to a "name that term" card.
        card.as_ref().filter(|c| show && c.mode != "name").map(|c| c.term.clone())
    };
    if let Some(tray) = app.tray_by_id(TRAY) {
        let _ = tray.set_title(Some(title.unwrap_or_default()));
    }
}

/// Run a request off the main thread, then update the tray from its result.
async fn ask(app: AppHandle, request: impl FnOnce(Server) -> Result<Value, String> + Send + 'static) -> Result<Value, String> {
    let server = server(&app)?;
    let snapshot = tauri::async_runtime::spawn_blocking(move || request(server))
        .await
        .map_err(|e| e.to_string())??;
    set_card(&app, server::card(&snapshot));
    Ok(snapshot)
}

#[tauri::command]
async fn snapshot(app: AppHandle, extra: bool) -> Result<Value, String> {
    ask(app, move |s| s.snapshot(extra)).await
}

#[tauri::command]
async fn review(app: AppHandle, id: i64, knew: bool) -> Result<Value, String> {
    let result = ask(app.clone(), move |s| s.review(id, knew)).await?;
    // You are clearly here already, so push the next reminder back.
    mark_reminded(&app)?;
    Ok(result)
}

#[tauri::command]
async fn mark_used(app: AppHandle, id: i64, prompt: Option<String>) -> Result<Value, String> {
    ask(app, move |s| s.mark_used(id, prompt.as_deref())).await
}

#[tauri::command]
async fn ask_grok(app: AppHandle, topic: String, count: u8) -> Result<Value, String> {
    ask(app, move |s| s.ask_grok(&topic, count)).await
}

/// Check the address and key with a real request before saving them.
#[tauri::command]
async fn connect(app: AppHandle, server: String, key: String) -> Result<Value, String> {
    let server = Server::new(&server, &key)?;
    let trial = server.clone();
    let snapshot = tauri::async_runtime::spawn_blocking(move || trial.snapshot(false))
        .await
        .map_err(|e| e.to_string())??;
    {
        let state = state(&app);
        let mut config = state.config.lock().unwrap();
        config.server = server.url;
        config.key = server.key;
        config.save()?;
    }
    set_card(&app, server::card(&snapshot));
    Ok(snapshot)
}

#[tauri::command]
fn disconnect(app: AppHandle) -> Result<(), String> {
    {
        let state = state(&app);
        let mut config = state.config.lock().unwrap();
        config.server.clear();
        config.key.clear();
        config.save()?;
    }
    set_card(&app, None);
    Ok(())
}

#[tauri::command]
fn get_settings(app: AppHandle) -> Settings {
    let config = state(&app).config.lock().unwrap().clone();
    Settings {
        reminder_hours: config.reminder_hours,
        word_in_menu_bar: config.word_in_menu_bar,
        launch_at_login: app.autolaunch().is_enabled().unwrap_or(false),
        server: config.server,
        daily: config.daily,
        project: config.project,
        last_check: config.check.result,
    }
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    let known = list_projects(app.clone()).all.iter().any(|p| p.path == settings.project);
    {
        let state = state(&app);
        let mut config = state.config.lock().unwrap();
        config.reminder_hours = settings.reminder_hours;
        config.word_in_menu_bar = settings.word_in_menu_bar;
        config.daily = settings.daily;
        if known {
            config.project = settings.project;
        }
        config.save()?;
    }
    refresh_title(&app);
    let login = app.autolaunch();
    if settings.launch_at_login != login.is_enabled().unwrap_or(false) {
        if settings.launch_at_login { login.enable() } else { login.disable() }
            .map_err(|e| format!("Couldn't change the login item: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
fn open_web(app: AppHandle) -> Result<(), String> {
    let url = server(&app)?.url;
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_projects(app: AppHandle) -> Projects {
    let config = state(&app).config.lock().unwrap().clone();
    let mut all = projects::list(&config.projects, app.path().config_dir().ok().as_deref());
    for project in &mut all {
        let login = config.login_for(&project.path);
        project.login = login.map(|l| l.file_name().unwrap_or(l.as_os_str()).to_string_lossy().into_owned());
    }
    let last = if all.iter().any(|p| p.path == config.project) { config.project } else { String::new() };
    Projects { all, last }
}

/// Let the owner pick a folder. The panel hides while the picker has focus, so bring it back after.
#[tauri::command]
async fn add_project(app: AppHandle, window: WebviewWindow) -> Result<Projects, String> {
    if let Some(path) = pick_folder(&app, &window, "Choose a project folder").await? {
        let path = path.to_string_lossy().into_owned();
        let state = state(&app);
        let mut config = state.config.lock().unwrap();
        if !config.projects.contains(&path) {
            config.projects.push(path.clone());
        }
        config.project = path;
        config.save()?;
    }
    Ok(list_projects(app))
}

async fn pick_folder(app: &AppHandle, window: &WebviewWindow, title: &str) -> Result<Option<PathBuf>, String> {
    let picker = app.dialog().file().set_title(title);
    let picked = tauri::async_runtime::spawn_blocking(move || picker.blocking_pick_folder())
        .await
        .map_err(|e| e.to_string())?;
    let _ = window.show();
    let _ = window.set_focus();
    Ok(picked.and_then(|p| p.into_path().ok()))
}

#[tauri::command]
fn list_logins(app: AppHandle) -> Logins {
    let rules = state(&app).config.lock().unwrap().logins.clone();
    let available = app.path().home_dir().map(|home| logins::available(&home)).unwrap_or_default();
    Logins { rules, available }
}

/// Let the owner pick a folder whose projects should use this login.
#[tauri::command]
async fn add_login(app: AppHandle, window: WebviewWindow, claude: PathBuf) -> Result<Logins, String> {
    if !list_logins(app.clone()).available.contains(&claude) {
        return Err("That Claude login isn't on this Mac any more.".into());
    }
    if let Some(folder) = pick_folder(&app, &window, "Choose the folder that holds these projects").await? {
        let state = state(&app);
        let mut config = state.config.lock().unwrap();
        config.logins.retain(|r| r.folder != folder);
        config.logins.push(logins::Rule { folder, claude });
        config.save()?;
    }
    Ok(list_logins(app))
}

#[tauri::command]
fn remove_login(app: AppHandle, folder: PathBuf) -> Result<Logins, String> {
    {
        let state = state(&app);
        let mut config = state.config.lock().unwrap();
        config.logins.retain(|r| r.folder != folder);
        config.save()?;
    }
    Ok(list_logins(app))
}

/// Run the daily check without waiting for its time.
#[tauri::command]
async fn check_now(app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || daily::check(&app)).await.map_err(|e| e.to_string())?
}

/// Take the one slot for a Claude run the owner is waiting on.
fn begin(app: &AppHandle) -> Result<claude::Cancel, String> {
    let state = state(app);
    let mut running = state.claude.lock().unwrap();
    if running.is_some() {
        return Err("Claude is still busy with the last one. Give it a moment.".into());
    }
    Ok(running.insert(claude::Cancel::default()).clone())
}

/// Test a word on Claude: the vague prompt against the precise one.
#[tauri::command]
async fn test_word(app: AppHandle, term: claude::Term) -> Result<Tested, String> {
    let server = server(&app)?;
    // An empty folder of our own, so no project's instructions reach Claude.
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("empty");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let cancel = begin(&app)?;
    let result = tauri::async_runtime::spawn_blocking(move || {
        let trial = trial::run(&dir, &term, &cancel)?;
        let unsaved = server.trial(term.id, &trial).err();
        Ok(Tested { trial, unsaved })
    })
    .await;
    *state(&app).claude.lock().unwrap() = None;
    result.map_err(|e| e.to_string())?
}

/// Ask the local Claude Code where a term helps in a project, and where it doesn't.
#[tauri::command]
async fn find_use(app: AppHandle, project: String, term: claude::Term) -> Result<Found, String> {
    // Only folders on the list, so the page can't point Claude anywhere else.
    let Some(chosen) = list_projects(app.clone()).all.into_iter().find(|p| p.path == project) else {
        return Err("That project isn't on your list any more.".into());
    };
    let server = server(&app)?;
    let login;
    let cancel = begin(&app)?;
    {
        let state = state(&app);
        let mut config = state.config.lock().unwrap();
        login = config.login_for(&project);
        config.project = project.clone();
        config.save().unwrap_or_else(|e| eprintln!("vocab: {e}"));
    }
    let name = term.term.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let advice = claude::find_use(&project, login.as_deref(), &term, &cancel)?;
        let saved = advice.good_fit.as_ref().map(|fit| server.suggest(term.id, "asked", &chosen.name, fit));
        Ok(Found { advice, unsaved: saved.and_then(Result::err) })
    })
    .await;
    *state(&app).claude.lock().unwrap() = None;
    let result = result.map_err(|e| e.to_string())?;

    // It takes a while, so say when it's done if the panel was closed meanwhile.
    let hidden = app.get_webview_window(PANEL).is_some_and(|w| !w.is_visible().unwrap_or(true));
    if hidden && result.is_ok() {
        let body = "Claude looked through your project. Click Vocab in the menu bar to see.";
        let _ = app.notification().builder().title(format!("A place to use \"{name}\"")).body(body).show();
    }
    result
}

#[tauri::command]
fn cancel_find(app: AppHandle) {
    if let Some(cancel) = state(&app).claude.lock().unwrap().as_ref() {
        cancel.cancel();
    }
}

#[tauri::command]
fn hide_panel(window: WebviewWindow) {
    hide(&window);
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

fn hide(window: &WebviewWindow) {
    let _ = window.hide();
    state(window.app_handle()).panel.lock().unwrap().hidden_at = Some(Instant::now());
}

fn show(window: &WebviewWindow) {
    let _ = window.show();
    let _ = window.set_focus();
    let _ = window.emit("panel-opened", ());
}

/// Centre the panel under the tray icon, kept inside that icon's screen.
fn place_under(window: &WebviewWindow, icon: Rect) -> tauri::Result<()> {
    let at = icon.position.to_physical::<f64>(1.0);
    let monitors = window.available_monitors()?;
    let Some(screen) = monitors.iter().find(|m| {
        let (left, top) = (f64::from(m.position().x), f64::from(m.position().y));
        at.x >= left
            && at.x < left + f64::from(m.size().width)
            && at.y >= top
            && at.y < top + f64::from(m.size().height)
    }) else {
        return Ok(());
    };
    let scale = screen.scale_factor();
    let size = icon.size.to_physical::<f64>(scale);
    // The panel may still be on another screen, so rescale its width to this one.
    let width = f64::from(window.outer_size()?.width) / window.scale_factor()? * scale;
    let margin = 8.0 * scale;
    let left = f64::from(screen.position().x) + margin;
    let right = f64::from(screen.position().x) + f64::from(screen.size().width) - width - margin;
    let x = (at.x + size.width / 2.0 - width / 2.0).min(right).max(left);
    window.set_position(PhysicalPosition::new(x, at.y + size.height))
}

fn on_tray_event(app: &AppHandle, event: TrayIconEvent) {
    let TrayIconEvent::Click { button: MouseButton::Left, button_state, rect, .. } = event else {
        return;
    };
    let Some(window) = app.get_webview_window(PANEL) else { return };
    match button_state {
        // Pressing the icon can blur the panel, hiding it before the click ends.
        // Remember it was open so that the click closes it instead of reopening it.
        MouseButtonState::Down => {
            let visible = window.is_visible().unwrap_or(false);
            let state = state(app);
            let mut panel = state.panel.lock().unwrap();
            let just_hidden = panel.hidden_at.is_some_and(|t| t.elapsed() < Duration::from_millis(300));
            panel.open_on_press = visible || just_hidden;
        }
        MouseButtonState::Up => {
            let was_open = std::mem::take(&mut state(app).panel.lock().unwrap().open_on_press);
            if was_open {
                hide(&window);
            } else {
                let _ = place_under(&window, rect);
                show(&window);
            }
        }
    }
}

fn mark_reminded(app: &AppHandle) -> Result<(), String> {
    let state = state(app);
    let mut config = state.config.lock().unwrap();
    config.last_reminder = Local::now().timestamp();
    config.save()
}

/// One round of the background loop: see what is due, maybe remind.
fn poll(app: &AppHandle) -> Result<(), String> {
    let Ok(server) = server(app) else { return Ok(()) };
    let card = server::card(&server.snapshot(false)?);
    set_card(app, card.clone());

    let now = Local::now();
    let due = state(app).config.lock().unwrap().reminder_due(now.timestamp(), now.hour());
    let Some(card) = card.filter(|_| due) else { return Ok(()) };
    mark_reminded(app)?;

    let (title, body) = match card.mode.as_str() {
        "new" => (card.term, card.definition),
        "name" => ("Name that term".into(), card.definition),
        _ => (card.term, "Do you remember this one? Click Vocab in the menu bar to check.".into()),
    };
    app.notification().builder().title(title).body(body).show().map_err(|e| e.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window(PANEL) {
                show(&window);
            }
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            snapshot, review, mark_used, ask_grok, connect, disconnect, get_settings, save_settings, open_web, hide_panel,
            quit, list_projects, add_project, find_use, cancel_find, list_logins, add_login, remove_login, check_now, test_word
        ])
        .setup(|app| {
            // Menu bar only: no Dock icon, no app switcher entry.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            app.manage(AppState {
                config: Mutex::new(Config::load(&dir.join("config.json"))?),
                card: Mutex::default(),
                panel: Mutex::default(),
                claude: Mutex::default(),
                checking: Mutex::default(),
            });

            let quit = MenuItem::with_id(app, "quit", "Quit Vocab", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&quit])?;
            TrayIconBuilder::with_id(TRAY)
                .icon_templated(tauri::include_image!("icons/tray.png"))
                .tooltip("Vocab")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    if event.id() == "quit" {
                        app.exit(0);
                    }
                })
                .on_tray_icon_event(|tray, event| on_tray_event(tray.app_handle(), event))
                .build(app)?;

            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                // Being offline is normal for a laptop; the panel reports it when opened.
                if let Err(e) = poll(&handle) {
                    eprintln!("vocab: {e}");
                }
                daily::poll(&handle);
                std::thread::sleep(POLL);
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::Focused(false) = event {
                if let Some(panel) = window.app_handle().get_webview_window(window.label()) {
                    if panel.is_visible().unwrap_or(false) {
                        hide(&panel);
                    }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Vocab");
}
