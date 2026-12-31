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
    /// The account whose schedule this is; the caller's own private account when absent.
    #[serde(default)]
    pub account: Option<uuid::Uuid>,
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

#[derive(Clone, Serialize)]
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

/// Local days that Queue searches for a free slot, starting today.
pub(crate) const QUEUE_HORIZON_DAYS: i64 = 14;

impl Schedule {
    /// The earliest slot in the queue horizon that no pending post holds at that exact instant.
    pub(crate) fn first_free_slot(&self, now: i64, taken: &[i64]) -> Option<i64> {
        self.upcoming_slots(now, QUEUE_HORIZON_DAYS)
            .into_iter()
            .find(|slot| !taken.contains(slot))
    }

    /// Future slot instants on the local dates from today through `days - 1`, earliest first.
    pub(crate) fn upcoming_slots(&self, now: i64, days: i64) -> Vec<i64> {
        if !self.enabled || self.slots.is_empty() {
            return Vec::new();
        }
        let (Ok(now), Ok(time_zone)) = (Timestamp::from_second(now), TimeZone::get(&self.time_zone)) else {
            return Vec::new();
        };
        let start = now.to_zoned_datetime(time_zone.clone()).date();
        let mut instants = Vec::new();

        for offset in 0..days {
            let Ok(date) = start.checked_add(Span::new().days(offset)) else {
                break;
            };
            let weekday = i64::from(date.weekday().to_monday_one_offset());
            for slot in self.slots.iter().filter(|slot| i64::from(slot.weekday) == weekday) {
                let Some((hour, minute)) = local_time(&slot.local_time) else {
                    continue;
                };
                let Ok(timestamp) = time_zone
                    .to_ambiguous_timestamp(date.at(hour, minute, 0, 0))
                    .unambiguous()
                else {
                    continue;
                };
                if timestamp > now {
                    instants.push(timestamp.as_second());
                }
            }
        }

        instants.sort_unstable();
        instants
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

/// Where a posting schedule lives. A member's own schedule for a network is the schedule of their
/// private account for it, kept under the legacy key; a shared account has its own.
#[derive(Clone, Copy)]
pub(crate) enum Key<'a> {
    Member {
        workspace: uuid::Uuid,
        user: uuid::Uuid,
        network: &'a str,
    },
    Account(uuid::Uuid),
}

pub(crate) async fn read(tx: &mut Transaction<'_>, key: Key<'_>, lock: bool) -> laravel::Result<Schedule> {
    let (row, slots) = match key {
        Key::Member {
            workspace,
            user,
            network,
        } => {
            let Some(row) = tx
                .query(if lock {
                    "SELECT enabled,time_zone FROM social_posting_schedules
                     WHERE workspace_id=$1 AND user_id=$2 AND network=$3 FOR UPDATE"
                } else {
                    "SELECT enabled,time_zone FROM social_posting_schedules
                     WHERE workspace_id=$1 AND user_id=$2 AND network=$3"
                })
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
            (row, slots)
        }
        Key::Account(account) => {
            let Some(row) = tx
                .query(if lock {
                    "SELECT enabled,time_zone FROM social_account_schedules WHERE account_id=$1 FOR UPDATE"
                } else {
                    "SELECT enabled,time_zone FROM social_account_schedules WHERE account_id=$1"
                })
                .bind(account)
                .select_one()
                .await?
            else {
                return Ok(Schedule::default());
            };
            let slots = tx
                .query(
                    "SELECT weekday,local_time FROM social_account_schedule_slots
                     WHERE account_id=$1 ORDER BY weekday,local_time",
                )
                .bind(account)
                .select_as::<Slot>()
                .await?;
            (row, slots)
        }
    };
    Ok(Schedule {
        enabled: row.try_get("enabled")?,
        time_zone: row.try_get("time_zone")?,
        slots,
    })
}

pub(crate) async fn save(
    tx: &mut Transaction<'_>,
    key: Key<'_>,
    actor: uuid::Uuid,
    input: Input,
) -> laravel::Result<()> {
    let schedule = input.into_schedule()?;
    match key {
        Key::Member {
            workspace,
            user,
            network,
        } => {
            tx.query(
                "INSERT INTO social_posting_schedules(workspace_id,user_id,network,enabled,time_zone,created_by,updated_by)
                 VALUES($1,$2,$3,$4,$5,$6,$6)
                 ON CONFLICT(workspace_id,user_id,network) DO UPDATE
                 SET enabled=excluded.enabled,time_zone=excluded.time_zone,updated_by=excluded.updated_by",
            )
            .bind(workspace)
            .bind(user)
            .bind(network)
            .bind(schedule.enabled)
            .bind(&schedule.time_zone)
            .bind(actor)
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
        }
        Key::Account(account) => {
            tx.query(
                "INSERT INTO social_account_schedules(account_id,enabled,time_zone,created_by,updated_by)
                 VALUES($1,$2,$3,$4,$4)
                 ON CONFLICT(account_id) DO UPDATE
                 SET enabled=excluded.enabled,time_zone=excluded.time_zone,updated_by=excluded.updated_by",
            )
            .bind(account)
            .bind(schedule.enabled)
            .bind(&schedule.time_zone)
            .bind(actor)
            .statement()
            .await?;
            tx.query("DELETE FROM social_account_schedule_slots WHERE account_id=$1")
                .bind(account)
                .statement()
                .await?;
            for slot in schedule.slots {
                tx.query("INSERT INTO social_account_schedule_slots(account_id,weekday,local_time) VALUES($1,$2,$3)")
                    .bind(account)
                    .bind(slot.weekday)
                    .bind(slot.local_time)
                    .statement()
                    .await?;
            }
        }
    }
    Ok(())
}

/// Moves a member's schedule for a network to the account they are sharing, so the shared
/// account keeps the posting times it had and a later private account starts empty.
pub(crate) async fn share(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    network: &str,
    account: uuid::Uuid,
) -> laravel::Result<()> {
    tx.query(
        "INSERT INTO social_account_schedules(account_id,enabled,time_zone,created_by,updated_by)
         SELECT $4,enabled,time_zone,created_by,updated_by FROM social_posting_schedules
          WHERE workspace_id=$1 AND user_id=$2 AND network=$3",
    )
    .bind(workspace)
    .bind(user)
    .bind(network)
    .bind(account)
    .statement()
    .await?;
    tx.query(
        "INSERT INTO social_account_schedule_slots(account_id,weekday,local_time)
         SELECT $4,weekday,local_time FROM social_posting_schedule_slots
          WHERE workspace_id=$1 AND user_id=$2 AND network=$3",
    )
    .bind(workspace)
    .bind(user)
    .bind(network)
    .bind(account)
    .statement()
    .await?;
    tx.query("DELETE FROM social_posting_schedules WHERE workspace_id=$1 AND user_id=$2 AND network=$3")
        .bind(workspace)
        .bind(user)
        .bind(network)
        .statement()
        .await?;
    Ok(())
}

/// Moves a shared account's schedule back to its connector when it becomes private again, so
/// the connector keeps the posting times the account had. Whatever the connector kept for the
/// network before is replaced: while the account was shared they could not save one.
pub(crate) async fn unshare(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    network: &str,
    account: uuid::Uuid,
) -> laravel::Result<()> {
    tx.query("DELETE FROM social_posting_schedules WHERE workspace_id=$1 AND user_id=$2 AND network=$3")
        .bind(workspace)
        .bind(user)
        .bind(network)
        .statement()
        .await?;
    tx.query(
        "INSERT INTO social_posting_schedules(workspace_id,user_id,network,enabled,time_zone,created_by,updated_by)
         SELECT $1,$2,$3,enabled,time_zone,COALESCE(created_by,$2),updated_by FROM social_account_schedules
          WHERE account_id=$4",
    )
    .bind(workspace)
    .bind(user)
    .bind(network)
    .bind(account)
    .statement()
    .await?;
    tx.query(
        "INSERT INTO social_posting_schedule_slots(workspace_id,user_id,network,weekday,local_time)
         SELECT $1,$2,$3,weekday,local_time FROM social_account_schedule_slots WHERE account_id=$4",
    )
    .bind(workspace)
    .bind(user)
    .bind(network)
    .bind(account)
    .statement()
    .await?;
    tx.query("DELETE FROM social_account_schedules WHERE account_id=$1")
        .bind(account)
        .statement()
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schedule(time_zone: &str, slots: &[(i16, &str)]) -> Schedule {
        Schedule {
            enabled: true,
            time_zone: time_zone.into(),
            slots: slots
                .iter()
                .map(|(weekday, local_time)| Slot {
                    weekday: *weekday,
                    local_time: (*local_time).into(),
                })
                .collect(),
        }
    }

    fn at(value: &str) -> i64 {
        value.parse::<Timestamp>().expect("test instant").as_second()
    }

    #[test]
    fn upcoming_slots_list_future_times_in_order_and_start_with_the_queue_slot() {
        let schedule = schedule("UTC", &[(1, "09:00"), (1, "17:30"), (3, "08:15")]);
        let now = at("2026-12-21T10:00:00Z");
        let slots = schedule.upcoming_slots(now, 14);
        assert_eq!(
            slots,
            vec![
                at("2026-12-21T17:30:00Z"),
                at("2026-12-23T08:15:00Z"),
                at("2026-12-28T09:00:00Z"),
                at("2026-12-28T17:30:00Z"),
                at("2026-12-30T08:15:00Z"),
            ]
        );
        assert_eq!(slots.first().copied(), schedule.first_free_slot(now, &[]));
    }

    #[test]
    fn queue_takes_the_first_free_slot_and_skips_occupied_ones() {
        let schedule = schedule("UTC", &[(1, "09:00"), (1, "17:30"), (3, "08:15")]);
        let now = at("2026-12-21T10:00:00Z");
        let first = at("2026-12-21T17:30:00Z");
        let second = at("2026-12-23T08:15:00Z");
        let third = at("2026-12-28T09:00:00Z");
        assert_eq!(schedule.first_free_slot(now, &[first]), Some(second));
        assert_eq!(schedule.first_free_slot(now, &[second, first]), Some(third));
        assert_eq!(
            schedule.first_free_slot(now, &[at("2026-12-21T17:31:00Z")]),
            Some(first),
            "only an exact slot instant occupies a slot"
        );
    }

    #[test]
    fn queue_has_no_slot_when_every_slot_in_the_horizon_is_occupied() {
        let schedule = schedule("UTC", &[(1, "09:00")]);
        let now = at("2026-12-21T08:00:00Z");
        let taken = schedule.upcoming_slots(now, QUEUE_HORIZON_DAYS);
        assert_eq!(taken.len(), 2);
        assert_eq!(schedule.first_free_slot(now, &taken), None);
    }

    #[test]
    fn upcoming_slots_skip_nonexistent_and_repeated_local_times() {
        let schedule = schedule("America/New_York", &[(7, "02:30"), (7, "01:30"), (7, "10:00")]);
        let spring = schedule.upcoming_slots(at("2026-03-08T05:00:00Z"), 1);
        assert_eq!(spring, vec![at("2026-03-08T06:30:00Z"), at("2026-03-08T14:00:00Z")]);
        let autumn = schedule.upcoming_slots(at("2026-11-01T04:30:00Z"), 1);
        assert_eq!(autumn, vec![at("2026-11-01T07:30:00Z"), at("2026-11-01T15:00:00Z")]);
    }

    #[test]
    fn upcoming_slots_are_empty_for_a_disabled_or_empty_schedule() {
        let mut disabled = schedule("UTC", &[(1, "09:00")]);
        disabled.enabled = false;
        assert!(disabled.upcoming_slots(at("2026-12-21T00:00:00Z"), 14).is_empty());
        assert!(
            schedule("UTC", &[])
                .upcoming_slots(at("2026-12-21T00:00:00Z"), 14)
                .is_empty()
        );
    }
}
