//! Days as section names, for the lists that are a history (clipboard,
//! notifications): Today, Yesterday, This week, Earlier. The section names the
//! day, so a row under it says only the time.

use relm4::gtk::glib;

/// The section a row falls in, newest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum DaySection {
    Today,
    Yesterday,
    ThisWeek,
    Earlier,
}

impl DaySection {
    pub(crate) fn title(self) -> &'static str {
        match self {
            DaySection::Today => "Today",
            DaySection::Yesterday => "Yesterday",
            DaySection::ThisWeek => "This week",
            DaySection::Earlier => "Earlier",
        }
    }
}

const DAY: i64 = 86_400;

/// Section of something that happened at `unix`, against local midnight today
/// ([`local_day_start`]). "This week" is the five days before yesterday.
pub(crate) fn day_section(unix: i64, day_start: i64) -> DaySection {
    if unix >= day_start {
        DaySection::Today
    } else if unix >= day_start - DAY {
        DaySection::Yesterday
    } else if unix >= day_start - 6 * DAY {
        DaySection::ThisWeek
    } else {
        DaySection::Earlier
    }
}

/// Local midnight today, as unix time.
pub(crate) fn local_day_start() -> i64 {
    let midnight = glib::DateTime::now_local().and_then(|n| {
        glib::DateTime::new(
            &n.timezone(),
            n.year(),
            n.month(),
            n.day_of_month(),
            0,
            0,
            0.0,
        )
    });
    midnight.map(|d| d.to_unix()).unwrap_or_else(|_| {
        let now = glib::real_time() / 1_000_000;
        now - now.rem_euclid(DAY)
    })
}

/// "14:32", or "2:32 pm".
fn clock(at: &glib::DateTime, format_24_h: bool) -> String {
    let (hour, minute) = (at.hour(), at.minute());
    if format_24_h {
        return format!("{hour:02}:{minute:02}");
    }
    let half = if hour < 12 { "am" } else { "pm" };
    let hour = if hour % 12 == 0 { 12 } else { hour % 12 };
    format!("{hour}:{minute:02} {half}")
}

/// When a row happened. `under_day`: its section names the day, so today's and
/// yesterday's show the time alone; "Mon 14:32" this week, "3 Dec" (with the year
/// when it isn't this one) before that.
pub(crate) fn row_time(unix: i64, day_start: i64, format_24_h: bool, under_day: bool) -> String {
    let Ok(at) = glib::DateTime::from_unix_local(unix) else {
        return String::new();
    };
    let clock = clock(&at, format_24_h);
    let date = |format: &str| {
        at.format(format)
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    match day_section(unix, day_start) {
        DaySection::Yesterday if !under_day => format!("Yesterday {clock}"),
        DaySection::Today | DaySection::Yesterday => clock,
        DaySection::ThisWeek => format!("{} {clock}", date("%a")),
        DaySection::Earlier => {
            let this_year = glib::DateTime::now_local().is_ok_and(|n| n.year() == at.year());
            date(if this_year { "%e %b" } else { "%e %b %Y" })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_fall_into_day_sections() {
        let midnight = 1_000 * DAY;
        for (unix, section) in [
            (midnight + 5, DaySection::Today),
            (midnight - 1, DaySection::Yesterday),
            (midnight - DAY, DaySection::Yesterday),
            (midnight - DAY - 1, DaySection::ThisWeek),
            (midnight - 6 * DAY, DaySection::ThisWeek),
            (midnight - 6 * DAY - 1, DaySection::Earlier),
        ] {
            assert_eq!(day_section(unix, midnight), section, "{unix}");
        }
        // Newest first is section order: the sorter keeps the list's order.
        assert!(DaySection::Today < DaySection::Yesterday);
        assert!(DaySection::ThisWeek < DaySection::Earlier);
    }

    #[test]
    fn a_row_says_the_day_only_where_no_section_does() {
        let midnight = local_day_start();
        let late = midnight - 18 * 60;
        assert_eq!(row_time(late, midnight, true, true), "23:42");
        assert_eq!(row_time(late, midnight, true, false), "Yesterday 23:42");
        assert_eq!(row_time(late, midnight, false, true), "11:42 pm");
        assert_eq!(
            row_time(midnight + 60, midnight, false, false),
            "12:01 am",
            "today needs no day"
        );
    }
}
