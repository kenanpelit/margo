//! Storage — bar pill: free space of one mount (`storage.bar_mount`,
//! default `/`), amber under `storage.bar_warn_percent`, red under
//! `storage.low_space_percent`. Click opens the Storage menu. One statvfs
//! a minute.

use crate::storage::{self, plan};
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::ConfigStoreFields;
use reactive_graph::traits::GetUntracked;
use relm4::gtk::Orientation;
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt, gtk};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Reading {
    mount: String,
    space: Option<(u64, u64)>,
    level: plan::Level,
}

pub(crate) struct StorageModel {
    reading: Reading,
    _orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum StorageInput {
    Clicked,
}

#[derive(Debug)]
pub(crate) enum StorageOutput {
    Clicked,
}

pub(crate) struct StorageInit {
    pub(crate) orientation: Orientation,
}

fn read() -> Reading {
    let cfg = config_manager().config().storage().get_untracked();
    let mount = if cfg.bar_mount.trim().is_empty() {
        "/".to_string()
    } else {
        cfg.bar_mount.trim().to_string()
    };
    let space = storage::mount_space(&mount);
    let level = space.map_or(plan::Level::Ok, |(t, a)| {
        plan::level(a, t, cfg.bar_warn_percent, cfg.low_space_percent)
    });
    Reading {
        mount,
        space,
        level,
    }
}

fn label(r: &Reading) -> String {
    match r.space {
        Some((_, avail)) => compact(avail),
        None => "—".to_string(),
    }
}

/// `42G`, `3.5G`, `1.2T`, `800M`.
fn compact(bytes: u64) -> String {
    let g = bytes as f64 / plan::GIB as f64;
    if g >= 1024.0 {
        format!("{:.1}T", g / 1024.0)
    } else if g >= 10.0 {
        format!("{g:.0}G")
    } else if g >= 1.0 {
        format!("{g:.1}G")
    } else {
        format!("{:.0}M", g * 1024.0)
    }
}

fn tooltip(r: &Reading) -> String {
    match r.space {
        Some((total, avail)) => format!(
            "{}: {} free of {} ({:.0}%)\n\nClick: Storage",
            r.mount,
            plan::format_bytes(avail),
            plan::format_bytes(total),
            plan::free_percent(avail, total)
        ),
        None => format!("{}: not mounted", r.mount),
    }
}

#[relm4::component(pub)]
impl Component for StorageModel {
    type CommandOutput = ();
    type Input = StorageInput;
    type Output = StorageOutput;
    type Init = StorageInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "storage-bar-widget",
            #[watch]
            set_class_active: ("warn", model.reading.level == plan::Level::Warn),
            #[watch]
            set_class_active: ("danger", model.reading.level == plan::Level::Danger),
            set_hexpand: model._orientation == Orientation::Vertical,
            set_vexpand: model._orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,
            set_has_tooltip: true,
            #[watch]
            set_tooltip_text: Some(&tooltip(&model.reading)),

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                connect_clicked[sender] => move |_| sender.input(StorageInput::Clicked),
                gtk::Box {
                    set_orientation: Orientation::Horizontal,
                    set_spacing: 4,
                    gtk::Image {
                        set_icon_name: Some("drive-harddisk-symbolic"),
                    },
                    gtk::Label {
                        add_css_class: "storage-bar-label",
                        #[watch]
                        set_label: &label(&model.reading),
                    },
                },
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    loop {
                        tokio::time::sleep(Duration::from_secs(60)).await;
                        let _ = out.send(());
                    }
                })
                .drop_on_shutdown()
        });
        let model = StorageModel {
            reading: read(),
            _orientation: params.orientation,
        };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            StorageInput::Clicked => {
                let _ = sender.output(StorageOutput::Clicked);
            }
        }
    }

    fn update_cmd(&mut self, _: (), _sender: ComponentSender<Self>, _root: &Self::Root) {
        // statvfs is one syscall; reading it here keeps config access on
        // the GTK thread.
        self.reading = read();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pill_label_is_compact() {
        let r = Reading {
            mount: "/".into(),
            space: Some((100 * plan::GIB, 42 * plan::GIB)),
            level: plan::Level::Ok,
        };
        assert_eq!(label(&r), "42G");
        assert_eq!(compact(3 * plan::GIB / 2), "1.5G");
        assert_eq!(compact(2048 * plan::GIB), "2.0T");
        assert_eq!(compact(800 << 20), "800M");
        assert!(tooltip(&r).starts_with("/: 42.0 GiB free of 100 GiB (42%)"));
        let gone = Reading {
            mount: "/mnt/x".into(),
            space: None,
            level: plan::Level::Ok,
        };
        assert_eq!(label(&gone), "—");
    }
}
