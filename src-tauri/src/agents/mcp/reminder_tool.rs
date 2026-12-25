//! `set_reminder` and `delete_reminder`: one row of the Reminders tab at a time, so a call cannot lose the others.

use crate::config::{normalize_reminders, AppSettings, Reminder, ReminderRepeat, MAX_REMINDERS};
use serde_json::{json, Value};
use time::{format_description::well_known::Rfc3339, Duration, OffsetDateTime, Time};

/// The menu's two ready-made rows (`defaultReminders` in `src/reminders/reminders.ts`), switched off, from 09:00 on
/// the day `at` names, where the user is.
fn ready_made(at: OffsetDateTime) -> Vec<Reminder> {
    let nine = (at.replace_time(Time::MIDNIGHT) + Duration::hours(9)).unix_timestamp() * 1000;
    let row = |id: &str, every: u32| Reminder {
        id: id.into(),
        name: String::new(),
        at: nine,
        repeat: Some(ReminderRepeat { every, unit: "minute".into() }),
        enabled: false,
        missed: false,
        done_at: 0,
    };
    vec![row("water", 45), row("eyes", 20)]
}

/// The call's `every` and `unit`: None when it has neither, Some(None) for a one-time reminder.
fn repeat_arg(args: &Value) -> Result<Option<Option<ReminderRepeat>>, String> {
    let (every, unit) = (args.get("every"), args.get("unit").and_then(Value::as_str));
    match (every, unit) {
        (None, None) => Ok(None),
        (Some(Value::Null), _) => Ok(Some(None)),
        (Some(every), Some(unit)) => {
            let every = every.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or(REPEAT_HELP)?;
            Ok(Some(Some(ReminderRepeat { every, unit: unit.into() })))
        }
        _ => Err(REPEAT_HELP.into()),
    }
}

const REPEAT_HELP: &str = "A repeat needs both every and unit: 5 to 1440 'minute', 1 to 999 'hour' or 1 to 365 'day'. Use every: null for a one-time reminder.";

/// Adds a reminder, or with `id` changes the given fields of one. `now` is epoch ms. On `Err` nothing changed.
pub(super) fn set_reminder(s: &mut AppSettings, args: &Value, now: i64) -> Result<Reminder, String> {
    let text = |key: &str| args.get(key).and_then(Value::as_str);
    let at = match text("at") {
        Some(raw) => Some(OffsetDateTime::parse(raw.trim(), &Rfc3339).map_err(|_| {
            format!("Invalid at '{raw}'. Give the date, the time and the user's UTC offset, like 2026-12-31T09:30:00+07:00.")
        })?),
        None => None,
    };
    let repeat = repeat_arg(args)?;
    let mut list = match (&s.reminders, at) {
        (Some(list), _) => list.clone(),
        (None, Some(at)) => ready_made(at),
        (None, None) => return Err("The reminders were never edited, so give at too: when it starts.".into()),
    };
    let index = match text("id") {
        Some(id) => list.iter().position(|r| r.id == id).ok_or_else(|| unknown_id(&list, id))?,
        None => {
            if text("name").is_none_or(|n| n.trim().is_empty()) || at.is_none() {
                return Err("A new reminder needs name and at.".into());
            }
            if list.len() >= MAX_REMINDERS {
                return Err(format!("There are already {MAX_REMINDERS} reminders, the most there can be."));
            }
            let id = (0..).map(|n| format!("r{now}-{n}")).find(|id| list.iter().all(|r| r.id != *id)).unwrap_or_default();
            list.push(Reminder { id, name: String::new(), at: 0, repeat: None, enabled: true, missed: false, done_at: 0 });
            list.len() - 1
        }
    };
    let row = &mut list[index];
    if let Some(name) = text("name") {
        row.name = name.into();
    }
    if let Some(at) = at {
        row.at = at.unix_timestamp() * 1000;
    }
    if let Some(repeat) = repeat {
        row.repeat = repeat;
    }
    if let Some(on) = args.get("enabled").and_then(Value::as_bool) {
        row.enabled = on;
    }
    // As an edit in the menu: what passed before it is done.
    (row.missed, row.done_at) = (false, now);
    if row.enabled && row.repeat.is_none() && row.at <= now {
        return Err("That time has passed: give a later at, or a repeat.".into());
    }
    let (id, asked) = (row.id.clone(), row.repeat.clone());
    let mut cleaned = Some(list);
    normalize_reminders(&mut cleaned);
    let saved = cleaned.iter().flatten().find(|r| r.id == id).cloned().ok_or("The reminder could not be saved.")?;
    if saved.repeat != asked {
        return Err(REPEAT_HELP.into());
    }
    s.reminders = cleaned;
    Ok(saved)
}

/// Removes the reminder `id` and returns that id.
pub(super) fn delete_reminder(s: &mut AppSettings, args: &Value) -> Result<String, String> {
    let id = args.get("id").and_then(Value::as_str).ok_or("Missing required 'id' string argument.")?;
    let Some(list) = s.reminders.as_mut() else { return Err(unknown_id(&[], id)) };
    let index = list.iter().position(|r| r.id == id).ok_or_else(|| unknown_id(list, id))?;
    Ok(list.remove(index).id)
}

fn unknown_id(list: &[Reminder], id: &str) -> String {
    let ids: Vec<&str> = list.iter().map(|r| r.id.as_str()).collect();
    format!("No reminder '{id}'. Reminders: {ids:?}.")
}

/// The two tools as `tools/list` shows them.
pub(super) fn reminder_tools() -> [Value; 2] {
    [
        json!({
            "name": "set_reminder",
            "description": "Add a reminder (name and at), or change one (id and the fields to change). Ten seconds before it is due the cat shows a bubble above its head, then the name for three minutes or until the user clicks it. get_settings lists the reminders; the ready-made rows 'water' (drink water) and 'eyes' (rest your eyes) start switched off.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string", "description": "The reminder to change; leave it out to add one." },
                    "name": { "type": "string", "maxLength": 40, "description": "What the bubble says, e.g. '🧘 Stretch'." },
                    "at": { "type": "string", "format": "date-time", "description": "When it is due, or when a repeat starts, with the user's UTC offset: 2026-12-31T09:30:00+07:00." },
                    "every": { "type": ["integer", "null"], "minimum": 1, "description": "Repeat interval, together with unit: 5 to 1440 minutes, 1 to 999 hours or 1 to 365 days. null or left out on a new reminder: once." },
                    "unit": { "type": "string", "enum": ["minute", "hour", "day"] },
                    "enabled": { "type": "boolean", "description": "On or off (a new one is on)." }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "delete_reminder",
            "description": "Delete a reminder. To only silence it, use set_reminder with enabled: false.",
            "inputSchema": {
                "type": "object",
                "required": ["id"],
                "properties": { "id": { "type": "string", "description": "Reminder id, from get_settings" } }
            }
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_797_405_600_000; // 2026-12-16T07:20:00Z

    fn ms(at: &str) -> i64 {
        OffsetDateTime::parse(at, &Rfc3339).unwrap().unix_timestamp() * 1000
    }

    fn list(s: &AppSettings) -> Vec<(&str, bool)> {
        s.reminders.as_ref().unwrap().iter().map(|r| (r.id.as_str(), r.enabled)).collect()
    }

    #[test]
    fn the_first_reminder_keeps_the_two_ready_made_rows() {
        let mut s = AppSettings::default();
        let args = json!({ "name": "Stretch", "at": "2026-12-16T15:00:00+07:00", "every": 2, "unit": "hour" });
        let r = set_reminder(&mut s, &args, NOW).unwrap();
        assert_eq!((r.name.as_str(), r.at, r.enabled), ("Stretch", ms("2026-12-16T08:00:00Z"), true));
        assert_eq!(r.repeat, Some(ReminderRepeat { every: 2, unit: "hour".into() }));
        assert_eq!(r.done_at, NOW, "nothing before this call is late");
        assert_eq!(list(&s), [("water", false), ("eyes", false), (r.id.as_str(), true)]);
        // As src/reminders/reminders.ts makes them: 09:00 that day, where the user is.
        let rows = s.reminders.as_ref().unwrap();
        assert_eq!(rows[0].at, ms("2026-12-16T02:00:00Z"));
        assert_eq!(rows[0].repeat, Some(ReminderRepeat { every: 45, unit: "minute".into() }));
        assert_eq!(rows[1].repeat, Some(ReminderRepeat { every: 20, unit: "minute".into() }));
    }

    #[test]
    fn an_id_changes_only_the_given_fields() {
        let mut s = AppSettings::default();
        let id = set_reminder(&mut s, &json!({ "name": "Tea", "at": "2026-12-16T15:00:00+07:00", "every": 1, "unit": "day" }), NOW).unwrap().id;
        s.reminders.as_mut().unwrap()[2].missed = true;
        let r = set_reminder(&mut s, &json!({ "id": id, "enabled": false }), NOW + 5).unwrap();
        assert_eq!((r.name.as_str(), r.enabled, r.missed, r.done_at), ("Tea", false, false, NOW + 5));
        assert_eq!(r.repeat, Some(ReminderRepeat { every: 1, unit: "day".into() }));
        let r = set_reminder(&mut s, &json!({ "id": id, "every": null, "enabled": true }), NOW).unwrap();
        assert_eq!(r.repeat, None, "null makes it one-time");
        let other = set_reminder(&mut s, &json!({ "name": "Lunch", "at": "2026-12-17T12:00:00+07:00" }), NOW).unwrap();
        assert!(other.id != id && s.reminders.as_ref().unwrap().len() == 4);
    }

    #[test]
    fn a_ready_made_row_can_be_switched_on_first() {
        let mut s = AppSettings::default();
        let r = set_reminder(&mut s, &json!({ "id": "water", "at": "2026-12-16T10:30:00+07:00", "enabled": true }), NOW).unwrap();
        assert_eq!((r.at, r.name.as_str(), r.repeat.is_some()), (ms("2026-12-16T03:30:00Z"), "", true));
        assert_eq!(list(&s), [("water", true), ("eyes", false)]);
    }

    #[test]
    fn a_bad_call_changes_nothing() {
        let at = "2026-12-17T12:00:00+07:00";
        for bad in [
            json!({ "name": "No time" }),
            json!({ "at": at }),
            json!({ "name": "  ", "at": at }),
            json!({ "name": "Local", "at": "2026-12-17T12:00" }),
            json!({ "name": "Past", "at": "2026-12-16T07:00:00Z" }),
            json!({ "name": "Unit", "at": at, "every": 2 }),
            json!({ "name": "Unit", "at": at, "every": 2, "unit": "week" }),
            json!({ "name": "Often", "at": at, "every": 1, "unit": "minute" }),
            json!({ "name": "Big", "at": at, "every": 4_294_967_300_u64, "unit": "minute" }),
            json!({ "id": "nope", "enabled": true }),
            json!({ "id": "water", "enabled": true }),
        ] {
            let mut s = AppSettings::default();
            assert!(set_reminder(&mut s, &bad, NOW).is_err(), "{bad}");
            assert_eq!(s.reminders, None, "{bad}");
        }
        let mut s = AppSettings::default();
        for i in 0..MAX_REMINDERS - 2 {
            set_reminder(&mut s, &json!({ "name": format!("r{i}"), "at": at }), NOW).unwrap();
        }
        assert!(set_reminder(&mut s, &json!({ "name": "one more", "at": at }), NOW).is_err(), "the list is full");
        assert_eq!(s.reminders.as_ref().unwrap().len(), MAX_REMINDERS);
    }

    #[test]
    fn delete_takes_only_that_row() {
        let mut s = AppSettings::default();
        assert!(delete_reminder(&mut s, &json!({ "id": "water" })).is_err(), "nothing saved yet");
        let id = set_reminder(&mut s, &json!({ "name": "Tea", "at": "2026-12-17T12:00:00+07:00" }), NOW).unwrap().id;
        assert!(delete_reminder(&mut s, &json!({ "id": "nope" })).is_err());
        assert_eq!(delete_reminder(&mut s, &json!({ "id": id })).unwrap(), id);
        assert_eq!(list(&s), [("water", false), ("eyes", false)]);
    }
}
