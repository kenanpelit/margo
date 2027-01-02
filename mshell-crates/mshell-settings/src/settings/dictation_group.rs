//! The Dictation group: one page for each part of the mdikte service.

use super::sub_group::{Group, Routes, SubPage, add_group};
use super::*;
use crate::dictation_settings::{DictationSettingsInit, DictationSettingsModel, PAGES, state};

pub(super) fn add_dictation_group(routes: &Routes) {
    let pages = PAGES
        .iter()
        .map(|page| SubPage {
            name: page.name,
            label: page.label,
            icon: page.icon,
            build: page_factory!(DictationSettingsModel => DictationSettingsInit { page }),
        })
        .collect();
    add_group(
        routes,
        Group {
            route: "dictation",
            title: "Dictation",
            pages,
            qualified: true,
            outside: state,
        },
    );
}
