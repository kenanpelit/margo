//! The indicator in the corner of the screen while a dictation is recorded and
//! made into a text: the one Dikte has, drawn by the shell.
//!
//! One window for the whole shell, in a layer namespace of its own
//! (`mshell-dictation`). Clicks go through it, except while there is something
//! on it to pick.

mod paint;
mod palette;
mod shape;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use mdikte::config::Corner;
use mdikte::service::{State, Status};
use mshell_services::margo_service;
use relm4::gtk::prelude::{
    AccessibleExt, AccessibleExtManual, Cast, DisplayExt, DrawingAreaExt, DrawingAreaExtManual,
    EventControllerExt, GestureSingleExt, GtkWindowExt, ListModelExt, MonitorExt, NativeExt,
    SurfaceExt, WidgetExt,
};
use relm4::gtk::{cairo, gdk, glib};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use tokio::sync::broadcast::error::RecvError;

use crate::link::{self, Heard, Outcome};
use paint::{Leaving, Text, View};
use palette::Palette;
use shape::{Kind, MARGIN, Marked, Pick, Scene, Shape};

/// Between two frames. What moves does so on every second one.
const FRAME: Duration = Duration::from_millis(16);
/// How long a recording may go without sound before it says that the
/// microphone is still opening.
const OPENING_AFTER: Duration = Duration::from_millis(250);
/// How long a bar that could be clicked keeps its shape and its clicks once the
/// recording is over, and then takes to draw in. A click aimed at a word just
/// then would otherwise land in the window below and move its caret, right
/// before the text is put there.
const LET_GO_AFTER: Duration = Duration::from_millis(300);
const DRAW_IN: Duration = Duration::from_millis(150);
/// What is left of the choices until then.
const FADED: f64 = 0.45;
/// Frames between two looks for the screen in use: about four a second.
const FOLLOW_EVERY: u32 = 15;
const PREVIEW: usize = 48;

pub struct IndicatorModel {
    view: Rc<RefCell<View>>,
    area: gtk::DrawingArea,
    status: Box<Status>,
    /// The progress line that follows the recording under way.
    expected: String,
    began: Instant,
    /// When an outcome, or a note under a recording, goes.
    until: Option<Instant>,
    leaving: Option<Instant>,
    output: Option<String>,
    frames: u32,
    ticking: Option<glib::SourceId>,
}

#[derive(Debug)]
pub enum IndicatorInput {
    Frame,
    Press { x: f64, again: bool },
    Pointer(Option<f64>),
}

fn preview(text: &str) -> String {
    let line = text.replace('\n', " ");
    let short: String = line.chars().take(PREVIEW).collect();
    if short.len() < line.len() {
        short + "…"
    } else {
        line
    }
}

fn find_monitor(connector: &str) -> Option<gdk::Monitor> {
    let monitors = gdk::Display::default()?.monitors();
    (0..monitors.n_items())
        .filter_map(|i| monitors.item(i)?.downcast::<gdk::Monitor>().ok())
        .find(|m| m.connector().is_some_and(|c| c == connector))
}

/// The screen the user is on.
fn output_in_use() -> Option<String> {
    margo_service()
        .monitors
        .get()
        .iter()
        .find(|m| m.focused.get())
        .map(|m| m.name.get())
}

impl Component for IndicatorModel {
    type CommandOutput = Heard;
    type Input = IndicatorInput;
    type Output = ();
    type Init = ();
    type Root = gtk::Window;
    type Widgets = ();

    fn init_root() -> Self::Root {
        let window = gtk::Window::new();
        window.add_css_class("dictation-indicator-window");
        window.set_decorated(false);
        window.set_visible(false);
        window
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        root.init_layer_shell();
        root.set_namespace(Some("mshell-dictation"));
        root.set_layer(Layer::Overlay);
        // Beside the bars, and not over them.
        root.set_exclusive_zone(0);
        root.set_keyboard_mode(KeyboardMode::None);

        let area = gtk::DrawingArea::new();
        area.set_accessible_role(gtk::AccessibleRole::Status);
        root.set_child(Some(&area));
        let view = Rc::new(RefCell::new(View {
            scene: Scene::new(Kind::Done),
            shape: Shape::default(),
            colors: Palette::default(),
            repaint: true,
            leaving: None,
            cleared: None,
            on_right: false,
        }));
        let drawn = view.clone();
        area.set_draw_func(move |area, cr, width, _| {
            let text = Text::of(area);
            if std::mem::take(&mut drawn.borrow_mut().repaint) {
                drawn.borrow_mut().colors = Palette::of_widget(area);
            }
            if let Err(why) = paint::draw(cr, &drawn.borrow(), &text, f64::from(width)) {
                tracing::warn!("the dictation indicator could not be drawn: {why}");
            }
        });
        offer_clicks(&area, &view, &sender);

        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    let mut heard = link::subscribe();
                    let mut next = link::status().map(|status| Heard::Status(Some(status)));
                    loop {
                        if let Some(event) = next.take()
                            && out.send(event).is_err()
                        {
                            break;
                        }
                        next = match heard.recv().await {
                            Ok(event) => Some(event),
                            Err(RecvError::Lagged(_)) => Some(Heard::Status(link::status())),
                            Err(RecvError::Closed) => break,
                        };
                    }
                })
                .drop_on_shutdown()
        });

        ComponentParts {
            model: IndicatorModel {
                view,
                area,
                status: Box::default(),
                expected: String::new(),
                began: Instant::now(),
                until: None,
                leaving: None,
                output: None,
                frames: 0,
                ticking: None,
            },
            widgets: (),
        }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, root: &Self::Root) {
        match message {
            IndicatorInput::Frame => self.frame(root, &sender),
            IndicatorInput::Press { x, again } => self.press(x, again),
            IndicatorInput::Pointer(x) => self.pointer(x),
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            Heard::Status(status) => self.status(status.unwrap_or_default(), root, &sender),
            Heard::Level { level, seconds } => {
                let scene = &mut self.view.borrow_mut().scene;
                scene.push(level);
                scene.seconds = seconds;
            }
            Heard::Levels { levels, seconds } => {
                let scene = &mut self.view.borrow_mut().scene;
                if scene.kind == Kind::Meeting {
                    scene.push_both(levels);
                    scene.seconds = seconds;
                }
            }
            Heard::Answer(answer) => crate::answer::show(&answer),
            Heard::Notice { kind, text } => self.notice(kind, &text, root, &sender),
        }
    }
}

fn offer_clicks(
    area: &gtk::DrawingArea,
    view: &Rc<RefCell<View>>,
    sender: &ComponentSender<IndicatorModel>,
) {
    // On the press and not the release: the hand is back on its work sooner,
    // and a wrong word is put right by another click.
    let click = gtk::GestureClick::new();
    click.set_button(gdk::BUTTON_PRIMARY);
    let input = sender.input_sender().clone();
    click.connect_pressed(move |_, presses, x, _| {
        input.emit(IndicatorInput::Press {
            x,
            again: presses > 1,
        });
    });
    area.add_controller(click);

    let motion = gtk::EventControllerMotion::new();
    motion.set_propagation_phase(gtk::PropagationPhase::Capture);
    for enter in [true, false] {
        let input = sender.input_sender().clone();
        let tell = move |x: f64| input.emit(IndicatorInput::Pointer(Some(x)));
        if enter {
            motion.connect_enter(move |_, x, _| tell(x));
        } else {
            motion.connect_motion(move |_, x, _| tell(x));
        }
    }
    let input = sender.input_sender().clone();
    motion.connect_leave(move |_| input.emit(IndicatorInput::Pointer(None)));
    area.add_controller(motion);

    area.set_has_tooltip(true);
    let view = view.clone();
    area.connect_query_tooltip(move |_, x, _, _, tooltip| {
        let view = view.borrow();
        let Some(marked) = view.scene.marked.as_ref().filter(|_| view.scene.choosing()) else {
            return false;
        };
        let Some((segment, inside)) = view.shape.pick_at(f64::from(x)) else {
            return false;
        };
        tooltip.set_text(Some(marked.tip(segment.pick, inside)));
        tooltip.set_tip_area(&gdk::Rectangle::new(
            segment.left as i32,
            0,
            segment.width as i32,
            view.shape.height as i32,
        ));
        true
    });
}

impl IndicatorModel {
    // --- what the service says ---------------------------------------------

    fn status(&mut self, status: Box<Status>, root: &gtk::Window, sender: &ComponentSender<Self>) {
        let before = std::mem::replace(&mut self.status, status).state;
        let kind = self.view.borrow().scene.kind;
        let shown = root.is_visible();
        match self.status.state {
            State::Recording => {
                if before != State::Recording || !shown || kind == Kind::Meeting {
                    self.began = Instant::now();
                    self.until = None;
                    self.leaving = None;
                    let mut view = self.view.borrow_mut();
                    view.scene = Scene::new(if self.status.purpose.is_empty() {
                        Kind::Recording
                    } else {
                        Kind::Asking
                    });
                    view.scene.note.clone_from(&self.status.selected);
                    view.leaving = None;
                    view.cleared = None;
                }
                self.expected.clone_from(&self.status.next_stage);
                let scene = &mut self.view.borrow_mut().scene;
                scene.max_seconds = f64::from(self.status.max_seconds);
                scene.paused = self.status.paused;
                scene.opening &= self.status.opening;
                scene.marked = self.status.choices.as_ref().map(|choices| Marked {
                    length: choices.length.clone(),
                    formality: choices.formality.clone(),
                    built_in: choices.built_in,
                });
            }
            // It goes on for an hour, and everything else is shown over it.
            _ if self.status.meeting && !(shown && self.until.is_some()) => {
                if kind != Kind::Meeting || !shown {
                    self.until = None;
                    self.leaving = None;
                    let mut view = self.view.borrow_mut();
                    view.scene = Scene::new(Kind::Meeting);
                    view.leaving = None;
                    view.cleared = None;
                }
            }
            State::Busy => {
                // Something that went wrong with the one before is read first.
                if shown && self.until.is_some() && kind != Kind::Done {
                    return;
                }
                self.until = None;
                self.become_kind(Kind::Busy, self.status.stage.clone());
            }
            State::Idle => {
                if shown && (kind.live() || kind == Kind::Busy) {
                    self.conceal(root);
                }
                return;
            }
        }
        self.appear(root, sender);
    }

    fn notice(
        &mut self,
        outcome: Outcome,
        text: &str,
        root: &gtk::Window,
        sender: &ComponentSender<Self>,
    ) {
        let (kind, seconds) = match outcome {
            Outcome::Done => (Kind::Done, 2),
            Outcome::Warning => (Kind::Warning, 9),
            Outcome::Error => (Kind::Error, 6),
        };
        let until = Some(Instant::now() + Duration::from_secs(seconds));
        if self.status.state == State::Recording && root.is_visible() {
            // The next one is being spoken already. That the text has come can
            // be seen where it went; what went wrong is told under the ribbon.
            if outcome != Outcome::Done {
                self.view.borrow_mut().scene.note = text.replace('\n', " ");
                self.until = until;
                self.appear(root, sender);
            }
            return;
        }
        let message = match outcome {
            Outcome::Done => preview(text),
            _ => text.replace('\n', " "),
        };
        self.become_kind(kind, message);
        self.until = until;
        self.appear(root, sender);
    }

    /// Show something else than a recording. One that had choices lets go of
    /// them first.
    fn become_kind(&mut self, kind: Kind, message: String) {
        let mut view = self.view.borrow_mut();
        let marked = view.scene.marked.clone().filter(|_| view.scene.choosing());
        if let Some(marked) = marked {
            self.leaving = Some(Instant::now());
            view.leaving = Some(Leaving {
                across: view.shape.width,
                shape: view.shape.clone(),
                marked,
                opacity: FADED,
                drawing_in: false,
            });
        }
        let phase = view.scene.phase;
        view.scene = Scene::new(kind);
        view.scene.phase = phase;
        view.scene.message = message;
        if kind == Kind::Busy {
            view.scene.next_line.clone_from(&self.expected);
        }
    }

    // --- the window --------------------------------------------------------

    fn appear(&mut self, root: &gtk::Window, sender: &ComponentSender<Self>) {
        let settings = &self.status.indicator;
        let output = match settings.monitor.as_str() {
            named if find_monitor(named).is_some() => Some(named.to_string()),
            _ => output_in_use(),
        };
        let shown = root.is_visible();
        // It settles where it came up, unless it is to follow.
        if !shown || (settings.follow_pointer && output != self.output) {
            root.set_monitor(output.as_deref().and_then(find_monitor).as_ref());
            self.output = output;
        }
        self.place(root);
        if !shown {
            self.view.borrow_mut().repaint = true;
            root.set_visible(true);
        }
        self.take_clicks(root);
        self.say();
        self.area.queue_draw();
        if self.ticking.is_none() {
            let input = sender.input_sender().clone();
            self.ticking = Some(glib::timeout_add_local(FRAME, move || {
                input.emit(IndicatorInput::Frame);
                glib::ControlFlow::Continue
            }));
        }
    }

    fn conceal(&mut self, root: &gtk::Window) {
        if let Some(ticking) = self.ticking.take() {
            ticking.remove();
        }
        self.until = None;
        self.leaving = None;
        self.view.borrow_mut().leaving = None;
        self.area.set_cursor(None);
        root.set_visible(false);
    }

    /// Give the window the size and the place of what it shows.
    fn place(&mut self, root: &gtk::Window) {
        let room = self
            .output
            .as_deref()
            .and_then(find_monitor)
            .map_or(f64::from(i16::MAX), |m| f64::from(m.geometry().width()));
        let mut view = self.view.borrow_mut();
        let shape = Shape::of(&view.scene, &Text::of(&self.area), room);
        // While it lets go of the choices, the window stays as wide as it was.
        let (width, margin) = match &view.leaving {
            Some(leaving) => (leaving.shape.width, leaving.shape.margin),
            None => (shape.width, shape.margin),
        };
        let height = shape.height;
        view.shape = shape;
        let corner = self.status.indicator.corner;
        let left = matches!(corner, Corner::TopLeft | Corner::BottomLeft);
        let top = matches!(corner, Corner::TopLeft | Corner::TopRight);
        view.on_right = !left;
        drop(view);

        self.area.set_content_width(width as i32);
        self.area.set_content_height(height as i32);
        root.set_default_size(width as i32, height as i32);
        for (edge, here, margin) in [
            (Edge::Left, left, margin),
            (Edge::Right, !left, margin),
            (Edge::Top, top, MARGIN),
            (Edge::Bottom, !top, MARGIN),
        ] {
            root.set_anchor(edge, here);
            root.set_margin(edge, if here { margin as i32 } else { 0 });
        }
    }

    /// Take the clicks while there is something to pick, and let them through
    /// otherwise.
    fn take_clicks(&self, root: &gtk::Window) {
        let Some(surface) = root.surface() else {
            return;
        };
        let view = self.view.borrow();
        let letting_go = view.leaving.as_ref().is_some_and(|l| !l.drawing_in);
        let region = if view.scene.choosing() || letting_go {
            let shape = view.leaving.as_ref().map_or(&view.shape, |l| &l.shape);
            cairo::Region::create_rectangle(&cairo::RectangleInt::new(
                0,
                0,
                shape.width as i32,
                shape.height as i32,
            ))
        } else {
            cairo::Region::create()
        };
        surface.set_input_region(Some(&region));
    }

    /// The state in words, for a screen reader.
    fn say(&self) {
        let scene = &self.view.borrow().scene;
        let state = match scene.kind {
            _ if scene.held() => "Paused",
            _ if scene.opening => shape::OPENING,
            Kind::Recording => "Recording",
            Kind::Asking => "Recording a command",
            Kind::Meeting => "Recording a meeting",
            Kind::Busy => "Working",
            Kind::Done => "Done",
            Kind::Warning => "Warning",
            Kind::Error => "Failed",
        };
        let words = match scene.message.as_str() {
            "" => state.to_string(),
            message => format!("{state}. {message}"),
        };
        self.area
            .update_property(&[gtk::accessible::Property::Label(&words)]);
    }

    fn frame(&mut self, root: &gtk::Window, sender: &ComponentSender<Self>) {
        let now = Instant::now();
        self.frames = self.frames.wrapping_add(1);
        if self.until.is_some_and(|until| now >= until) {
            self.until = None;
            match self.status.state {
                State::Recording => {
                    self.view.borrow_mut().scene.note.clear();
                    self.appear(root, sender);
                }
                // The next one has been waiting behind this outcome.
                State::Busy => {
                    self.become_kind(Kind::Busy, self.status.stage.clone());
                    self.appear(root, sender);
                }
                State::Idle if self.status.meeting => {
                    self.view.borrow_mut().scene = Scene::new(Kind::Meeting);
                    self.appear(root, sender);
                }
                State::Idle => return self.conceal(root),
            }
        }
        if self.status.state == State::Recording
            && self.status.opening
            && !self.view.borrow().scene.opening
            && now.duration_since(self.began) >= OPENING_AFTER
        {
            self.view.borrow_mut().scene.opening = true;
            self.appear(root, sender);
        }
        if let Some(since) = self.leaving {
            self.let_go(now.duration_since(since), root);
        }
        if self.status.indicator.follow_pointer
            && self.frames.is_multiple_of(FOLLOW_EVERY)
            && output_in_use() != self.output
        {
            self.appear(root, sender);
        }
        if self.frames.is_multiple_of(2) {
            self.view.borrow_mut().scene.tick();
            self.area.queue_draw();
        }
    }

    /// Only what is painted draws in, and the window follows at the end: one
    /// that is resized on every frame shivers in the corners on the right.
    fn let_go(&mut self, passed: Duration, root: &gtk::Window) {
        let Some(drawing) = passed.checked_sub(LET_GO_AFTER) else {
            return;
        };
        let share = drawing.as_secs_f64() / DRAW_IN.as_secs_f64();
        if share >= 1.0 {
            self.leaving = None;
            self.view.borrow_mut().leaving = None;
            self.place(root);
            self.take_clicks(root);
            return self.area.queue_draw();
        }
        let eased = 1.0 - (1.0 - share).powi(3);
        let mut view = self.view.borrow_mut();
        let wanted = view.shape.width;
        let mut began = false;
        if let Some(leaving) = &mut view.leaving {
            began = !leaving.drawing_in;
            leaving.drawing_in = true;
            leaving.across = leaving.shape.width + (wanted - leaving.shape.width) * eased;
            leaving.opacity = FADED * (1.0 - eased);
        }
        drop(view);
        if began {
            self.take_clicks(root);
        }
        self.area.queue_draw();
    }

    // --- the pointer -------------------------------------------------------

    fn pointer(&mut self, x: Option<f64>) {
        let mut view = self.view.borrow_mut();
        let hovered = x
            .filter(|_| view.scene.choosing())
            .and_then(|x| view.shape.pick_at(x))
            .map(|(segment, _)| segment.pick);
        if hovered == view.scene.hovered {
            return;
        }
        view.scene.hovered = hovered;
        view.cleared = None;
        let cursor = hovered.map(|_| "pointer");
        self.area.set_cursor_from_name(cursor);
        self.area.queue_draw();
    }

    fn press(&mut self, x: f64, again: bool) {
        let mut guard = self.view.borrow_mut();
        let view = &mut *guard;
        if !view.scene.choosing() {
            return;
        }
        let Some((pick, inside)) = view.shape.pick_at(x).map(|(s, inside)| (s.pick, inside)) else {
            return;
        };
        let Some(marked) = view.scene.marked.as_mut() else {
            return;
        };
        let request = match pick {
            // The second press of a double click would take away what the first
            // one picked.
            Pick::Formality(_) if again => return,
            // The marked one goes off again: having none is a choice too, and
            // has no word of its own. Only on the word itself, as a click
            // beside it picks and must not take away.
            Pick::Formality(_) if marked.has(pick) => {
                if !inside {
                    return;
                }
                marked.formality.clear();
                view.cleared = Some(pick);
                "formality none".to_string()
            }
            Pick::Formality(key) => {
                marked.formality = key.to_string();
                view.cleared = None;
                format!("formality {key}")
            }
            Pick::Length(_) if marked.has(pick) => return,
            Pick::Length(key) => {
                marked.length = key.to_string();
                format!("length {key}")
            }
        };
        self.area.queue_draw();
        link::request(request);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_is_shown_by_its_beginning() {
        assert_eq!(preview("Merhaba\ndünya."), "Merhaba dünya.");
        let long = preview(&"ş".repeat(60));
        assert_eq!(long.chars().count(), PREVIEW + 1);
        assert!(long.ends_with('…'));
    }
}
