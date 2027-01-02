//! A page of Settings that holds pages of its own: a second sidebar beside a
//! stack. Its buttons and search targets are there from the start, since a page
//! that was never opened has to be found too; the page itself is built when it
//! is first shown.

use super::*;

/// Where every route is registered.
pub(super) struct Routes<'a> {
    pub stack: &'a gtk::Stack,
    pub alive: &'a Alive,
    pub stale: &'a Stale,
    pub buttons: &'a Rc<RefCell<HashMap<String, gtk::ToggleButton>>>,
    pub index: &'a Rc<RefCell<Vec<(String, String)>>>,
    pub titles: &'a Rc<RefCell<HashMap<String, String>>>,
}

pub(super) struct SubPage {
    /// The last part of its route, `<group>/<name>`.
    pub name: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    pub build: PageFactory,
}

pub(super) struct Group {
    pub route: &'static str,
    pub title: &'static str,
    /// The first one is shown when the group is opened for the first time.
    pub pages: Vec<SubPage>,
    /// The search lists the pages as "Group › Page", for names that say little
    /// alone ("General", "Files").
    pub qualified: bool,
    /// A number for what the pages show from outside the shell's own settings.
    /// A page is built anew when it is opened and the number is another one.
    pub outside: fn() -> u64,
}

/// What the search finds a page under, and what it shows for it.
fn search_names(group: &Group, label: &str) -> (String, String) {
    if group.qualified {
        (
            format!("{} {label}", group.title).to_lowercase(),
            format!("{} › {label}", group.title),
        )
    } else {
        (label.to_lowercase(), label.to_string())
    }
}

/// Build `group`, enter its routes everywhere and add it to the main stack.
pub(super) fn add_group(routes: &Routes, group: Group) {
    let page = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .hexpand(true)
        .vexpand(true)
        .build();
    let scroller = gtk::ScrolledWindow::builder()
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    let sidebar = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .width_request(180)
        .spacing(2)
        .hexpand(false)
        .css_classes(["settings-subsidebar"])
        .build();
    scroller.set_child(Some(&sidebar));
    let title = settings_sidebar_title_label(group.title);
    title.set_margin_start(8);
    title.set_margin_top(12);
    title.set_margin_bottom(6);
    title.set_margin_end(8);
    sidebar.append(&title);
    sidebar.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    let stack = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::Crossfade)
        .transition_duration(mshell_common::motion::PAGE_MS)
        .hexpand(true)
        .vexpand(true)
        .hhomogeneous(false)
        .build();

    let show: Rc<dyn Fn(&'static str)> = {
        let factories: HashMap<&'static str, PageFactory> = group
            .pages
            .iter()
            .map(|page| (page.name, page.build.clone()))
            .collect();
        let built_at: RefCell<HashMap<&'static str, u64>> = RefCell::default();
        let (stack, alive, stale) = (stack.clone(), routes.alive.clone(), routes.stale.clone());
        let (group_route, outside) = (group.route, group.outside);
        Rc::new(move |name| {
            let route = format!("{group_route}/{name}");
            let now = outside();
            if built_at.borrow().get(name).is_some_and(|then| *then != now) {
                stale.borrow_mut().insert(route.clone());
            }
            if needs_build(stack.child_by_name(name).is_some(), &stale, &route)
                && let Some(factory) = factories.get(name).cloned()
            {
                let build: Rc<dyn Fn() -> Option<BuiltPage>> = Rc::new(move || Some(factory()));
                mount_page(&stack, name, &route, build, &alive, false);
                built_at.borrow_mut().insert(name, now);
            }
            stack.set_visible_child_name(name);
        })
    };

    let mut anchor: Option<gtk::ToggleButton> = None;
    for entry in &group.pages {
        let button = gtk::ToggleButton::builder()
            .css_classes(["sidebar-button"])
            .active(anchor.is_none())
            .build();
        button.set_group(anchor.as_ref());
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        row.set_valign(gtk::Align::Center);
        row.append(&gtk::Image::from_icon_name(entry.icon));
        row.append(&settings_sidebar_label(entry.label));
        button.set_child(Some(&row));
        let (show, name) = (show.clone(), entry.name);
        button.connect_toggled(move |button| {
            if button.is_active() {
                show(name);
            }
        });
        let route = format!("{}/{name}", group.route);
        let (found_as, shown_as) = search_names(&group, entry.label);
        routes
            .buttons
            .borrow_mut()
            .insert(route.clone(), button.clone());
        routes.index.borrow_mut().push((found_as, route.clone()));
        routes.titles.borrow_mut().insert(route, shown_as);
        sidebar.append(&button);
        anchor.get_or_insert(button);
    }
    page.append(&scroller);
    page.append(&stack);

    // The first page when the group is opened for the first time, later the
    // one it was left on, as it is now.
    if let Some(first) = group.pages.first().map(|page| page.name) {
        let names: Vec<&'static str> = group.pages.iter().map(|page| page.name).collect();
        page.connect_map(move |_| {
            let left_on = stack.visible_child_name();
            let name = names
                .iter()
                .find(|name| left_on.as_deref() == Some(**name))
                .unwrap_or(&first);
            show(name);
        });
    }
    routes
        .stack
        .add_titled(&page, Some(group.route), group.title);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_found_by_its_own_name_or_with_the_groups() {
        let group = |qualified| Group {
            route: "dictation",
            title: "Dictation",
            pages: Vec::new(),
            qualified,
            outside: || 0,
        };
        let names = |found: &str, shown: &str| (found.to_string(), shown.to_string());
        assert_eq!(
            search_names(&group(true), "Files"),
            names("dictation files", "Dictation › Files")
        );
        assert_eq!(
            search_names(&group(false), "Fonts"),
            names("fonts", "Fonts")
        );
    }
}
