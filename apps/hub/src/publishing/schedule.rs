use std::collections::BTreeSet;

use jiff::{Span, Timestamp, tz::TimeZone};
use laravel::{
    db::{FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Input {
    #[validate(required, max_length(64))]
    time_zone: String,
    enabled: bool,
    #[serde(default)]
    #[validate(max_items(35))]
    slots: Vec<SlotInput>,
}

#[laravel::input]
pub(crate) struct SlotInput {
    #[validate(min_value(1), max_value(7))]
    weekday: i16,
    #[validate(required, max_length(5))]
    local_time: String,
}

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Slot {
    pub weekday: i16,
    pub local_time: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Schedule {
    pub enabled: bool,
    pub time_zone: String,
    pub slots: Vec<Slot>,
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            enabled: false,
            time_zone: String::from("UTC"),
            slots: Vec::new(),
        }
    }
}

impl Input {
    fn into_schedule(self) -> laravel::Result<Schedule> {
        if self.enabled && self.slots.is_empty() {
            invalid!(slots => "Add at least one posting time to enable Queue.");
        }
        let time_zone = match TimeZone::get(&self.time_zone) {
            Ok(time_zone) if time_zone.iana_name().is_some() => self.time_zone,
            _ => invalid!(time_zone => "Choose a recognized IANA time zone."),
        };
        let mut seen = BTreeSet::new();
        let mut slots = Vec::with_capacity(self.slots.len());
        for slot in self.slots {
            if local_time(&slot.local_time).is_none() || !seen.insert((slot.weekday, slot.local_time.clone())) {
                invalid!(slots => "Use unique days and valid 24-hour times.");
            }
            slots.push(Slot {
                weekday: slot.weekday,
                local_time: slot.local_time,
            });
        }
        slots.sort_by(|left, right| {
            left.weekday
                .cmp(&right.weekday)
                .then(left.local_time.cmp(&right.local_time))
        });
        Ok(Schedule {
            enabled: self.enabled,
            time_zone,
            slots,
        })
    }
}

impl Schedule {
    pub(crate) fn next_slot(&self, now: i64) -> Option<i64> {
        if !self.enabled || self.slots.is_empty() {
            return None;
        }
        let now = Timestamp::from_second(now).ok()?;
        let time_zone = TimeZone::get(&self.time_zone).ok()?;
        let start = now.to_zoned_datetime(time_zone.clone()).date();
        let mut next: Option<Timestamp> = None;

        for offset in 0_i64..=7 {
            let date = start.checked_add(Span::new().days(offset)).ok()?;
            let weekday = i64::from(date.weekday().to_monday_one_offset());
            for slot in self.slots.iter().filter(|slot| i64::from(slot.weekday) == weekday) {
                let Some((hour, minute)) = local_time(&slot.local_time) else {
                    continue;
                };
                let datetime = date.at(hour, minute, 0, 0);
                let Ok(timestamp) = time_zone.to_ambiguous_timestamp(datetime).unambiguous() else {
                    continue;
                };
                if timestamp.as_second() <= now.as_second() {
                    continue;
                }
                if next.is_none_or(|current| timestamp < current) {
                    next = Some(timestamp);
                }
            }
        }

        next.map(|timestamp| timestamp.as_second())
    }
}

fn local_time(value: &str) -> Option<(i8, i8)> {
    let bytes = value.as_bytes();
    if bytes.len() != 5
        || bytes[2] != b':'
        || !bytes[..2].iter().all(u8::is_ascii_digit)
        || !bytes[3..].iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    let hour = value[..2].parse::<i8>().ok()?;
    let minute = value[3..].parse::<i8>().ok()?;
    (hour <= 23 && minute <= 59).then_some((hour, minute))
}

pub(crate) async fn read(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    network: &str,
    lock: bool,
) -> laravel::Result<Schedule> {
    let query = if lock {
        "SELECT enabled,time_zone FROM social_posting_schedules
         WHERE workspace_id=$1 AND user_id=$2 AND network=$3 FOR UPDATE"
    } else {
        "SELECT enabled,time_zone FROM social_posting_schedules
         WHERE workspace_id=$1 AND user_id=$2 AND network=$3"
    };
    let Some(row) = tx
        .query(query)
        .bind(workspace)
        .bind(user)
        .bind(network)
        .select_one()
        .await?
    else {
        return Ok(Schedule::default());
    };
    let slots = tx
        .query(
            "SELECT weekday,local_time FROM social_posting_schedule_slots
             WHERE workspace_id=$1 AND user_id=$2 AND network=$3 ORDER BY weekday,local_time",
        )
        .bind(workspace)
        .bind(user)
        .bind(network)
        .select_as::<Slot>()
        .await?;
    Ok(Schedule {
        enabled: row.try_get("enabled")?,
        time_zone: row.try_get("time_zone")?,
        slots,
    })
}

pub(crate) async fn save(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    network: &str,
    input: Input,
) -> laravel::Result<()> {
    let schedule = input.into_schedule()?;
    tx.query(
        "INSERT INTO social_posting_schedules(workspace_id,user_id,network,enabled,time_zone)
         VALUES($1,$2,$3,$4,$5)
         ON CONFLICT(workspace_id,user_id,network) DO UPDATE
         SET enabled=excluded.enabled,time_zone=excluded.time_zone",
    )
    .bind(workspace)
    .bind(user)
    .bind(network)
    .bind(schedule.enabled)
    .bind(&schedule.time_zone)
    .statement()
    .await?;
    tx.query("DELETE FROM social_posting_schedule_slots WHERE workspace_id=$1 AND user_id=$2 AND network=$3")
        .bind(workspace)
        .bind(user)
        .bind(network)
        .statement()
        .await?;
    for slot in schedule.slots {
        tx.query(
            "INSERT INTO social_posting_schedule_slots(workspace_id,user_id,network,weekday,local_time)
             VALUES($1,$2,$3,$4,$5)",
        )
        .bind(workspace)
        .bind(user)
        .bind(network)
        .bind(slot.weekday)
        .bind(slot.local_time)
        .statement()
        .await?;
    }
    Ok(())
}
