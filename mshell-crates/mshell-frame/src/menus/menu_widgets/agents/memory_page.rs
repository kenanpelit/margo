//! The AI agents menu's Memory page: every CLAUDE.md Claude Code reads —
//! each account's global one, then the project ones of projects with
//! sessions. Click opens a file in the default app (your editor for
//! Markdown).

use crate::agents::memory::MemoryFile;
use crate::agents::sessions;
use crate::menus::kit;
use relm4::gtk;
use relm4::gtk::prelude::{BoxExt, ButtonExt, WidgetExt};
use std::rc::Rc;

/// `2048` → `2.0 KB`.
pub(crate) fn size_text(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    }
}

/// Rebuild the page from `files` (`None` = still reading).
pub(crate) fn rebuild_memory(
    container: &gtk::Box,
    files: Option<&[MemoryFile]>,
    on_open: Rc<dyn Fn(String)>,
) {
    kit::clear(container);
    let Some(files) = files else {
        container.append(&kit::note("Loading…"));
        return;
    };
    if files.is_empty() {
        container.append(&kit::section("Memory"));
        container.append(&kit::note(
            "No CLAUDE.md yet: /init in Claude Code writes one for a project",
        ));
        return;
    }
    for (title, global) in [
        ("Memory for every project", true),
        ("Memory per project", false),
    ] {
        let group: Vec<&MemoryFile> = files.iter().filter(|f| f.global == global).collect();
        if group.is_empty() {
            continue;
        }
        container.append(&kit::section(title));
        let list = kit::list();
        for f in group {
            list.append(&row(f, on_open.clone()));
        }
        container.append(&list);
    }
}

fn row(f: &MemoryFile, on_open: Rc<dyn Fn(String)>) -> gtk::Button {
    let path = f.path.to_string_lossy().into_owned();
    let size = size_text(f.bytes);
    let detail = if f.global && f.label != "Global" {
        format!("{} · {size}", f.label)
    } else {
        size
    };
    let row = kit::row("", &sessions::tilde(&path), &detail);
    row.title.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    let icon = gtk::Image::from_icon_name("document-edit-symbolic");
    icon.add_css_class("agents-session-go");
    row.append(&icon);
    let button = kit::row_button(&row);
    button.set_tooltip_text(Some("Open in your editor"));
    button.connect_clicked(move |_| on_open(path.clone()));
    button
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(size_text(228), "228 B");
        assert_eq!(size_text(2048), "2.0 KB");
    }
}
