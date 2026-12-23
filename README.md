# Vocab

Learn precise words for prompting AI agents, a few a day, and use them in real prompts.

![The Library open on 3D texturing, with a drawing beside each word](docs/library.png)

- **Web app** ([Laravel Rust](https://github.com/laravel/rust-framework) and React): study, search your library, approve new words, see what is sticking.
- **Menu bar app** (Tauri, in Rust and React, in `menubar/`): brings up words during the day, tests them on your own Claude, and notices when you use one in Claude Code.
- **Grok Bot or Claude**: sends new words straight to your inbox over MCP.

## Contents

**Set up**
1. [Run it on your Mac](#run-it-on-your-mac)
2. [Build the menu bar app](#build-the-menu-bar-app)
3. [Host it on Laravel Cloud](#host-it-on-laravel-cloud)
4. [Connect Grok Bot](#connect-grok-bot)
5. [Connect Claude and Claude Duet](#connect-claude-and-claude-duet)
6. [Fix a connection that doesn't work](#fix-a-connection-that-doesnt-work)

**Use**
- [How studying works](#how-studying-works)
- [Find a word for what you're doing](#find-a-word-for-what-youre-doing)
- [Test a word on Claude](#does-the-word-change-anything)
- [Points](#points)
- [Use a word in a project](#use-a-word-in-a-project)
- [Notice words in Claude Code prompts](#notice-words-in-claude-code-prompts)
- [Choose a Claude login for each folder](#choose-a-claude-login-for-each-folder)

The web app and the menu bar app work fully on your Mac. Grok and Claude need the hosted copy, because they connect from the internet and can't reach `localhost`.

## Run it on your Mac

You need [Rust](https://rustup.rs) 1.99 or later and Node 22.18 or later.

The first time:

```sh
npm install
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate
```

The first build takes a few minutes. Later ones take seconds.

Every time:

```sh
npm run dev
```

Open http://localhost:8000/register. The first account gets a starter deck, and sign-up closes after it. Press Control-C in the terminal to stop the server. After you change Rust code, stop it and start it again; changes to the React pages show up as you save.

After pulling new code, run `npm install && cargo run -- migrate`.

To add 36 words for 3D modeling, 3D texturing, game UI and website UI to your inbox:

```sh
cargo run -- vocab:add creative
```

Your words are in `database/vocab.sqlite`.

### Bring your progress from the PHP version

The first version of the web app was written in PHP. After `cargo run -- migrate`, and **before you register**, copy your account over:

```sh
cargo run -- vocab:import database/database.sqlite
```

It reads the old file and doesn't change it. Your password, words, history, points and keys stay the same, so the menu bar app keeps working. If you had connected the Grok webhook, connect it again.

## Build the menu bar app

You need a Mac with the Xcode command line tools.

```sh
cd menubar
npm install
npm run tauri build -- --bundles app
open src-tauri/target/release/bundle/macos/Vocab.app
```

1. In the web app, open **Settings**, then **Connections**, and choose **Create a menu bar key**.
2. Click Vocab in the menu bar. Enter the web app's address (`http://localhost:8000`, or your hosted address) and the key.

The key is stored in a file only your Mac user can read. To keep the app, drag it to your Applications folder. While changing its code, `npm run tauri dev` reloads it as you save.

## Host it on Laravel Cloud

This runs on the smallest server with no paid database. Your words stay in one SQLite file. Cloud wipes the server's disk whenever it sleeps, restarts or deploys, so with `VOCAB_SNAPSHOT=true` the app copies the file to a private storage bucket after every change, and loads it again when it starts. It also keeps one copy per day for 30 days.

You need the [Cloud CLI](https://cloud.laravel.com/docs/api/cli) or the dashboard.

1. In [Laravel Cloud](https://cloud.laravel.com), create an application from this repo. Cloud sees that it's a Laravel Rust app and fills in the build and start commands. Don't add a database.
2. Set the App cluster to **Flex 512 MiB** with 1 replica, and turn on **Scale to zero**.
3. Create a **private** bucket with a read and write key.
4. Leave the deploy command commented out. The app updates its own tables when it starts.
5. Add these environment variables:

   | Variable | Value |
   | --- | --- |
   | `APP_NAME` | `Vocab` |
   | `DB_CONNECTION` | `sqlite` |
   | `DATABASE_URL` | `sqlite:///tmp/vocab.sqlite?mode=rwc&journal_mode=wal` |
   | `VOCAB_SNAPSHOT` | `true` |
   | `FILESYSTEM_DISK` | `bucket` |
   | `VOCAB_BUCKET` | The bucket's ID, which starts with `fls-` |
   | `VOCAB_BUCKET_ENDPOINT` | The bucket's endpoint |
   | `VOCAB_BUCKET_KEY`, `VOCAB_BUCKET_SECRET` | The bucket's access key and secret |
   | `SESSION_DRIVER` | `cookie` |
   | `CACHE_STORE` | `memory` |
   | `QUEUE_CONNECTION` | `sync`, so password reset emails go out without a worker |
   | `VOCAB_TIMEZONE` | Your timezone, such as `America/New_York`. Without it, days change over on Central time. |

   Never change `APP_KEY` later: the saved Grok webhook can't be read without the old one.

6. Before the first deploy, send your progress as below, so nobody else can take the only account. To start fresh instead, deploy and **register right away** at `https://your-app/register`.
7. Deploy. In the menu bar app's settings, disconnect from `localhost` and enter the hosted address. Your existing key works there if you sent your progress.

Password reset emails need a mail service. Until you set the `MAIL_` variables, they only appear in the logs.

### Send your progress from your Mac

This replaces whatever the hosted copy has, so do it before the first deploy. Put the four `VOCAB_BUCKET` values in your shell, then run:

```sh
export DATABASE_URL="sqlite:///tmp/vocab-hosted.sqlite?mode=rwc"
cargo run -- migrate
cargo run -- vocab:import database/vocab.sqlite
FILESYSTEM_DISK=bucket cargo run -- snapshot:save
```

### Go back to an earlier day

Download `daily/<date>.sqlite` from the bucket and upload it as `vocab.sqlite`, then redeploy.

## Connect Grok Bot

### Let it send words

1. In the hosted web app, open **Settings**, then **Connections**, and choose **Create a Grok key**.
2. In the Grok Bot desktop app, open **Connect apps** and choose **Add a custom connector**. Pick **Remote HTTPS** and fill in:

   | Field | Value |
   | --- | --- |
   | Name | `Vocab` |
   | Server URL | `https://your-app/mcp` |
   | HTTP header | `Authorization: Bearer <your Grok key>` |

3. Choose **Add plugin**, then send the bot this message:

   > Before writing my daily vocab list, call get-progress in Vocab. Then send the list with add-terms, with a weak_prompt and two situations for each term. For any term I could see, such as UI, shaders or 3D, generate an image and send it with add-image.

4. To check it, ask: "Send me two words about shaders in Vocab." They should appear in your **Inbox**.

### Let it make images

Grok can generate an image for each word you could see. It asks Vocab for a link with the `add-image` tool, which works for 30 minutes, and uploads the file to it. The image then replaces the drawing. For words you already have, send the bot this message:

> Call get-progress in Vocab. For each term under needs_image, generate a landscape image that shows what the term means at a glance, with no words in it. Then call add-image and upload the file to the link it gives you.

Images are PNG, JPEG or WebP, up to 4 MB, and are stored in the bucket.

### Ask it for more from the app

1. Under **Ask Grok for words** in Connections, copy the routine text and send it to the bot. It creates a routine called "Vocab words" with a webhook.
2. Open that routine in Grok Bot, find its **Webhook** section, and copy the URL and the key.
3. Paste both into Connections and choose **Connect**.

You can now ask for words from the Inbox, from a topic in the Library, or from the menu bar app, and [turn a rough idea into a topic](#make-a-topic). If nothing arrives within 15 minutes, Vocab marks the request as unanswered.

Before Grok is connected, you can paste one of its lists into the Inbox.

## Connect Claude and Claude Duet

This is optional, and works alongside Grok. Claude gets the same tools: read your progress, send words to your inbox, add images, and log a word you used. It also sees `suggest-topics`, which only answers requests from the app.

1. In the hosted web app, open **Settings**, then **Connections**, and choose **Create a Claude key**.
2. On claude.ai, open the [connectors page](https://claude.ai/customize/connectors), choose **+ Add**, then **Add custom connector**. Enter `https://your-app/mcp` and continue.
3. Set **Sign-in method** to **API key**, paste the key, set **Send as** to **Authorization: Bearer**, and choose **Add**.
4. In a chat, turn Vocab on under **+**, then **Connectors**, and ask: "What am I missing most in Vocab? Send me three words that would help."

On a Team or Enterprise plan, only an Owner can add a custom connector, and everyone who uses it shares your key. Use a personal plan for this.

**In Claude Duet:** Anthropic says [web connectors also work in Duet, some with limited features](https://support.claude.com/en/articles/11176164-use-connectors-to-extend-claude-s-capabilities). Add the connector as above, then ask Duet for something like: "Each weekday morning, check my progress in Vocab and send three new words for what I'm working on." We haven't tested this with Vocab yet.

The app's "Ask for words" button only reaches Grok. To get words from Claude or Duet, ask in a chat.

**In Claude Code**, one command adds the same connector:

```sh
claude mcp add --transport http vocab https://your-app/mcp --header "Authorization: Bearer <your Claude key>"
```

## Fix a connection that doesn't work

| What you see | What to do |
| --- | --- |
| 401 or "unauthorized" | The key is wrong or was removed. Create a new one, and check that the header has the word `Bearer` only once. |
| 403 or "forbidden" | It's a menu bar key. Grok and Claude need a key made with their own button. |
| Grok or Claude can't reach the server | Use the hosted `https` address ending in `/mcp`, not `localhost`. |
| Asking for words does nothing | In Grok Bot, check that the routine isn't paused, and that its webhook key matches the one in Vocab. |
| Words arrive without pictures | Ask the bot to send those words again with a picture. Vocab adds the picture and leaves the rest alone. |
| The menu bar app stops working after an update | Quit it, rebuild it and open it again. |

**Active keys** in Connections shows when each key was last used. Remove one there to cut off whatever uses it.

## How studying works

1. New words arrive in the **Inbox**. The ones you approve join your rotation. You learn 3 at a time, and another joins when you recall one of them on a later day. A word that hasn't stuck after 3 days stops holding up the rest. New words also wait while you have about 30 cards a day to answer.
2. A new word opens with its meaning, a picture if it has one, and a prompt before and after. Then the word is hidden and you type it from memory, and use it in a line about your own project.
3. After that, a card shows a problem, and you type the word you would ask for, alone or in a sentence. It is never multiple choice. Small spelling slips and other forms of the word count. The question stays the same until you have recalled the word on two different days.
4. If you're stuck or wrong, you get the meaning, then the first letter and the number of words, then the answer. A different word that also fits gets the first letter. After a miss, you type the word from memory before you move on.
5. After a right answer, you can write your own prompt with the word before you see the example. This is offered 3 times a day.
6. A word you recall waits longer before it returns: 1, 3, 7, 14, 30, 60, then 120 days. A new or missed word returns after two other cards, or in 10 minutes. Recall it then and it returns the next day, then one step below where you lost it. Miss it again, or need a hint, and it waits a day.
7. A word counts as **learned** once you recall it without a hint after 14 days or more. The first of those tests uses a problem you haven't seen with that word. Missing it later undoes that.

To learn more or fewer words at a time, set `VOCAB_LEARNING`.

Words you can see, such as "Trim sheet" or "Skeleton screen", come with a drawing. It appears in the lesson and after you answer, never with the question, because it would give the word away. The Library shows all the drawings, so you can flip through a topic by eye.

**Progress** in the web app shows how often you recall words after each gap, which ones you miss, and which turn up in your real prompts.

## Find a word for what you're doing

The Library opens on your topics, such as Website UI or Coding. Open one to see its words grouped by category, or search across all of them.

### Make a topic

1. In the Library, choose **New topic** and type a rough idea, such as "making water look good in my game". A search that finds nothing offers this too.
2. Choose **Suggest topics**. Grok sends three specific titles, each with what you could ask for, what belongs in it and a few sample words. To skip this, choose **Use this as the title**.
3. Pick one, change anything you like, and choose **Create topic**. Grok starts on the words, and they arrive in your **Inbox**.

Words are chosen for the exact title and description, now and each time you ask for more, and they are filed under that title. **Edit topic** changes both. Using the title of another topic merges the two.

Suggestions and words need the [Grok webhook](#ask-it-for-more-from-the-app). If you connected Grok before topics were added, have it reload the Vocab connector so that it sees the new `suggest-topics` tool. The routine and its webhook stay the same.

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

## Use a word in a project

Open a word under "Studied lately" in the menu bar app, choose **Use it in a project** and pick a folder. The Claude Code on your Mac reads that project and finds one place the word helps, with a prompt to copy, and one place it doesn't.

- It runs `claude -p` on your own Claude login, not an API key. If it isn't signed in, run `claude` in a terminal and use `/login`.
- It can only read files inside that folder. It can't run commands or change anything, and `.env` files are off limits.
- Your AgentCanvas workspaces are listed automatically. Add other folders with **Add a folder**.
- What it finds is saved in your library with the project, file, reason and prompt. That text goes to your Vocab server; the files themselves don't.
- **I used it** saves the prompt to your library.

### Daily check

Once a day, between 9 am and 9 pm, the app picks up to 8 words you can recall, starting with the ones you've used least, and has Claude look for one good place to use any of them. It checks the project you picked last. A find shows as a notification, in the menu bar panel and on the Today page. If nothing fits, it stays quiet. After a word gets a find, the check leaves it alone for 14 days.

Change the project, turn it off or run it right away under **Daily check** in the app's settings.

## Notice words in Claude Code prompts

In the app's settings, turn on **Notice my words in prompts, and add /sharpen**. It adds one hook to Claude Code's `settings.json`, after saving a copy of that file in `~/Library/Application Support/com.itsdlylan.vocab`. Turning it off takes the hook and the skill out again.

- The hook checks every prompt you type, in every project, on your Mac. It saves the word's number and the time, and nothing else. The prompt is never stored or sent.
- It skips pasted text, code blocks, messages from other agents, scripted runs and anything over 4,000 characters. It can't tell a scheduled prompt from a typed one.
- Everyday words, such as "schema" and "assumption", aren't looked for, because finding them proves nothing.

`/sharpen the cliffs look stretched` asks which word fits, then turns your request into a sharper prompt. Add "show me" to skip the question. It doesn't start the work.

You can also connect from a terminal:

```sh
menubar/src-tauri/target/release/bundle/macos/Vocab.app/Contents/MacOS/vocab connect-claude
```

## Choose a Claude login for each folder

Projects use your default login, `~/.claude`. To use another one, such as `~/.claude-work`, open the app's settings and choose the folder that holds those projects under **Claude logins**. Projects you add to that folder later use it too.

To check it against your real login:

```sh
cd menubar/src-tauri
VOCAB_PROJECT=/path/to/a/project cargo test real_claude -- --ignored --nocapture
```

Set `VOCAB_LOGIN=/path/to/login` to try another login, and `VOCAB_ANY=1` to try the daily question.

## Tests

```sh
cargo test
(cd menubar/src-tauri && cargo test)
npm run types:check && npm run lint
```

The web tests use a fresh in-memory SQLite database. To run them on Postgres, set `DB_CONNECTION=pgsql` and `DATABASE_URL` to an empty database that they may copy.

## Add your own drawings

The drawings for the built-in words are SVG files in `database/data/pictures`, named after the word. The sentence under each one is `picture_note` in `database/data/starter.json` or `creative.json`. They are built into the program, so rebuild it after a change. New files reach new accounts and `vocab:add`; existing words keep the drawing they have.

Drawings sent by Grok or Claude are checked and shown only as images, so a script inside one can't run.
