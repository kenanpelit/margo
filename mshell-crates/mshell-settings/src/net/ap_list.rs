//! The Wi-Fi networks card of the Network page.
//!
//! The page redraws after every input and every scan. This list redraws only
//! when something it shows has changed, and carries a half-typed password over.

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use mshell_services::network_service;
use mshell_utils::network::get_wifi_icon_for_strength;
use relm4::gtk::prelude::*;
use relm4::{ComponentSender, gtk};
use wayle_network::core::access_point::{AccessPoint, SecurityType, Ssid};
use zeroize::{Zeroize, Zeroizing};

use crate::network_settings::{NetworkSettingsInput, NetworkSettingsModel};

/// One network name. A name with several access points (2.4 and 5 GHz, a mesh)
/// is one row, because connecting goes by name.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ApRow {
    ssid: String,
    strength: u8,
    /// `None` for an open network.
    security: Option<String>,
    active: bool,
    saved: bool,
}

impl ApRow {
    fn needs_password(&self) -> bool {
        self.security.is_some() && !self.saved && !self.active
    }

    fn status(&self) -> String {
        let mut parts = Vec::new();
        if self.active {
            parts.push("Connected");
        }
        parts.push(self.security.as_deref().unwrap_or("Open"));
        if self.saved && !self.active {
            parts.push("Saved");
        }
        parts.join(" · ")
    }

    /// Everything a redraw would change: the icon has five steps, so a signal
    /// that wavers by a few percent is not a change.
    fn looks_like(&self, other: &Self) -> bool {
        self.ssid == other.ssid
            && self.icon() == other.icon()
            && self.security == other.security
            && self.active == other.active
            && self.saved == other.saved
    }

    fn icon(&self) -> &'static str {
        get_wifi_icon_for_strength(self.strength)
    }
}

/// Quarter steps, like the signal icon.
fn signal_step(strength: u8) -> u8 {
    strength.min(100).div_ceil(25)
}

/// One row per name, its strongest access point first; then the connected
/// network, then by signal step and name, so rows don't swap places while the
/// signal wavers.
fn arrange(mut rows: Vec<ApRow>) -> Vec<ApRow> {
    rows.sort_by_key(|r| Reverse(r.strength));
    let mut seen = HashSet::new();
    rows.retain(|r| seen.insert(r.ssid.clone()));
    rows.sort_by_cached_key(|r| {
        (
            Reverse(r.active),
            Reverse(signal_step(r.strength)),
            r.ssid.to_lowercase(),
        )
    });
    rows
}

/// The strongest access point with this name.
pub(crate) fn strongest<'a>(
    aps: &'a [Arc<AccessPoint>],
    ssid: &str,
) -> Option<&'a Arc<AccessPoint>> {
    aps.iter()
        .filter(|ap| ap.ssid.get().to_string() == ssid)
        .max_by_key(|ap| ap.strength.get())
}

/// What the card shows, and the password being typed.
#[derive(Default)]
pub(crate) struct ApList {
    shown: Vec<ApRow>,
    shown_prompt: Option<String>,
    /// The network whose password field is open.
    prompt: Option<String>,
    draft: Rc<RefCell<Zeroizing<String>>>,
}

impl ApList {
    pub(crate) fn ask_password(&mut self, ssid: String) {
        self.close_prompt();
        self.prompt = Some(ssid);
    }

    pub(crate) fn close_prompt(&mut self) {
        self.prompt = None;
        self.draft.borrow_mut().zeroize();
    }

    pub(crate) fn refresh(
        &mut self,
        list_box: &gtk::Box,
        aps: &[Arc<AccessPoint>],
        active_ssid: Option<&str>,
        sender: &ComponentSender<NetworkSettingsModel>,
    ) {
        let network = network_service();
        let rows = arrange(
            aps.iter()
                .filter(|ap| !ap.is_hidden.get())
                .map(|ap| {
                    let ssid = ap.ssid.get().to_string();
                    let security = ap.security.get();
                    ApRow {
                        active: active_ssid == Some(ssid.as_str()),
                        saved: network.as_ref().is_some_and(|n| {
                            !n.settings
                                .connections_for_ssid(&Ssid::from(ssid.as_str()))
                                .is_empty()
                        }),
                        strength: ap.strength.get(),
                        security: (security != SecurityType::None)
                            .then(|| security.as_str().to_string()),
                        ssid,
                    }
                })
                .collect(),
        );

        // Connected or saved in the meantime. A network that only dropped out
        // of one scan keeps its half-typed password.
        if let Some(ssid) = &self.prompt
            && rows.iter().any(|r| r.ssid == *ssid && !r.needs_password())
        {
            self.close_prompt();
        }

        let same = self.shown_prompt == self.prompt
            && self.shown.len() == rows.len()
            && self.shown.iter().zip(&rows).all(|(a, b)| a.looks_like(b));
        if same {
            return;
        }

        // Typing goes on in the new field, but a redraw must not pull the
        // focus out of another field of the page.
        let take_focus = self.shown_prompt != self.prompt || list_box.focus_child().is_some();
        while let Some(child) = list_box.first_child() {
            list_box.remove(&child);
        }
        for row in &rows {
            let asking = self.prompt.as_deref() == Some(row.ssid.as_str());
            let (widget, field) = self.build_row(row, asking, sender);
            list_box.append(&widget);
            if let Some(field) = field
                && take_focus
            {
                field.grab_focus();
                field.set_position(-1);
            }
        }
        self.shown = rows;
        self.shown_prompt = self.prompt.clone();
    }

    fn build_row(
        &self,
        ap: &ApRow,
        asking: bool,
        sender: &ComponentSender<NetworkSettingsModel>,
    ) -> (gtk::Box, Option<gtk::Entry>) {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        row.add_css_class("action-row");

        let icon = gtk::Image::from_icon_name(ap.icon());
        icon.set_valign(gtk::Align::Center);
        row.append(&icon);

        let info = gtk::Box::new(gtk::Orientation::Vertical, 2);
        info.set_hexpand(true);
        info.set_valign(gtk::Align::Center);
        let name = gtk::Label::new(Some(&ap.ssid));
        name.add_css_class("label-medium-bold");
        name.set_halign(gtk::Align::Start);
        name.set_ellipsize(gtk::pango::EllipsizeMode::End);
        info.append(&name);
        let status = gtk::Label::new(Some(&ap.status()));
        status.add_css_class("label-small");
        status.set_halign(gtk::Align::Start);
        info.append(&status);
        row.append(&info);

        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        actions.set_valign(gtk::Align::Center);
        row.append(&actions);

        if asking && ap.needs_password() {
            let field = self.password_field(ap, &actions, sender);
            return (row, Some(field));
        }

        if ap.active {
            actions.append(&button("Disconnect", "ok-button-surface", || {
                if let Some(wifi) = network_service().and_then(|n| n.wifi.get()) {
                    tokio::spawn(async move {
                        let _ = wifi.disconnect().await;
                    });
                }
            }));
        } else {
            let (sender, ssid, ask) = (sender.clone(), ap.ssid.clone(), ap.needs_password());
            actions.append(&button("Connect", "ok-button-surface", move || {
                sender.input(if ask {
                    NetworkSettingsInput::AskApPassword(ssid.clone())
                } else {
                    NetworkSettingsInput::ConnectAp(ssid.clone())
                });
            }));
        }
        if ap.saved {
            let (sender, ssid) = (sender.clone(), ap.ssid.clone());
            actions.append(&button("Forget", "ok-button-error", move || {
                sender.input(NetworkSettingsInput::ForgetConn(ssid.clone()));
            }));
        }
        (row, None)
    }

    /// Password field, Connect and Cancel. Enter connects.
    fn password_field(
        &self,
        ap: &ApRow,
        actions: &gtk::Box,
        sender: &ComponentSender<NetworkSettingsModel>,
    ) -> gtk::Entry {
        let field = gtk::Entry::new();
        field.set_width_chars(24);
        field.set_placeholder_text(Some("Password"));
        field.set_visibility(false);
        field.set_text(&self.draft.borrow());
        actions.append(&field);

        let connect = {
            let (sender, ssid) = (sender.clone(), ap.ssid.clone());
            let draft = self.draft.clone();
            button("Connect", "ok-button-primary", move || {
                let password = draft.borrow().to_string();
                sender.input(NetworkSettingsInput::ConnectApWithPassword(
                    ssid.clone(),
                    password,
                ));
            })
        };
        connect.set_sensitive(!self.draft.borrow().is_empty());
        actions.append(&connect);

        let cancel_sender = sender.clone();
        actions.append(&button("Cancel", "ok-button-surface", move || {
            cancel_sender.input(NetworkSettingsInput::CancelApPassword);
        }));

        field.connect_changed({
            let (draft, connect) = (self.draft.clone(), connect.clone());
            move |f| {
                *draft.borrow_mut() = Zeroizing::new(f.text().to_string());
                connect.set_sensitive(!f.text().is_empty());
            }
        });
        // An insensitive button ignores this, so Enter on an empty field
        // does nothing.
        field.connect_activate(move |_| {
            if connect.is_sensitive() {
                connect.emit_clicked();
            }
        });
        field
    }
}

fn button(label: &str, class: &str, on_click: impl Fn() + 'static) -> gtk::Button {
    let button = gtk::Button::with_label(label);
    button.add_css_class(class);
    button.connect_clicked(move |_| on_click());
    button
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ap(ssid: &str, strength: u8) -> ApRow {
        ApRow {
            ssid: ssid.into(),
            strength,
            security: Some("WPA2".into()),
            active: false,
            saved: false,
        }
    }

    fn names(rows: &[ApRow]) -> Vec<&str> {
        rows.iter().map(|r| r.ssid.as_str()).collect()
    }

    #[test]
    fn a_name_is_listed_once_with_its_strongest_signal() {
        let rows = arrange(vec![ap("home", 30), ap("cafe", 60), ap("home", 90)]);
        assert_eq!(names(&rows), ["home", "cafe"]);
        assert_eq!(rows[0].strength, 90);
    }

    #[test]
    fn the_connected_network_comes_first() {
        let mut weak = ap("mine", 10);
        weak.active = true;
        assert_eq!(
            names(&arrange(vec![ap("loud", 99), weak])),
            ["mine", "loud"]
        );
    }

    #[test]
    fn a_wavering_signal_does_not_reorder_or_redraw() {
        let a = arrange(vec![ap("b", 80), ap("a", 90), ap("c", 40)]);
        let b = arrange(vec![ap("b", 92), ap("a", 81), ap("c", 45)]);
        assert_eq!(names(&a), ["a", "b", "c"]);
        assert_eq!(names(&a), names(&b));
        assert!(a.iter().zip(&b).all(|(x, y)| x.looks_like(y)));
        assert!(!ap("a", 80).looks_like(&ap("a", 40)));
    }

    #[test]
    fn signal_steps_match_the_icons() {
        for (a, b) in (0..100u8).map(|s| (s, s + 1)) {
            assert_eq!(
                signal_step(a) == signal_step(b),
                get_wifi_icon_for_strength(a) == get_wifi_icon_for_strength(b),
                "{a} -> {b}"
            );
        }
    }

    #[test]
    fn only_a_new_secured_network_asks_for_a_password() {
        let secured = ap("x", 50);
        assert!(secured.needs_password());
        assert_eq!(secured.status(), "WPA2");

        let saved = ApRow {
            saved: true,
            ..secured.clone()
        };
        assert!(!saved.needs_password());
        assert_eq!(saved.status(), "WPA2 · Saved");

        let connected = ApRow {
            active: true,
            ..saved.clone()
        };
        assert_eq!(connected.status(), "Connected · WPA2");

        let open = ApRow {
            security: None,
            ..secured
        };
        assert!(!open.needs_password());
        assert_eq!(open.status(), "Open");
    }
}
