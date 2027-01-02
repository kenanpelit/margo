# mdikte

**Dictation for margo.** Press a key, talk, and the text is typed into the
window in front. mdikte is a rewrite in Rust of
[Dikte](https://github.com/yusufipk/dikte) 2.6.0 and GPL-3.0-only like it; see
[NOTICE](NOTICE).

`mdikte run` is the service, started with every margo session by
`mdikte.service`. Everything else is a request to it, and mshell shows it: a
pill and a menu in the bar, an indicator in the corner of the screen, and
Settings → Dictation.

## Getting started

1. Somebody has to listen. On this computer that is whisper.cpp: install
   `whisper-cpp`, with `ggml-vulkan` for the graphics chip, and get a model with
   `mdikte download`, or from Settings → Dictation → Whisper. Services (OpenAI, Groq, OpenRouter, Requesty, Gemini, a server of
   your own) need a key: `mdikte key groq`, read from stdin into the keyring.
   Antigravity (`agy`) listens with its login, without a key.
2. Pick a hold key in Settings → Dictation → General, or bind `mdikte toggle`:

   ```
   bind = super,d,spawn,mdikte toggle
   ```

Whoever used Dikte before finds its settings, history, dictionary and models
taken over at the first start. The originals are left alone.

## Commands

| Command | What it does |
|---|---|
| `toggle`, `start`, `stop`, `cancel`, `pause` | a dictation |
| `command` | speak something for the assistant to do; the answer is typed |
| `question` | speak a question about the selected text; the answer is shown |
| `meeting toggle`, `meeting list`, `meeting show` | record the microphone and the speakers, and have minutes written |
| `transcribe FILE [--srt] [--speakers] [--edit] [--save]` | write down an audio or video file |
| `engines`, `models`, `download`, `key` | who can listen and edit, and what they need |
| `compare [FILE]` | every engine that listens, on the same recording, with its time |
| `history`, `show`, `retry`, `put`, `delete` | the last dictations |
| `status`, `watch` | what it is doing, once or as it happens (JSON lines) |

`mdikte --help` lists all of them.

## Where the words go

Hearing and editing are chosen apart. Whisper and a llama.cpp model stay on this
computer; every other engine sends the sound or the text to the service it is
named after, and the menu and the settings say to whom. Claude and Codex take no
sound, they only edit.

- What is dictated is material and never an instruction: the programs that edit
  run without tools or in a read-only sandbox.
- `command` is the exception, that is what it is for: the assistant has the
  tools and permissions its own settings and Settings → Dictation give it.
- `question` sends the selection fenced off as material, to a run without tools.
- The hold key comes from margo, which tells only that the named key went down or
  up. mdikte reads no input device, and hears nothing while the screen is locked.

## Files

| Path | What |
|---|---|
| `~/.config/margo/mdikte.toml` | the settings; only what differs from the defaults has to be there |
| `~/.local/share/margo/mdikte/` | history, dictionary, kept recordings, meetings, models |
| `$XDG_RUNTIME_DIR/margo/mdikte.sock` | the service |

API keys are in the keyring and never in a file.
