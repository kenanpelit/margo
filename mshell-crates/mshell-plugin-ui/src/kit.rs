//! What a plugin calls the parts of its panel, in the terms of the menu kit
//! (mshell-frame `menus/kit.rs`, DESIGN.md §5).
//!
//! A guest names roles (`plugin-card`, `plugin-row`, `plugin-tile`), never a
//! look. The shell's own menus are built from the kit, so the roles map onto its
//! classes here and a plugin panel looks like them, whenever it was compiled.
//! Insets and the gaps between blocks belong to the panel: the numbers a guest
//! gives for those are not used, or every plugin would keep its own rhythm.

use mshell_plugin_host::{UiKind, UiNode};

/// Between two blocks of a panel (`kit::GAP`).
pub(crate) const GAP: i32 = 12;
/// Between tiles or buttons side by side (`kit::TILE_GAP`).
pub(crate) const TILE_GAP: i32 = 8;

/// What a node lies in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// On the panel itself: headers, section labels and cards.
    Panel,
    Header,
    Card,
    Row,
    /// Anything else a guest nests for its own layout.
    Inner,
}

/// How a node is dressed.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Look {
    pub classes: Vec<String>,
    /// What its children lie in.
    pub place: Place,
    /// The kit gives it its inset, so the guest's own is dropped.
    pub inset: bool,
    /// A row of choices: they share the width of the panel.
    pub even: bool,
}

pub(crate) fn has(node: &UiNode, class: &str) -> bool {
    node.class.split_whitespace().any(|c| c == class)
}

/// A row goes into a card with the rows next to it.
pub(crate) fn is_row(node: &UiNode) -> bool {
    has(node, "plugin-row") || has(node, "plugin-bar-row")
}

/// A box that only holds blocks (a title over its rows, or a title with a button
/// at its end): its children lie on the panel as if it were not there.
fn holds_blocks(node: &UiNode, children: &[&UiNode]) -> bool {
    matches!(node.kind, UiKind::VBox | UiKind::HBox)
        && children.iter().any(|c| {
            is_row(c)
                || [
                    "plugin-section-title",
                    "plugin-card",
                    "plugin-hero",
                    "plugin-panel-header",
                ]
                .iter()
                .any(|class| has(c, class))
                || (c.kind == UiKind::Label && has(c, "label-medium-bold"))
        })
}

/// `accent_free`: the panel has no filled button yet. There is one per surface
/// (§13.2), the first the guest asks for.
pub(crate) fn look(
    node: &UiNode,
    children: &[&UiNode],
    parent: Place,
    accent_free: &mut bool,
) -> Look {
    let padded = node.properties.contains_key("padding");
    let icon_only =
        node.kind == UiKind::Button && node.text.is_empty() && node.properties.contains_key("icon");
    let mut classes: Vec<&str> = Vec::new();
    let mut place = match parent {
        // What only shows one part or hides one is not a place of its own.
        Place::Panel if matches!(node.kind, UiKind::Stack | UiKind::Revealer) => Place::Panel,
        Place::Panel if holds_blocks(node, children) => Place::Panel,
        Place::Panel => Place::Inner,
        other => other,
    };
    let mut inset = place == Place::Panel;

    for class in node.class.split_whitespace() {
        match class {
            "plugin-panel-large" | "plugin-panel-body" | "plugin-expand" | "plugin-list" => {}
            "plugin-panel-header" => {
                classes.push("panel-header");
                (place, inset) = (Place::Header, true);
            }
            "plugin-panel-action" if parent == Place::Header => classes.push("panel-action-btn"),
            "plugin-panel-action" if node.text.is_empty() => classes.push("ok-icon-button"),
            "plugin-panel-action" => classes.extend(["ok-button-surface", "ok-button-small"]),
            "plugin-card" | "plugin-stat" | "plugin-hero" => {
                classes.push("ok-card");
                (place, inset) = (Place::Card, true);
            }
            "plugin-row" | "plugin-bar-row" => (place, inset) = (Place::Row, true),
            "plugin-section-title" => {
                classes.push("ok-section");
                inset = true;
            }
            "label-large-bold" => classes.push("panel-title"),
            "label-medium-bold" if parent == Place::Panel => {
                classes.push("ok-section");
                inset = true;
            }
            "label-medium-bold" => classes.push("ok-row-title"),
            "dim-label" | "label-small" => match parent {
                Place::Header => classes.push("panel-status"),
                Place::Panel if padded => {
                    classes.push("ok-note");
                    inset = true;
                }
                Place::Panel => classes.push("ok-hint"),
                _ => classes.push("ok-row-detail"),
            },
            "plugin-stat-label" => classes.push("ok-row-detail"),
            "plugin-stat-hint" => classes.push("ok-hint"),
            "plugin-tile" => classes.extend(["ok-button-surface", "ok-tile"]),
            "plugin-chip" => classes.extend(["ok-button-surface", "ok-tile", "text"]),
            "plugin-toggle" => classes.extend(["ok-button-surface", "ok-button-cell"]),
            "plugin-hero-on" => classes.push("active"),
            "plugin-tile-on" | "plugin-chip-on" | "plugin-toggle-on" => classes.push("selected"),
            "plugin-segment-bar" => classes.push("ok-segmented"),
            "plugin-segment" => classes.push("ok-segment"),
            "plugin-segment-on" => classes.push("active"),
            "plugin-status-badge" => classes.push("ok-badge"),
            "plugin-status-ok" => classes.push("on"),
            "plugin-status-warn" => classes.push("warn"),
            "plugin-status-error" => classes.push("danger"),
            "plugin-action" => {
                let primary = has(node, "plugin-action-primary");
                if primary && parent != Place::Row && std::mem::take(accent_free) {
                    classes.push("ok-button-primary");
                } else if icon_only && !primary {
                    classes.push("ok-icon-button");
                } else {
                    classes.push("ok-button-surface");
                }
                if !icon_only {
                    classes.push("ok-button-cell");
                }
            }
            "plugin-action-primary" => {}
            "plugin-action-danger" => classes.push("danger"),
            own => classes.push(own),
        }
    }

    // What the guest left unnamed takes the look of its place.
    if classes.is_empty() {
        match (node.kind, parent) {
            (UiKind::Label, Place::Header) => classes.push("panel-title"),
            (UiKind::Image, Place::Header | Place::Card) => classes.push("panel-header-icon"),
            (UiKind::Label, Place::Row | Place::Card) => classes.push("ok-row-title"),
            (UiKind::Image, Place::Row) => classes.push("ok-row-icon"),
            _ => {}
        }
    }

    let even = parent == Place::Panel
        && node.kind == UiKind::HBox
        && !children.is_empty()
        && children.iter().all(|c| has(c, "plugin-chip"));
    Look {
        classes: classes.into_iter().map(str::to_owned).collect(),
        place,
        inset: inset || even,
        even,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn node(kind: UiKind, class: &str, text: &str, props: &[(&str, &str)]) -> UiNode {
        UiNode {
            id: String::new(),
            kind,
            text: text.to_owned(),
            class: class.to_owned(),
            children: Vec::new(),
            properties: props
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect::<HashMap<_, _>>(),
        }
    }

    fn classes(n: &UiNode, parent: Place) -> Vec<String> {
        look(n, &[], parent, &mut true).classes
    }

    #[test]
    fn roles_wear_the_kit() {
        let card = node(UiKind::VBox, "plugin-card", "", &[("padding", "16")]);
        assert_eq!(
            look(&card, &[], Place::Panel, &mut true),
            Look {
                classes: vec!["ok-card".into()],
                place: Place::Card,
                inset: true,
                even: false
            }
        );
        let tile = node(UiKind::Button, "plugin-tile plugin-tile-on", "Rain", &[]);
        assert_eq!(
            classes(&tile, Place::Inner),
            ["ok-button-surface", "ok-tile", "selected"]
        );
    }

    #[test]
    fn a_label_reads_as_its_place() {
        let plain = node(UiKind::Label, "", "Mullvad VPN", &[]);
        assert_eq!(classes(&plain, Place::Header), ["panel-title"]);
        assert_eq!(classes(&plain, Place::Row), ["ok-row-title"]);
        let title = node(UiKind::Label, "label-medium-bold", "Saved presets", &[]);
        assert_eq!(classes(&title, Place::Panel), ["ok-section"]);
        assert_eq!(classes(&title, Place::Card), ["ok-row-title"]);
        let empty = node(UiKind::Label, "dim-label", "No todos", &[("padding", "16")]);
        assert_eq!(classes(&empty, Place::Panel), ["ok-note"]);
    }

    /// §13.2: one filled button per surface, and never one per row.
    #[test]
    fn one_accent_per_panel() {
        let primary = node(
            UiKind::Button,
            "plugin-action plugin-action-primary",
            "Apply",
            &[],
        );
        let mut free = true;
        let first = |place, free: &mut bool| look(&primary, &[], place, free).classes[0].clone();
        assert_eq!(first(Place::Row, &mut free), "ok-button-surface");
        assert_eq!(first(Place::Inner, &mut free), "ok-button-primary");
        assert_eq!(first(Place::Inner, &mut free), "ok-button-surface");
    }

    /// A title and its rows in a box of their own still lie on the panel, so the
    /// rows become a card; a guest's own column keeps its layout.
    #[test]
    fn a_box_of_blocks_is_transparent() {
        let title = node(UiKind::Label, "plugin-section-title", "Sounds", &[]);
        let vbox = node(UiKind::VBox, "", "", &[]);
        assert_eq!(
            look(&vbox, &[&title], Place::Panel, &mut true).place,
            Place::Panel
        );
        let label = node(UiKind::Label, "", "RAM", &[]);
        let stack = node(UiKind::Stack, "", "", &[]);
        assert_eq!(
            look(&stack, &[&vbox], Place::Panel, &mut true).place,
            Place::Panel,
            "the page of a stack lies on the panel"
        );
        assert_eq!(
            look(&vbox, &[&label], Place::Panel, &mut true).place,
            Place::Inner
        );
    }

    /// A class the kit does not know (a phase colour of the breathing orb) is
    /// the plugin's own and stays.
    #[test]
    fn unknown_classes_stay() {
        let orb = node(UiKind::Label, "breath-phase breath-orb-hold", "Hold", &[]);
        assert_eq!(
            classes(&orb, Place::Inner),
            ["breath-phase", "breath-orb-hold"]
        );
    }
}
