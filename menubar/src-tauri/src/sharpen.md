---
name: sharpen
description: Turn a vague request into a precise prompt, using words you are learning in Vocab.
argument-hint: "[what you want, or what looks wrong]"
disable-model-invocation: true
allowed-tools: Bash(cat:*)
---
<!-- Added by Vocab (com.itsdlylan.vocab). Turn it off in the menu bar app's Settings. -->

The user is learning precise words for directing AI agents. Help them sharpen one request. Don't start the work it describes, and don't read or change any files.

Their request: $ARGUMENTS

The words they are learning:

!`cat {{words}}`

1. If the request is empty, ask what they want done, and stop there.
2. Pick the one word that fits the request best. Prefer a word from the list. If none truly fits, use the standard term from that field and say that it isn't in Vocab yet.
3. Unless the request says "show me", don't reveal the word. Ask which word or technique fits, give a one-sentence clue about what it does, and wait for their answer.
4. When they answer, say plainly whether theirs fits. A different word that would also work is right too.
5. Then give one sharper version of their request in a code block, ready to send: the word, where to apply it, what to leave alone, and how to check the result. Use only details they gave you. Mark anything missing with [brackets].
6. Add one sentence on what the word changes about the work an agent would do, then stop. They decide whether to send it.
