//! The measures of the indicator: how wide it is, and where each part of it
//! stands. They are Dikte's, number by number (its `overlay.py`).

pub const BARS: usize = 22;
pub const HEIGHT: f64 = 48.0;
/// From the edges of the free part of the screen.
pub const MARGIN: f64 = 28.0;
/// From the left end to the words, or to the first bar.
pub const TEXT_LEFT: f64 = 46.0;

/// A line under a recording that says what came with it, and how many of them
/// there may be.
pub const NOTE_HEIGHT: f64 = 18.0;
const NOTE_LINES: usize = 2;
const MIN_WIDTH: f64 = 210.0;
const MAX_WIDTH: f64 = 460.0;
/// For a progress line that names two picks and a language.
const BUSY_WIDTH: f64 = 560.0;
/// On a screen too narrow for the whole of it.
const LEAST_MARGIN: f64 = 8.0;

/// The control in the bar. A click counts over the whole height of the bar.
pub const CHOICE_HEIGHT: f64 = 28.0;
/// On either side of a word, and the least a word's box takes.
const CHOICE_PAD: f64 = 8.0;
const CHOICE_WIDTH: f64 = 36.0;
/// From the recording's part to the control, and from there to the end.
const CHOICE_GAP: f64 = 6.0;
const CHOICE_EDGE: f64 = 8.0;
/// Between the lengths and the formality.
const STYLE_GAP: f64 = 12.0;
/// What the recording takes beside them, and keeps of that on a narrow screen.
const RIBBON: f64 = 162.0;
const LEAST_RIBBON: f64 = 130.0;
/// A bar of the ribbon, and the closest two may stand beside the choices.
pub const BAR_WIDTH: f64 = 2.6;
const BAR_STEP: f64 = 4.8;

/// The recording that is nearly full says so for this long.
const LAST_SECONDS: f64 = 30.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Recording,
    /// Recording a command for the assistant.
    Asking,
    Meeting,
    Busy,
    Done,
    Warning,
    Error,
}

impl Kind {
    pub fn live(self) -> bool {
        matches!(self, Kind::Recording | Kind::Asking | Kind::Meeting)
    }
}

/// What can be picked while a dictation is recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Length(&'static str),
    Formality(&'static str),
}

const LENGTHS: [(&str, &str); 3] = [("short", "Short"), ("normal", "Normal"), ("long", "Full")];
const FORMALITIES: [(&str, &str); 3] = [
    ("casual", "Casual"),
    ("neutral", "Neutral"),
    ("formal", "Formal"),
];

/// What is marked, by the names the service uses; empty for none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Marked {
    pub length: String,
    pub formality: String,
    /// The text goes through the built-in rules, which are what drops filler.
    pub built_in: bool,
}

impl Marked {
    pub fn has(&self, pick: Pick) -> bool {
        match pick {
            Pick::Length(key) => self.length == key,
            Pick::Formality(key) => self.formality == key,
        }
    }

    /// What `pick` does, for its tooltip. `inside` when the pointer is on the
    /// word itself: there a click on the marked formality takes it away.
    pub fn tip(&self, pick: Pick, inside: bool) -> &'static str {
        match pick {
            Pick::Length("short") => "Says the same in fewer words.",
            Pick::Length("normal") if !self.built_in => "Leaves the length as it comes out.",
            Pick::Length("normal") => "Drops filler and repetition.",
            Pick::Length(_) => "Drops filler only and does not shorten your phrasing.",
            Pick::Formality(_) if self.has(pick) && inside => "Click again to keep your own tone.",
            Pick::Formality("casual") => "Relaxed, like a message to a colleague.",
            Pick::Formality("neutral") => "Neither chatty nor stiff.",
            Pick::Formality(_) => "Like a professional email.",
        }
    }
}

/// Everything the indicator shows.
#[derive(Debug, Clone)]
pub struct Scene {
    pub kind: Kind,
    /// Nothing has come from the microphone for long enough to say so.
    pub opening: bool,
    pub paused: bool,
    pub message: String,
    /// The progress line that will follow this one. The bar is made wide enough
    /// for both, so that it changes once and not twice.
    pub next_line: String,
    pub note: String,
    pub levels: [f64; BARS],
    /// The other side of a meeting.
    pub others: [f64; BARS],
    pub seconds: f64,
    pub max_seconds: f64,
    /// None while nothing is offered.
    pub marked: Option<Marked>,
    pub hovered: Option<Pick>,
    /// Grows with every frame and turns what turns.
    pub phase: f64,
}

impl Scene {
    pub fn new(kind: Kind) -> Scene {
        Scene {
            kind,
            opening: false,
            paused: false,
            message: String::new(),
            next_line: String::new(),
            note: String::new(),
            levels: [0.0; BARS],
            others: [0.0; BARS],
            seconds: 0.0,
            max_seconds: 0.0,
            marked: None,
            hovered: None,
            phase: 0.0,
        }
    }

    /// Whether the choices are on the bar.
    pub fn choosing(&self) -> bool {
        self.kind == Kind::Recording && self.marked.is_some()
    }

    /// A recording that is held. Nothing else can be.
    pub fn held(&self) -> bool {
        self.paused && self.kind.live()
    }

    pub fn push(&mut self, level: f64) {
        push(&mut self.levels, level);
    }

    /// Yours and theirs.
    pub fn push_both(&mut self, [mine, theirs]: [f64; 2]) {
        push(&mut self.levels, mine);
        push(&mut self.others, theirs);
    }

    /// One frame on: the ribbon keeps moving through a pause in speech.
    pub fn tick(&mut self) {
        self.phase += 0.12;
        if self.kind.live() && !self.paused {
            let last = self.levels[BARS - 1];
            push(&mut self.levels, last * 0.72);
            if self.kind == Kind::Meeting {
                let last = self.others[BARS - 1];
                push(&mut self.others, last * 0.72);
            }
        }
    }

    /// The clock, and whether it is the time that is left: near the longest a
    /// recording can be it counts down, so that nobody is cut off in the middle
    /// of a sentence.
    pub fn clock(&self) -> (String, bool) {
        let seconds = self.seconds.max(0.0).floor();
        let left = self.max_seconds - seconds;
        if self.kind != Kind::Meeting
            && self.max_seconds > 0.0
            && left <= LAST_SECONDS.min(self.max_seconds / 3.0)
        {
            return (format!("-{}", clock(left.max(0.0))), true);
        }
        (clock(seconds), false)
    }
}

fn push(levels: &mut [f64; BARS], level: f64) {
    levels.rotate_left(1);
    levels[BARS - 1] = level;
}

fn clock(seconds: f64) -> String {
    let seconds = seconds as u64;
    let (minutes, seconds) = (seconds / 60, seconds % 60);
    match minutes / 60 {
        0 => format!("{minutes}:{seconds:02}"),
        hours => format!("{hours}:{:02}:{seconds:02}", minutes % 60),
    }
}

/// The sizes of text on the bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Font {
    Label,
    Note,
    Choice,
    /// A step heavier, for the one that is marked.
    Marked,
    Clock,
}

/// Says how wide a text comes out.
pub trait Ruler {
    fn width(&self, text: &str, font: Font) -> f64;
}

/// A word that can be clicked, and its place on the bar.
#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    pub pick: Pick,
    pub word: &'static str,
    pub left: f64,
    pub width: f64,
}

impl Segment {
    pub fn right(&self) -> f64 {
        self.left + self.width
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shape {
    pub width: f64,
    pub height: f64,
    pub margin: f64,
    /// How much of the bar the recording has.
    pub ribbon: f64,
    pub lengths: Vec<Segment>,
    pub formality: Vec<Segment>,
    /// The words stand closer than they would like to.
    pub squeezed: bool,
    pub note: Vec<String>,
}

fn measured(words: &[(&'static str, &'static str)], ruler: &dyn Ruler) -> Vec<(f64, f64)> {
    words
        .iter()
        .map(|(_, word)| {
            let room = ruler.width(word, Font::Marked);
            (room, (room + 2.0 * CHOICE_PAD).max(CHOICE_WIDTH))
        })
        .collect()
}

impl Shape {
    /// For a screen with `room` pixels from side to side.
    pub fn of(scene: &Scene, ruler: &dyn Ruler, room: f64) -> Shape {
        let label = |text: &str| ruler.width(text, Font::Label);
        let mut shape = Shape {
            height: HEIGHT,
            margin: MARGIN,
            ..Shape::default()
        };
        if !scene.kind.live() {
            let words = label(&scene.message).max(label(&scene.next_line)) + 76.0;
            shape.width = words.clamp(MIN_WIDTH, MAX_WIDTH);
            if scene.kind == Kind::Busy {
                let wide = words.min(BUSY_WIDTH).min(room - 2.0 * MARGIN);
                shape.width = shape.width.max(wide);
            }
            shape.width = shape.width.ceil();
            shape.ribbon = shape.width;
            return shape;
        }

        // A meeting runs long enough to need an hours field.
        let hours = if scene.kind == Kind::Meeting {
            24.0
        } else {
            0.0
        };
        let mut width = MIN_WIDTH + hours;
        if scene.choosing() {
            // Always the room the opening line needs, so that the choices do
            // not move once the sound arrives, which is just when somebody may
            // be aiming at one.
            width = RIBBON.max(label(OPENING_SHORT) + 48.0);
        } else if scene.opening {
            width = width.max((label(OPENING) + 76.0).min(MAX_WIDTH));
        }
        if !scene.note.is_empty() {
            shape.note = note_lines(&scene.note, ruler);
            let widest = shape
                .note
                .iter()
                .map(|line| ruler.width(line, Font::Note))
                .fold(0.0, f64::max);
            width = width.max((widest + 32.0).min(MAX_WIDTH));
            shape.height += NOTE_HEIGHT * shape.note.len() as f64;
        }
        shape.width = width.ceil();
        shape.ribbon = shape.width;
        if scene.choosing() {
            shape.place_choices(ruler, room);
        }
        shape
    }

    /// Put the choices beside the recording. Never wider than the screen: the
    /// formality gives way first, then the space beside the bar, then the
    /// ribbon, and the space around the words before the words.
    fn place_choices(&mut self, ruler: &dyn Ruler, room: f64) {
        let lengths = measured(&LENGTHS, ruler);
        let formality = measured(&FORMALITIES, ruler);
        let total = |words: &[(f64, f64)]| words.iter().map(|(_, width)| width).sum::<f64>();
        let bare = self.width + CHOICE_GAP + total(&lengths) + CHOICE_EDGE;
        let style = STYLE_GAP + total(&formality);
        let styled = bare + style <= room - 2.0 * LEAST_MARGIN;
        let style = if styled { style } else { 0.0 };
        let wanted = bare + style;
        self.margin = ((room - wanted) / 2.0).floor().clamp(LEAST_MARGIN, MARGIN);
        self.width = wanted.min(MIN_WIDTH.max(room - 2.0 * self.margin)).ceil();
        self.ribbon = (self.width - CHOICE_GAP - total(&lengths) - style - CHOICE_EDGE)
            .max(LEAST_RIBBON.min(self.width));

        let mut left = self.ribbon + CHOICE_GAP;
        let space = (self.width - CHOICE_EDGE - style - left).max(0.0);
        // A whole pixel of slack, for the rounding up of the width.
        self.squeezed = space + 1.0 < total(&lengths);
        let words: f64 = lengths.iter().map(|(word, _)| word).sum();
        let spare = ((space - words) / lengths.len() as f64).max(0.0);
        let scale = (space / words.max(1.0)).min(1.0);
        for ((key, word), (fits, width)) in LENGTHS.into_iter().zip(lengths) {
            let width = if self.squeezed {
                fits * scale + spare
            } else {
                width
            };
            self.lengths.push(Segment {
                pick: Pick::Length(key),
                word,
                left,
                width,
            });
            left += width;
        }
        if styled {
            left += STYLE_GAP;
            for ((key, word), (_, width)) in FORMALITIES.into_iter().zip(formality) {
                self.formality.push(Segment {
                    pick: Pick::Formality(key),
                    word,
                    left,
                    width,
                });
                left += width;
            }
        }
    }

    /// What a click at `x` picks, and whether it is on the word's own box. The
    /// first and the last reach past their boxes, the last one to the end of
    /// the bar: a pointer overshoots, and a click there can mean nothing else.
    /// The gap between the two groups goes half to each.
    pub fn pick_at(&self, x: f64) -> Option<(&Segment, bool)> {
        if self.lengths.is_empty() || !(self.ribbon..self.width).contains(&x) {
            return None;
        }
        let boxes = match self.formality.first() {
            Some(first) if x >= first.left - STYLE_GAP / 2.0 => &self.formality,
            _ => &self.lengths,
        };
        let found = boxes.iter().find(|s| x < s.right()).or(boxes.last())?;
        Some((found, (found.left..found.right()).contains(&x)))
    }

    /// (x of the first bar, distance between two, how many fit). All of them
    /// do, except beside the choices, where the oldest go rather than all of
    /// them running together.
    pub fn bars(&self, kind: Kind) -> (f64, f64, usize) {
        let choosing = !self.lengths.is_empty();
        // A meeting's clock carries an hours field.
        let clock = match kind {
            Kind::Meeting => 74.0,
            _ if choosing => 51.0,
            _ => 58.0,
        };
        let room = self.ribbon - clock - TEXT_LEFT;
        let count = if choosing {
            // The last one needs no gap after it.
            (((room - BAR_WIDTH) / BAR_STEP) as usize + 1).clamp(2, BARS)
        } else {
            BARS
        };
        let gap = (room - count as f64 * BAR_WIDTH) / (count - 1) as f64;
        (TEXT_LEFT, BAR_WIDTH + gap, count)
    }
}

pub const OPENING: &str = "Opening the microphone…";
const OPENING_SHORT: &str = "Mic opening…";

/// What is waited for, beside the turning arc. The choices leave it less room,
/// and on a narrow screen less than its shorter form needs.
pub fn opening_line(scene: &Scene, shape: &Shape, ruler: &dyn Ruler) -> &'static str {
    if !scene.choosing() {
        OPENING
    } else if TEXT_LEFT + ruler.width(OPENING_SHORT, Font::Label) <= shape.ribbon {
        OPENING_SHORT
    } else {
        "Opening…"
    }
}

/// The note broken at words to fit the widest indicator. The last line may
/// still run over, and is cut off when it is drawn: a selection's preview
/// stands at the end, so it is the part that gives way, never the count.
fn note_lines(note: &str, ruler: &dyn Ruler) -> Vec<String> {
    let fits = |line: &str| ruler.width(line, Font::Note) <= MAX_WIDTH - 32.0;
    let mut words = note.split_whitespace().peekable();
    let mut lines = Vec::new();
    while lines.len() < NOTE_LINES - 1 {
        let Some(first) = words.next() else {
            return lines;
        };
        let mut line = first.to_string();
        while let Some(word) = words.peek() {
            let longer = format!("{line} {word}");
            if !fits(&longer) {
                break;
            }
            line = longer;
            words.next();
        }
        lines.push(line);
    }
    let rest = words.collect::<Vec<_>>().join(" ");
    if !rest.is_empty() {
        lines.push(rest);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seven pixels a character, in every size.
    struct Plain;
    impl Ruler for Plain {
        fn width(&self, text: &str, _: Font) -> f64 {
            text.chars().count() as f64 * 7.0
        }
    }

    fn choosing() -> Scene {
        Scene {
            marked: Some(Marked::default()),
            ..Scene::new(Kind::Recording)
        }
    }

    #[test]
    fn a_plain_recording_is_as_wide_as_dikte_s() {
        let shape = Shape::of(&Scene::new(Kind::Recording), &Plain, 2560.0);
        assert_eq!((shape.width, shape.height), (210.0, 48.0));
        assert_eq!(shape.bars(Kind::Recording).2, BARS);
        let shape = Shape::of(&Scene::new(Kind::Meeting), &Plain, 2560.0);
        assert_eq!(shape.width, 234.0);
    }

    #[test]
    fn a_message_has_its_width_and_a_progress_line_may_be_longer() {
        let mut scene = Scene::new(Kind::Error);
        scene.message = "x".repeat(200);
        assert_eq!(Shape::of(&scene, &Plain, 2560.0).width, 460.0);
        scene.kind = Kind::Busy;
        assert_eq!(Shape::of(&scene, &Plain, 2560.0).width, 560.0);
        assert_eq!(Shape::of(&scene, &Plain, 500.0).width, 460.0);
        scene.message = "short".into();
        scene.next_line = "x".repeat(30);
        assert_eq!(Shape::of(&scene, &Plain, 2560.0).width, 286.0);
    }

    #[test]
    fn the_choices_stand_side_by_side_and_fill_the_bar() {
        let shape = Shape::of(&choosing(), &Plain, 2560.0);
        assert_eq!((shape.lengths.len(), shape.formality.len()), (3, 3));
        assert_eq!(shape.lengths[0].left, shape.ribbon + CHOICE_GAP);
        assert_eq!(shape.lengths[1].left, shape.lengths[0].right());
        let end = shape.formality[2].right() + CHOICE_EDGE;
        assert!((shape.width - end).abs() < 1.0, "{end} {}", shape.width);
        assert!(!shape.squeezed);
    }

    #[test]
    fn a_narrow_screen_loses_the_formality_first_and_then_space() {
        let wide = Shape::of(&choosing(), &Plain, 2560.0).width;
        let shape = Shape::of(&choosing(), &Plain, wide - 20.0);
        assert!(shape.formality.is_empty() && !shape.squeezed);
        let shape = Shape::of(&choosing(), &Plain, 300.0);
        assert!(shape.squeezed && shape.width <= 284.0, "{shape:?}");
        assert!(shape.lengths[2].right() <= shape.width);
    }

    #[test]
    fn a_click_reaches_past_the_ends_but_not_into_the_ribbon() {
        let shape = Shape::of(&choosing(), &Plain, 2560.0);
        let at = |x: f64| {
            shape
                .pick_at(x)
                .map(|(segment, inside)| (segment.pick, inside))
        };
        assert_eq!(at(shape.ribbon - 1.0), None);
        assert_eq!(at(shape.ribbon), Some((Pick::Length("short"), false)));
        let normal = &shape.lengths[1];
        assert_eq!(at(normal.left), Some((Pick::Length("normal"), true)));
        let gap = shape.lengths[2].right();
        assert_eq!(at(gap + 5.0), Some((Pick::Length("long"), false)));
        assert_eq!(at(gap + 7.0), Some((Pick::Formality("casual"), false)));
        let end = shape.width - 1.0;
        assert_eq!(at(end), Some((Pick::Formality("formal"), false)));
        assert_eq!(at(shape.width), None);
    }

    #[test]
    fn the_last_half_minute_counts_down() {
        let mut scene = Scene::new(Kind::Recording);
        scene.max_seconds = 300.0;
        for (seconds, clock, last) in [
            (67.9, "1:07", false),
            (269.9, "4:29", false),
            (270.0, "-0:30", true),
            (299.5, "-0:01", true),
            (301.0, "-0:00", true),
        ] {
            scene.seconds = seconds;
            assert_eq!(scene.clock(), (clock.to_string(), last));
        }
        scene.max_seconds = 30.0;
        scene.seconds = 15.0;
        assert_eq!(scene.clock(), ("0:15".to_string(), false));
        scene.kind = Kind::Meeting;
        scene.seconds = 3723.0;
        assert_eq!(scene.clock(), ("1:02:03".to_string(), false));
    }

    #[test]
    fn a_long_note_takes_two_lines() {
        let mut scene = Scene::new(Kind::Asking);
        scene.note = "word ".repeat(40);
        let shape = Shape::of(&scene, &Plain, 2560.0);
        assert_eq!((shape.note.len(), shape.height), (2, 84.0));
        assert_eq!(shape.width, 460.0);
    }

    #[test]
    fn a_ribbon_rests_while_it_is_held() {
        let mut scene = Scene::new(Kind::Recording);
        scene.push(1.0);
        scene.tick();
        assert_eq!(scene.levels[BARS - 2..], [1.0, 0.72]);
        scene.paused = true;
        scene.tick();
        assert_eq!(scene.levels[BARS - 2..], [1.0, 0.72]);
    }
}
