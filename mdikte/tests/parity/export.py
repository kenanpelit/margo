#!/usr/bin/env python3
"""Copy Dikte's prompts and word lists into mdikte, letter by letter.

    python3 mdikte/tests/parity/export.py ~/Work/kod/dikte

They are data, hundreds of lines of it in two languages, and are taken over as
they stand; only the program's name in them changes.
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, sys.argv[1])

from dikte import config, dictionary, profiles, selection  # noqa: E402

PROMPTS = {
    "cleanup": "CLEANUP_PROMPT", "file": "FILE_CLEANUP_PROMPT", "meeting": "MEETING_PROMPT",
    "assistant": "ASSISTANT_PROMPT", "keep-language": "KEEP_LANGUAGE",
    "glossary-rule": "GLOSSARY_RULE", "timestamp-rule": "TIMESTAMP_RULE",
    "speaker-rule": "SPEAKER_RULE", "participants-rule": "PARTICIPANTS_RULE",
}
PROFILE_PROMPTS = {
    "style-rule": "STYLE_RULE", "translation-rule": "TRANSLATION_RULE",
    "translation-overrides": "TRANSLATION_OVERRIDES", "translate-only": "TRANSLATE_ONLY",
}
WORDS = {
    "common": dictionary.COMMON, "everyday": dictionary.EVERYDAY, "fillers": dictionary.FILLERS,
    "german": dictionary._GERMAN, "german-shared": dictionary._GERMAN_SHARED,
    "browsers": profiles.BROWSERS, "browser-words": profiles._BROWSER_WORDS,
    "two-part-suffixes": profiles._TWO_PART_SUFFIXES,
    "informal": profiles._INFORMAL, "formal": profiles._FORMAL,
}


def write(folder, name, text):
    path = ROOT / folder / f"{name}.txt"
    path.parent.mkdir(exist_ok=True)
    path.write_text(text, encoding="utf-8")


for module, table in ((config, PROMPTS), (profiles, PROFILE_PROMPTS)):
    for name, constant in table.items():
        for language in ("EN", "TR"):
            text = getattr(module, f"{constant}_{language}").replace("Dikte", "mdikte")
            write("prompts", f"{name}.{language.lower()}", text)
write("prompts", "selection", selection.SYSTEM_PROMPT.replace("Dikte", "mdikte"))
for name, words in WORDS.items():
    write("words", name, "\n".join(sorted(words)) + "\n")
print(sum(1 for _ in (ROOT / "prompts").iterdir()), "prompts,",
      sum(1 for _ in (ROOT / "words").iterdir()), "word lists")
