//! Control Center power-profile switch: Saver · Balanced · Performance.
//!
//! Reads the live profile from `PowerProfilesService` and sets it (async, off
//! the UI thread) on click. Hidden without the service, and by the parent when
//! the user turns it off in Settings → Widgets → Control Center.

use crate::common_widgets::segmented::{Segmented, SegmentedStyle};
use mshell_services::power_profile_service;
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use wayle_power_profiles::types::profile::PowerProfile;

const PROFILES: [(PowerProfile, &str); 3] = [
    (PowerProfile::PowerSaver, "Saver"),
    (PowerProfile::Balanced, "Balanced"),
    (PowerProfile::Performance, "Performance"),
];

pub(crate) struct ControlCenterPowerProfileModel {
    switch: Segmented,
}

#[derive(Debug)]
pub(crate) enum ControlCenterPowerProfileInput {
    /// Re-read the active profile (called on panel reveal).
    Refresh,
    /// User picked a profile.
    Set(PowerProfile),
}

pub(crate) struct ControlCenterPowerProfileInit {}

fn read_active() -> PowerProfile {
    power_profile_service()
        .map(|s| s.power_profiles.active_profile.get())
        .unwrap_or(PowerProfile::Unknown)
}

impl ControlCenterPowerProfileModel {
    fn show(&self, active: PowerProfile) {
        let at = PROFILES.iter().position(|(p, _)| *p == active);
        self.switch.root().set_visible(at.is_some());
        self.switch.set_active(at.unwrap_or(usize::MAX));
    }
}

impl Component for ControlCenterPowerProfileModel {
    type CommandOutput = ();
    type Input = ControlCenterPowerProfileInput;
    type Output = ();
    type Init = ControlCenterPowerProfileInit;
    type Root = gtk::Box;
    type Widgets = ();

    fn init_root() -> Self::Root {
        gtk::Box::new(gtk::Orientation::Vertical, 0)
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let switch = Segmented::new(
            &PROFILES.map(|(_, name)| name),
            usize::MAX,
            SegmentedStyle::Capsule,
            move |i| sender.input(ControlCenterPowerProfileInput::Set(PROFILES[i].0)),
        );
        root.append(switch.root());
        let model = ControlCenterPowerProfileModel { switch };
        model.show(read_active());
        ComponentParts { model, widgets: () }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            ControlCenterPowerProfileInput::Refresh => self.show(read_active()),
            ControlCenterPowerProfileInput::Set(profile) => {
                // At once; the daemon confirms with the next Refresh.
                self.show(profile);
                glib::spawn_future_local(async move {
                    let Some(svc) = power_profile_service() else {
                        return;
                    };
                    if let Err(e) = svc.power_profiles.set_active_profile(profile).await {
                        tracing::warn!(error = %e, "control-center: set power profile failed");
                    }
                });
            }
        }
    }
}
