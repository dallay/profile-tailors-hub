//! Where an idea sits in its column. Positions leave gaps, so a move writes one row; when a gap
//! runs out the column is numbered again in the same transaction.

use super::access::{self, Action};
use crate::{publishing::access::Row, workspaces::access::Lock};
use laravel::db::{self, Transaction};

pub(crate) const GAP: i64 = 1024;

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Placement {
    /// The column; none for Unassigned.
    group_id: Option<uuid::Uuid>,
    /// The idea it goes right before; none for the end of the column.
    before: Option<uuid::Uuid>,
}

/// The position for a row put before `neighbours[index]`, or at the end when `index` is none.
/// `None` when the two neighbours leave no room between them.
fn slot(neighbours: &[i64], index: Option<usize>) -> Option<i64> {
    let Some(index) = index else {
        return Some(neighbours.last().map_or(GAP, |last| last + GAP));
    };
    let next = neighbours[index];
    let previous = index.checked_sub(1).map_or(0, |at| neighbours[at]);
    (next - previous >= 2).then(|| previous + (next - previous) / 2)
}

/// The position after the last idea of a column, for an idea that joins it.
pub(crate) async fn end_of(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    group: Option<uuid::Uuid>,
) -> laravel::Result<i64> {
    let last = tx
        .query("SELECT max(position) FROM ideas WHERE workspace_id=$1 AND group_id IS NOT DISTINCT FROM $2")
        .bind(workspace)
        .bind(group)
        .scalar::<Option<i64>>()
        .await?
        .flatten();
    Ok(last.unwrap_or(0) + GAP)
}

/// Moves an idea to a column, before another idea or at its end. Moving does not change what the
/// idea says, so it keeps its revision: a teammate's open edit still saves.
pub(crate) async fn place(
    workspace: uuid::Uuid,
    actor: uuid::Uuid,
    idea: uuid::Uuid,
    input: Placement,
) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        let found = tx
            .query("SELECT created_by,visibility FROM ideas WHERE id=$1 AND workspace_id=$2 FOR UPDATE")
            .bind(idea)
            .bind(workspace)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        access.row(
            Action::EditIdea,
            Row::stored(found.try_get("created_by")?, &found.try_get::<String>("visibility")?),
        )?;
        if let Some(group) = input.group_id {
            super::groups::exists(tx, workspace, group).await?;
        }
        // Others' private ideas keep their place in the order, but cannot be named as a neighbour:
        // a hidden one answers like an absent one.
        let column = tx
            .query(
                "SELECT id,position,created_by,visibility FROM ideas
                  WHERE workspace_id=$1 AND group_id IS NOT DISTINCT FROM $2 AND id<>$3
                  ORDER BY position,id",
            )
            .bind(workspace)
            .bind(input.group_id)
            .bind(idea)
            .select()
            .await?
            .into_iter()
            .map(|row| {
                let seen = access.allows(
                    Action::View,
                    Row::stored(row.try_get("created_by")?, &row.try_get::<String>("visibility")?),
                );
                Ok((row.try_get::<uuid::Uuid>("id")?, row.try_get::<i64>("position")?, seen))
            })
            .collect::<laravel::Result<Vec<_>>>()?;
        let index = match input.before {
            Some(before) => Some(
                column
                    .iter()
                    .position(|(id, _, seen)| *id == before && *seen)
                    .ok_or_else(|| laravel::abort(422))?,
            ),
            None => None,
        };
        let positions: Vec<i64> = column.iter().map(|(_, position, _)| *position).collect();
        match slot(&positions, index) {
            Some(position) => {
                tx.query("UPDATE ideas SET group_id=$2,position=$3 WHERE id=$1")
                    .bind(idea)
                    .bind(input.group_id)
                    .bind(position)
                    .statement()
                    .await?;
            }
            None => {
                let mut order: Vec<uuid::Uuid> = column.iter().map(|(id, _, _)| *id).collect();
                order.insert(index.unwrap_or(order.len()), idea);
                let list = order.iter().map(uuid::Uuid::to_string).collect::<Vec<_>>().join(",");
                tx.query(
                    "UPDATE ideas i SET group_id=$2, position=o.n*$4
                       FROM unnest(string_to_array($3,',')::uuid[]) WITH ORDINALITY AS o(id,n)
                      WHERE i.id=o.id AND i.workspace_id=$1",
                )
                .bind(workspace)
                .bind(input.group_id)
                .bind(list)
                .bind(GAP)
                .statement()
                .await?;
            }
        }
        Ok(())
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_of_a_column_is_one_gap_after_its_last_idea() {
        assert_eq!(slot(&[], None), Some(GAP));
        assert_eq!(slot(&[GAP, 5 * GAP], None), Some(6 * GAP));
    }

    #[test]
    fn a_move_lands_halfway_between_its_neighbours() {
        assert_eq!(slot(&[GAP, 2 * GAP], Some(0)), Some(GAP / 2));
        assert_eq!(slot(&[GAP, 2 * GAP], Some(1)), Some(GAP + GAP / 2));
    }

    #[test]
    fn neighbours_without_room_ask_for_a_renumbering() {
        assert_eq!(slot(&[4, 5], Some(1)), None);
        assert_eq!(slot(&[1], Some(0)), None);
        assert_eq!(slot(&[2], Some(0)), Some(1));
    }
}
