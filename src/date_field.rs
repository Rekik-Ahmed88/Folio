//! A field that opens a calendar to pick a day.

use chrono::NaiveDate;
use nsh_base::{CalendarEntry, CalendarItemKind, DatePickerEvent, DateTime, PickedDate, date_picker};
use nsh_core::prelude::*;

use crate::ui::{self, POPUP_AWAY, follow_popup, muted, trigger};

/// `value` is none while no day is picked.
pub fn date_field(
    label: &'static str,
    value: impl Fn() -> Option<NaiveDate> + Copy + 'static,
    on_pick: impl Fn(NaiveDate) + 'static,
) -> impl IntoElement {
    let open = signal(false);
    date_picker()
        .open(move || Some(open.get()))
        .on_open_change(move |event: &DatePickerEvent| {
            if let DatePickerEvent::OpenChange(now, _) = event {
                follow_popup(open, *now);
            }
        })
        .value(move || DateTime::Single(value().and_then(|day| day.and_hms_opt(0, 0, 0))))
        .on_change(move |picked: &PickedDate| {
            if let Some(next) = picked.value.start() {
                on_pick(next.date());
            }
        })
        .accessibility_label(label)
        .offset(px(4.0))
        .popup_class("rounded-md bg-popover p-3 text-popover-foreground ring-1 ring-hairline shadow-lg transition duration-150")
        .popup_starting_class(POPUP_AWAY)
        .popup_ending_class(POPUP_AWAY)
        .backdrop_class("bg-black/50")
        .header_class("flex-row items-center justify-between pb-2")
        .row_class("flex-row justify-between")
        .item_class(
            "h-9 min-w-9 items-center justify-center rounded-sm text-sm hover:bg-accent \
             focus-visible:ring-2 focus-visible:ring-ring selected:bg-primary \
             selected:text-primary-foreground data-outside:text-muted-foreground",
        )
        .render_item(|entry: &CalendarEntry| calendar_label(entry))
        .trigger(trigger(
            move || value().map_or("Pick a date".into(), |day| day.format("%b %-d, %Y").to_string()),
            ui::CALENDAR,
        ))
}

/// What the calendar writes on an item. nsh's own labels are bare numbers,
/// for the weekdays and the month too.
fn calendar_text(kind: CalendarItemKind, value: i32) -> String {
    let index = usize::try_from(value).unwrap_or_default();
    let name = match kind {
        CalendarItemKind::Weekday => ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].get(index),
        CalendarItemKind::MonthToggle | CalendarItemKind::Month => [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ]
        .get(index.wrapping_sub(1)),
        CalendarItemKind::Previous => Some(&"‹"),
        CalendarItemKind::Next => Some(&"›"),
        _ => None,
    };
    name.map_or_else(|| value.to_string(), |name| (*name).to_owned())
}

fn calendar_label(entry: &CalendarEntry) -> impl IntoElement + use<> {
    let label = text(calendar_text(entry.kind, entry.value));
    match entry.kind {
        CalendarItemKind::Weekday => label.text_xs().text_color(muted),
        CalendarItemKind::MonthToggle | CalendarItemKind::YearToggle => {
            label.font_weight(FontWeight::MEDIUM)
        }
        _ => label,
    }
}

#[cfg(test)]
mod tests {
    use super::{CalendarItemKind, calendar_text};

    #[test]
    fn the_calendar_names_months_and_weekdays() {
        assert_eq!(calendar_text(CalendarItemKind::MonthToggle, 12), "Dec");
        assert_eq!(calendar_text(CalendarItemKind::Month, 1), "Jan");
        assert_eq!(calendar_text(CalendarItemKind::Weekday, 0), "Su");
        assert_eq!(calendar_text(CalendarItemKind::Day, 22), "22");
        assert_eq!(calendar_text(CalendarItemKind::YearToggle, 2026), "2026");
    }
}
