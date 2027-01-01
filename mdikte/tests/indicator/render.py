#!/usr/bin/env python3
"""Draw every state of Dikte's indicator, to hold ours against.

    python3 mdikte/tests/indicator/render.py ~/Work/kod/dikte OUT [THEME] [LANGUAGE]

Nothing appears on the screen.
"""

import math
import os
import pathlib
import sys
import tempfile

# Dikte reads its settings from here, not the user's own.
_SANDBOX = tempfile.TemporaryDirectory()
for _name in ("XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
    os.environ[_name] = _SANDBOX.name
os.environ["QT_QPA_PLATFORM"] = "offscreen"
sys.path.insert(0, sys.argv[1])
OUT = pathlib.Path(sys.argv[2])
OUT.mkdir(parents=True, exist_ok=True)
THEME = sys.argv[3] if len(sys.argv) > 3 else "dracula"

from PyQt6.QtWidgets import QApplication  # noqa: E402

from dikte import config, i18n, overlay, profiles  # noqa: E402
from dikte.worker import Pipeline  # noqa: E402

app = QApplication([])
i18n.set_language(sys.argv[4] if len(sys.argv) > 4 else "en")
t = i18n.t
LEVELS = [0.02 + 0.5 * abs(math.sin(i * 0.9)) * (0.4 + 0.6 * i / 21) for i in range(22)]


def draw(name, show, **after):
    bar = overlay.Overlay(theme_name=THEME)
    show(bar)
    bar._anim.stop()
    for key, value in after.items():
        setattr(bar, key, value)
    app.processEvents()
    bar.grab().save(str(OUT / f"{name}.png"))
    print(f"{name:20} {bar.width()}x{bar.height()}")
    bar.dismiss()


def recording(length=None, formality="", asking=False, note="", paused=False):
    def show(bar):
        bar.offer_lengths(length, True, formality)
        bar.show_recording(asking)
        bar.push_level(0.4)
        bar.set_note(note)
        bar.set_paused(paused)
    return show


live = {"levels": LEVELS, "seconds": 67}
draw("recording", recording(), **live)
draw("recording-choices", recording("normal"), **live)
draw("recording-formal", recording("short", "formal"), **live)
draw("recording-paused", recording("normal", paused=True), **live)
draw("recording-hour", recording(), levels=LEVELS, seconds=3723)
draw("asking-note", recording(asking=True, note="Selected: 42 words, \u201cThe quick brown fox\u201d"), **live)
draw("opening", lambda bar: (bar.show_recording(), bar._set_opening(True)))
draw("meeting", lambda bar: bar.show_meeting(), levels=LEVELS, levels2=LEVELS[::-1], seconds=3723)
draw("busy", lambda bar: bar.show_busy(t("Transcribing…")))
conf = config.Config()
conf.data.update(translation_enabled=True, profile_default={"translate_to": "en"})
into = profiles.choose(conf, "", True, "")
draw("busy-translating", lambda bar: bar.show_busy(Pipeline._cleanup_stage(into)))
draw("busy-translating-picks", lambda bar: bar.show_busy(Pipeline._cleanup_stage(
    profiles.with_formality(profiles.with_length(into, "short"), "formal"))))
draw("busy-percent", lambda bar: bar.show_busy(
    t("{stage} {percent}%", stage=Pipeline._cleanup_stage(into), percent=40)))
draw("done", lambda bar: bar.show_done("Merhaba, bu bir deneme."))
draw("warning", lambda bar: bar.show_warning("The cleanup model returned an empty reply."))
draw("error", lambda bar: bar.show_error("Transcript came back empty."))
