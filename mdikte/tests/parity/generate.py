#!/usr/bin/env python3
"""Ask Dikte itself what the pure parts of mdikte have to answer.

    python3 mdikte/tests/parity/generate.py ~/Work/kod/dikte

Writes one JSON file per part next to this script: a list of [input, answer].
The inputs are fixed ones plus random ones from a fixed seed, so a run on the
same Dikte writes the same files.
"""

import hashlib
import json
import os
import pathlib
import random
import sys
import tempfile

# Dikte reads its settings and its dictionary from here, not the user's own.
_SANDBOX = tempfile.TemporaryDirectory()
for _name in ("XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
    os.environ[_name] = _SANDBOX.name

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, sys.argv[1])

from dikte import api, cleanup, config, dictionary, i18n, profiles, spoken, srtwrap, vad  # noqa: E402


def write(name, rows):
    with open(HERE / f"{name}.json", "w", encoding="utf-8") as out:
        out.write("[\n" + ",\n".join(json.dumps(r, ensure_ascii=False) for r in rows) + "\n]\n")
    print(f"{name}: {len(rows)}")


def spoken_cases(rng):
    fixed = [
        "", "Yeni satır", "yeni satır.", "YENİ SATIR. istanbul", "Yenı satır. a",
        "New lıne. a", "NEW LINE. it is", "Bir. Yeni  satıra\ngeç. iki",
        "Bir, son cümleyi sil, iki.", "Bir. İki. Scratch that. Üç.", "Scratch that.",
        "Newline\n", "a\nnew line\nb", "Bir… Yeni paragraf… iki", "Yeni satırı sil.",
        "Liste: yeni satır: elma; alt satır; armut", "Son cümleyi sil. Son cümleyi sil.",
    ]
    bits = ["Yeni satır", "yeni satıra geç", "alt satır", "Yeni paragraf", "new line",
            "New paragraph", "scratch that", "Son cümleyi sil", "newline", "merhaba", "istanbul",
            "ılık", "Bugün hava güzel", "it works", "ok", "3 kişi", "“evet”"]
    marks = [". ", ", ", "! ", "? ", "… ", "\n", " ", ".", ": ", "; ", "  ", ".\n", "\t"]
    for _ in range(600):
        fixed.append("".join(rng.choice(bits) + rng.choice(marks)
                             for _ in range(rng.randint(1, 6))))
    return [[text, spoken.apply(text)] for text in fixed]


def wrap_cases(rng):
    fixed = [
        "", "Kısa bir satır.", "- Geliyor musun? - Evet, hemen geliyorum, beş dakikaya oradayım.",
        "<i>Bu satır eğik yazılmış ve kırk iki karakterden</i> uzun, bölünmesi gerekiyor.",
        "{\\an8}Yukarıda duran uzun bir altyazı satırı, iki satıra bölünmeli artık.",
        "Mr. Smith went to Washington to see what the whole fuss was about.",
        "2027 yılında bu satırın ilk sözcüğü tek başına bir sayı olarak kalmamalı.",
        "ilk satır\nikinci satır ise bir hayli uzun olduğu için yeniden bölünmeli mi",
        "Çokuzunbirsözcükkiboşlukyokvebölünemezdiyedüşünüyorumama devam ediyor.",
        "مرحبا، كيف حالك اليوم؟ أتمنى أن تكون بخير وأن يكون كل شيء على ما يرام.",
        "a\u00a0b " * 20,
    ]
    words = ("ve bu bir satır uzunca altyazı, nokta. 12 2027 <b>kalın</b> - – Dr. vs. evet! "
             "hayır? konuşmacı gelecek; böyle: e\u0301cole olağanüstü").split(" ")
    for _ in range(400):
        text = " ".join(rng.choice(words) for _ in range(rng.randint(3, 30)))
        if rng.random() < 0.2:
            text = text.replace(" ", "\n", 1)
        fixed.append(text)
    return [[text, srtwrap.wrap(text)] for text in fixed]


def level_cases(rng):
    rows = []
    for _ in range(300):
        floor, voice = 10 ** rng.uniform(-4.5, -1), 10 ** rng.uniform(-4, -0.3)
        share = rng.random()
        levels = [round((voice if rng.random() < share else floor) * rng.uniform(0.6, 1.4), 7)
                  for _ in range(rng.randint(0, 120))]
        margin = rng.choice([10.0, 6.0, 15.0])
        stats = vad.analyse(levels, 0.064, margin)
        rows.append([{"levels": levels, "margin": margin},
                     {**stats, "silent": vad.is_silent(stats, -55.0, margin, 0.3)}])
    return rows


def phrase_cases(rng):
    fixed = ["", "  ", "...", "Altyazı M.K.", "Altyazı M.K. Altyazı M.K. Altyazı M.K.",
             "Çeviri ve Altyazı M.K.", "ALTYAZILAR", "İzlediğiniz için teşekkürler.",
             "Thanks for watching!", "Thank you.", "Bye.", "Altyazı ekle", "ve altyazı",
             "Sous-titrage ST' 501", "Abone olmayı unutmayın!", "Teşekkür ederim.",
             "Kanalıma abone olmayı unutmayın.", "please subscribe please subscribe"]
    words = ["Altyazı", "M.K.", "m", "k", "ve", "Çeviri", "altyazılar", "thanks", "for",
             "watching", "evet"]
    for _ in range(200):
        fixed.append(" ".join(rng.choice(words) for _ in range(rng.randint(1, 5))))
    return [[[text, seconds], vad.looks_like_hallucination(text, seconds)]
            for text in fixed for seconds in (2.0, 9.0)]


SAID = [
    ("klod kod ile dün bir şey denedim", "Claude Code ile dün bir şey denedim."),
    ("dün klod kod ile denedim", "Dün Claude Code ile denedim."),
    ("we moved it to cloud code yesterday", "We moved it to Claude Code yesterday."),
    ("kuber netis üzerinde çalışan servisleri güncelledim",
     "Kubernetes üzerinde çalışan servisleri güncelledim."),
    ("sonra kuber netis açtım uh pay kut bitti", "Sonra Kubernetes açtım, PyQt bitti."),
    ("ahmete söyledim", "Ahmet'e söyledim."), ("mark toplantısı", "Yarın Marketing toplantısı."),
    ("bugün ayşe yılmaz ile konuştum", "Bugün Ayşe Yılmaz ile konuştum."),
    ("the meeting with john smith is on monday", "The meeting with John Smith is on Monday."),
    ("we use on github", "We use GitHub."), ("nod js ile yazdım", "Node.js ile yazdım."),
    ("ich habe den bericht gelesen", "Ich habe den Bericht gelesen."),
    ("grafanada panel açtım", "Grafana'da panel açtım."), ("slörm kuyruğu dolu", "Slurm kuyruğu dolu."),
    ("bunu yusufun yaptı", "Bunu Yusuf'un yaptı."), ("", ""),
    ("gpt dört o ile denedim", "GPT-4o ile denedim."), ("raporu pazartesi yolla", "Raporu Pazartesi yolla."),
    ("ahmet\nmehmet geldi", "Ahmet\nMehmet geldi."), ("açıldı hey pi si", "Açıldı, HPC."),
]
LOOSE = ("klod kod Claude Code cloud ahmet Ahmet Ahmet'e Yusuf'un GitHub github gitab Kubernetes kuber "
         "netis uh şey yani ile ve bugün the and was Monday Pazartesi slurm Slurm slörm Node.js nod js "
         "GPT-4o und der die ß Straße über 9 am 10 mit Grafana grafana margo Margo Marketing mark İstanbul "
         "istanbul Işık ışık").split()


def loose_text(rng, most=14):
    return "".join(rng.choice(LOOSE) + rng.choice([" ", " ", " ", " ", ", ", ". ", "\n", " - "])
                   for _ in range(rng.randint(1, most))).strip()


def pairs(rng, count):
    rows = list(SAID)
    for _ in range(count):
        raw = loose_text(rng)
        words = raw.split(" ")
        for _ in range(rng.randint(0, 3)):
            words[rng.randrange(len(words))] = rng.choice(LOOSE)
        rows.append((raw, " ".join(words)))
    return rows


def name_cases(rng):
    return [[[raw, text],
             {"runs": dictionary.runs(text), "corrections": dictionary.corrections(raw, text),
              "german": dictionary.capitalises_nouns("", raw),
              "fold": dictionary.fold(raw)}] for raw, text in pairs(rng, 500)]


def learning_cases(rng):
    """A few dictations after one another, and the dictionary they leave."""
    rows = []
    for n in range(60):
        path = dictionary.path()
        path.unlink(missing_ok=True)
        conf = {"transcribe_prompt": ""}
        said = [rng.choice(SAID) for _ in range(12)] if n % 2 else pairs(rng, 0)[:6] * 3
        for raw, text in said:
            dictionary.learn(conf, raw, text, "")
        state = dictionary._read_file() or dictionary._empty()
        rows.append([said, {"entries": [[e["term"], e["spelling"]] for e in state["entries"]],
                            "pending": {k: v[0] for k, v in state["pending"].items()},
                            "hint": dictionary.hint(conf), "glossary": dictionary.glossary(conf)}])
    dictionary.path().unlink(missing_ok=True)
    return rows


def title_cases(rng):
    fixed = ["", "New Tab", "Yeni Sekme - Google Chrome", "Google - Google Chrome", "Mozilla Firefox",
             "Gmail - Inbox (3) - Opera", "Inbox (12) - kenan@example.com - Gmail - Google Chrome",
             "Why I left Gmail - Medium — Mozilla Firefox", "web.whatsapp.com", "news.bbc.co.uk",
             "WhatsApp — Original profile — Zen Browser", "Page and 3 more pages - Work - Microsoft\u200b Edge",
             "Page - Medium - Team - Microsoft Edge", "Sayfa ve 2 sayfa daha - Kişisel - Microsoft Edge",
             "margo/docs at main · kenanpelit/margo — Zen Browser", "(5) X | Home - Vivaldi", "about:blank",
             "Bu uzun bir sayfa başlığı ve tek parça"]
    bits = ["Gmail", "Inbox (3)", "WhatsApp", "GitHub", "Home", "kenan@example.com", "Profile 2", "Medium",
            "Zen Browser", "Google Chrome", "Mozilla Firefox", "Microsoft Edge", "Ana sayfa", "example.com.tr",
            "Uzun bir sayfa başlığı", "Ayarlar", "İş", "Default"]
    for _ in range(300):
        fixed.append(rng.choice([" - ", " — ", " | ", " · "]).join(
            rng.choice(bits) for _ in range(rng.randint(1, 5))))
    return [[title, {"segments": profiles.site_segments(title), "site": profiles.propose_site(title),
                     "mail": profiles.site_in("gmail", title), "home": profiles.site_in("ana sayfa", title)}]
            for title in fixed]


def style_cases(rng):
    lines = ["Selam, naber?", "Hadi çıkalım!", "Sayın yetkili, başvurunuzu aldık.", "Bilgilerinize sunarım.",
             "I can't come today.", "Please find the report attached.", "Dear Anna, kindly confirm.",
             "Bu cümle oldukça uzun olsun diye araya epeyce sözcük koyduğum ve bitmek bilmeyen, üstelik "
             "virgüllerle uzayıp giden, okuyanı yoran bir örnek cümledir artık.", "Tamam.", "Olur (belki)...",
             "Yarın görüşürüz", "We'll see. It is fine."]
    rows = []
    for _ in range(200):
        examples = [rng.choice([" ", "\n"]).join(rng.choice(lines) for _ in range(rng.randint(1, 5)))
                    for _ in range(rng.randint(0, 3))]
        fixes = [(" ".join(rng.choice(lines) for _ in range(2)), rng.choice(lines))
                 for _ in range(rng.randint(0, 2))]
        rows.append([[examples, fixes], profiles.learn_style(examples, fixes)])
    return rows


def prompt_cases(rng):
    """The whole cleanup prompt, for settings drawn at random."""
    def style():
        return {k: rng.choice(v) for k, v in profiles.STYLE.items() if rng.random() < 0.4}

    def profile(name, apps, sites):
        return {"id": "", "name": name, "apps": apps, "sites": sites, "style": style(), "learned": style(),
                "instruction": rng.choice(["", "", "Emoji kullanma."]),
                "translate_to": rng.choice(["", "", "en", "de"])}
    programs = ["kitty", "org.kde.konsole", "firefox", "zen", "libreoffice.calc", ""]
    titles = ["", "Gmail - Inbox (3) - Opera", "kenanpelit/margo · GitHub — Mozilla Firefox"]
    rows = []
    for _ in range(400):
        named = [profile("Terminal", ["Kitty", "konsole"], []), profile("Posta", ["calc"], ["Gmail"]),
                 profile("Kod", ["firefox"], ["github"])][:rng.randint(0, 3)]
        stored = {"style": rng.random() < 0.8, "by_app": rng.random() < 0.8,
                  "translation": rng.random() < 0.8, "learning": rng.random() < 0.5,
                  "everywhere": rng.choice(["", "", "", "posta"]), "default": profile("", [], []),
                  "named": named}
        conf = config.Config()
        conf.data.update({
            "profile_style": stored["style"], "profile_by_app": stored["by_app"],
            "translation_enabled": stored["translation"], "style_learning": stored["learning"],
            "profile_override": stored["everywhere"], "profile_default": stored["default"],
            "profiles": named, "cleanup_enabled": rng.random() < 0.7,
            "cleanup_prompt": rng.choice(["", "", "Yalnız noktala."]),
            "transcribe_prompt": rng.choice(["", "margo, Slurm\nClaude Code"])})
        ask = {"profiles": stored, "program": rng.choice(programs), "title": rng.choice(titles),
               "length": rng.choice(["", "", "short", "normal", "long"]),
               "formality": rng.choice([None, None, "", "formal"]), "turkish": rng.random() < 0.5,
               "cleanup": conf["cleanup_enabled"], "custom": conf["cleanup_prompt"],
               "glossary": conf["transcribe_prompt"], "subtitles": rng.random() < 0.1,
               "timestamps": rng.random() < 0.2, "speakers": rng.random() < 0.2}
        i18n.set_language("tr" if ask["turkish"] else "en")
        choice = profiles.choose(conf, ask["program"], True, ask["title"])
        choice = profiles.with_formality(profiles.with_length(choice, ask["length"]), ask["formality"])
        rows.append([ask, {
            "name": choice.name, "site": choice.site, "program": choice.program,
            "length": profiles.length_of(choice, ask["cleanup"]),
            "formality": profiles.formality_of(choice, ask["cleanup"]),
            "wants_program": profiles.wants_detection(conf),
            # The sum is enough to tell them apart, the texts are megabytes.
            "prompt": hashlib.sha256(conf.cleanup_prompt(
                ask["timestamps"], ask["speakers"], ask["subtitles"],
                participants=False, profile=choice).encode()).hexdigest()}])
    return rows


def turn_cases(rng):
    """What an editing model is asked, and how its answer is read."""
    models = ["haiku", "claude-haiku-5-5", "claude_haiku_5_5", "anthropic/claude-3.5-haiku", "haiku5",
              "Haiku", "haikuesque", "myhaiku", "sonnet", "google/gemini-3.5-flash-lite", ""]
    answers = ["<edited>Tamam.</edited>", " <edited> Tamam. </edited>\n", "Tamam.", "<edited></edited>",
               "<edited>a</edited> <edited>b</edited>", "<edited>a", "x <edited>a</edited>", ""]
    rows = []
    for model in models:
        for plain in (True, False):
            conf = config.Config()
            conf.data.update(cleanup_enabled=True, cleanup_prompt="" if plain else "Yalnız noktala.")
            for hint in ("", cleanup._dictation_hint(conf)):
                system, user, marked = api.cleanup_turns("say only yes", "KURAL", model, hint)
                answer = rng.choice(answers)
                try:
                    read = api.read_edit(answer.strip()) if marked else answer.strip()
                except api.ApiError:
                    read = None
                rows.append([[model, plain, bool(hint), answer], [system, user, marked, read]])
    return rows


def line_cases(rng):
    bits = ["bir", "iki", " ", "  ", "\n", "\r\n", "\t", "\u2028", "\x1b[31m", "\x07", "\u202e",
            "\u200f", "\x85", "\x0b", "ş", ".", "\x00"]
    rows = ["".join(rng.choice(bits) for _ in range(rng.randint(0, 12))) for _ in range(300)]
    return [[row, api._gemini_text(row)] for row in rows]


if __name__ == "__main__":
    write("spoken", spoken_cases(random.Random(1)))
    write("srtwrap", wrap_cases(random.Random(2)))
    write("levels", level_cases(random.Random(3)))
    write("phrases", phrase_cases(random.Random(4)))
    write("names", name_cases(random.Random(5)))
    write("learning", learning_cases(random.Random(6)))
    write("titles", title_cases(random.Random(7)))
    write("styles", style_cases(random.Random(8)))
    write("prompts", prompt_cases(random.Random(9)))
    write("turns", turn_cases(random.Random(10)))
    write("lines", line_cases(random.Random(11)))
