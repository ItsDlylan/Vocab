# Vocab

Learn precise words for prompting AI agents, a few a day, and use them in real prompts.

- **Web app** (Laravel and React): study, search your library, approve new words, see what is sticking.
- **Menu bar app** (Rust and React, in `menubar/`): brings up words during the day, tests them on your own Claude, and notices when you use one in Claude Code.
- **Grok bot**: sends its daily lists straight to your inbox over MCP.

## How studying works

1. New words arrive in the **Inbox**. The ones you approve join your rotation, up to 5 new words a day. New words wait while you have about 30 cards a day to answer.
2. A card shows a problem, and you type the word you would ask for. It is never multiple choice. Small spelling slips and other forms of the word count. A different word that also fits gets a hint and a second try.
3. After a right answer, you can write your own prompt with the word before you see the example. This is offered 3 times a day.
4. A word you recall waits longer before it returns: 1, 3, 7, 14, 30, 60, then 120 days. A word you miss returns in 10 minutes, then the next day, then one step below where you lost it.
5. A word counts as **learned** once you recall it without a hint after 14 days or more. The first of those tests uses a problem you haven't seen with that word. Missing it later undoes that.

**Progress** in the web app shows how often you recall words after each gap, which ones you miss, and which turn up in your real prompts.

## Find a word for what you're doing

The Library opens on your topics, such as Website UI or Coding. Open one to see its words grouped by category, or search across all of them. If a topic has no words yet, search for it and ask Grok for some. Rename a topic to the name of another to merge the two.

## Does the word change anything?

To check, open a word under "Studied lately" in the menu bar app and choose **Test it on Claude**. Claude Haiku answers three versions of a request, three times each: the vague one, the same one with the word added, and the same one with the word's meaning written out. Claude Sonnet then counts the replies that do it, without knowing which version each came from and with the word hidden. Often the word and the plain description do equally well, because the word is the shorter way to say it.

Three replies each is a small sample. Running it again adds to the result and doesn't replace it. The judge reads what Claude wrote, so for 3D and visual words this tests the plan and not how it looks. A test is ten short requests on your Claude login.

Once a day, after your cards, you can also **steer Claude** with a line you wrote, against the vague request.

## Points

| For | Points |
| --- | --- |
| Using a word in a Claude Code prompt when Vocab hadn't shown it in the day before, once per word per day | 50 |
| Recalling a due word without a hint, a day or more after the last time | 10 |

Clicking **I used it**, writing practice prompts and running tests earn nothing, because they don't show that you remembered the word.

## Add more words

`php artisan vocab:add creative` sends 36 words for 3D modeling, 3D texturing, game UI and website UI to your inbox.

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
3. Tell the bot: "Before writing my daily vocab list, call get-progress in Vocab. Then send the list with add-terms, with a weak_prompt and two situations for each term."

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

Open a word under "Studied lately" in the menu bar app, choose **Use it in a project** and pick a folder. The Claude Code on your Mac reads that project and finds one place the word helps, with a prompt to copy, and one place it doesn't.

- It runs `claude -p` on your own Claude login, not an API key. If it isn't signed in, run `claude` in a terminal and use `/login`.
- It can only read files inside that folder. It can't run commands or change anything, and `.env` files are off limits.
- Your AgentCanvas workspaces are listed automatically. Add other folders with **Add a folder**.
- What it finds is saved in your library with the project, file, reason and prompt. That text goes to your Vocab server; the files themselves don't.
- **I used it** saves the prompt to your library.

#### Daily check

Once a day, between 9 am and 9 pm, the app picks up to 8 words you can recall, starting with the ones you've used least, and has Claude look for one good place to use any of them. It checks the project you picked last. A find shows as a notification, in the menu bar panel and on the Today page. If nothing fits, it stays quiet. After a word gets a find, the check leaves it alone for 14 days.

Change the project, turn it off or run it right away under **Daily check** in the app's settings.

### Notice words in Claude Code prompts

In the app's settings, turn on **Notice my words in prompts, and add /sharpen**. It adds one hook to Claude Code's `settings.json`, after saving a copy of that file in `~/Library/Application Support/com.itsdlylan.vocab`. Turning it off takes the hook and the skill out again.

- The hook checks every prompt you type, in every project, on your Mac. It saves the word's number and the time, and nothing else. The prompt is never stored or sent.
- It skips pasted text, code blocks, messages from other agents, scripted runs and anything over 4,000 characters. It can't tell a scheduled prompt from a typed one.
- Everyday words, such as "schema" and "assumption", aren't looked for, because finding them proves nothing.

`/sharpen the cliffs look stretched` asks which word fits, then turns your request into a sharper prompt. Add "show me" to skip the question. It doesn't start the work.

You can also connect from a terminal:

```sh
menubar/src-tauri/target/release/bundle/macos/Vocab.app/Contents/MacOS/vocab connect-claude
```

#### Claude logins

Projects use your default login, `~/.claude`. To use another one, such as `~/.claude-work`, open the app's settings and choose the folder that holds those projects under **Claude logins**. Projects you add to that folder later use it too.

To check it against your real login:

```sh
cd menubar/src-tauri
VOCAB_PROJECT=/path/to/a/project cargo test real_claude -- --ignored --nocapture
```

Set `VOCAB_LOGIN=/path/to/login` to try another login, and `VOCAB_ANY=1` to try the daily question.

## Tests

```sh
php artisan test
cd menubar/src-tauri && cargo test
```
