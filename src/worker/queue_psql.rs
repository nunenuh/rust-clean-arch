use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use sea_orm::sea_query::{Expr, ExprTrait, LockBehavior, LockType, OnConflict};
use sea_orm::{
    ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set, TransactionTrait,
};
use uuid::Uuid;

use super::{Claimed, Queue, QueueError};
use crate::dbase::psql::models::job;

/// `Queue` on the Postgres `jobs` table.
pub struct PsqlQueue {
    db: DatabaseConnection,
}

impl PsqlQueue {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl Queue for PsqlQueue {
    async fn claim(&self, limit: u64, now: DateTime<Utc>, lock_for: Duration) -> Result<Vec<Claimed>, QueueError> {
        let txn = self.db.begin().await.map_err(db_err)?;
        // SKIP LOCKED: rows another worker is claiming right now are skipped, not waited for.
        let rows = job::Entity::find()
            .filter(job::Column::Status.eq("pending"))
            .filter(job::Column::RunAt.lte(now))
            .filter(job::Column::LockedUntil.is_null().or(job::Column::LockedUntil.lt(now)))
            .order_by_asc(job::Column::RunAt)
            .limit(limit)
            .lock_with_behavior(LockType::Update, LockBehavior::SkipLocked)
            .all(&txn)
            .await
            .map_err(db_err)?;
        if rows.is_empty() {
            txn.commit().await.map_err(db_err)?;
            return Ok(Vec::new());
        }
        let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
        job::Entity::update_many()
            .col_expr(job::Column::LockedUntil, Expr::value(now + lock_for))
            .col_expr(job::Column::Attempts, Expr::col(job::Column::Attempts).add(1))
            .col_expr(job::Column::UpdatedAt, Expr::value(now))
            .filter(job::Column::Id.is_in(ids))
            .exec(&txn)
            .await
            .map_err(db_err)?;
        txn.commit().await.map_err(db_err)?;
        Ok(rows
            .into_iter()
            .map(|r| Claimed {
                id: r.id,
                kind: r.kind,
                is_event: r.is_event,
                payload: r.payload,
                attempts: r.attempts + 1,
                max_attempts: r.max_attempts,
            })
            .collect())
    }

    async fn done(&self, id: Uuid, now: DateTime<Utc>) -> Result<(), QueueError> {
        job::Entity::update_many()
            .col_expr(job::Column::Status, Expr::value("done"))
            .col_expr(job::Column::LockedUntil, Expr::value(Option::<DateTime<Utc>>::None))
            .col_expr(job::Column::UpdatedAt, Expr::value(now))
            .filter(job::Column::Id.eq(id))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn failed(
        &self,
        id: Uuid,
        error: &str,
        retry_at: Option<DateTime<Utc>>,
        now: DateTime<Utc>,
    ) -> Result<(), QueueError> {
        let mut update = job::Entity::update_many()
            .col_expr(job::Column::LastError, Expr::value(error))
            .col_expr(job::Column::LockedUntil, Expr::value(Option::<DateTime<Utc>>::None))
            .col_expr(job::Column::UpdatedAt, Expr::value(now));
        update = match retry_at {
            Some(at) => update.col_expr(job::Column::RunAt, Expr::value(at)),
            None => update.col_expr(job::Column::Status, Expr::value("dead")),
        };
        update.filter(job::Column::Id.eq(id)).exec(&self.db).await.map_err(db_err)?;
        Ok(())
    }

    async fn schedule(&self, kind: &str, dedupe_key: &str, now: DateTime<Utc>) -> Result<(), QueueError> {
        let row = job::ActiveModel {
            id: Set(Uuid::now_v7()),
            kind: Set(kind.to_owned()),
            is_event: Set(false),
            payload: Set(serde_json::json!({})),
            status: Set("pending".to_owned()),
            attempts: Set(0),
            max_attempts: Set(5),
            run_at: Set(now),
            locked_until: Set(None),
            last_error: Set(None),
            dedupe_key: Set(Some(dedupe_key.to_owned())),
            created_at: Set(now),
            updated_at: Set(now),
        };
        job::Entity::insert(row)
            .on_conflict(OnConflict::column(job::Column::DedupeKey).do_nothing().to_owned())
            .exec_without_returning(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}

fn db_err(e: DbErr) -> QueueError {
    tracing::error!(error = %e, "job queue");
    QueueError
}
