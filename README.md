# Vocab

Learn precise words for prompting AI agents, a few a day, and use them in real prompts.

- **Web app** (Laravel and React): study, search your library, approve new words.
- **Menu bar app** (Rust and React, in `menubar/`): the word of the moment on your Mac, with reminders.
- **Grok bot**: sends its daily lists straight to your inbox over MCP.

## How studying works

1. New words arrive in the **Inbox**. The ones you approve join your rotation, up to 5 new words a day.
2. A word you know waits longer before it returns: 1, 3, 7, 14, then 30 days. A word you miss returns in 10 minutes.
3. Every other review shows you the meaning and asks you to name the term.
4. The streak counts days on which you used a word in a real prompt, not days on which you opened the app.

## Run it locally

Needs PHP 8.2 or later, Composer and Node 20.19 or later.

```sh
composer install
npm install
cp .env.example .env
php artisan key:generate
touch database/database.sqlite
php artisan migrate
composer run dev
```

Open http://localhost:8000/register. The first account gets a starter deck, and sign-up closes after it.

## Deploy to Laravel Cloud

1. Create an application from this repo and attach a database.
2. Set the build command to `composer install --no-dev && npm ci && npm run build` and the deploy command to `php artisan migrate --force`.
3. Set `APP_NAME=Vocab` and, if you are not on Central time, `VOCAB_TIMEZONE`.
4. **Register right after the first deploy.** Until you do, anyone with the address could take the only account.

## Connect the Grok bot

The app has to be deployed first, because Grok needs an https address it can reach.

1. In the web app, open Settings, then Connections, and create a Grok key.
2. In Grok Bot, add a custom connector with the server URL and header shown there.
3. Tell the bot: "Before writing my daily vocab list, call get-progress in Vocab. Then send the list with add-terms, with a weak_prompt for each term."

### Ask for words from the app

In Settings, Connections, copy the routine text under "Ask Grok for words" and send it to your bot. Open the routine it makes, and paste its webhook URL and key back into Vocab. You can then ask for words from the Inbox or the menu bar app. They usually arrive within a few minutes.

Until then, paste a list into the Inbox.

## Build the menu bar app

On a Mac with [Rust](https://rustup.rs) and the Xcode command line tools:

```sh
cd menubar
npm install
npm run tauri dev     # try it
npm run tauri build   # makes Vocab.app in src-tauri/target/release/bundle/macos
```

Then create a menu bar key in Settings, Connections, and enter it in the app. The key is stored in a file only your Mac user can read.

### Use a word in a project

On a card in the menu bar app, choose **Use it in a project** and pick a folder. The Claude Code on your Mac reads that project and finds one place the word helps, with a prompt to copy, and one place it doesn't.

- It runs `claude -p` on your own Claude login, not an API key. If it isn't signed in, run `claude` in a terminal and use `/login`.
- It can only read files inside that folder. It can't run commands or change anything, and `.env` files are off limits.
- Your AgentCanvas workspaces are listed automatically. Add other folders with **Add a folder**.
- **I used it** saves the prompt to your library and counts toward your streak.

To check it against your real login:

```sh
cd menubar/src-tauri
VOCAB_PROJECT=/path/to/a/project cargo test real_claude -- --ignored --nocapture
```

## Tests

```sh
php artisan test
cd menubar/src-tauri && cargo test
```
