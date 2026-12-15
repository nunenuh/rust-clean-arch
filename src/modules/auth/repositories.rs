use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::sea_query::{Expr, ExprTrait};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, Set, TransactionTrait,
};
use uuid::Uuid;

use super::domain::{AuthError, RefreshToken, RefreshTokenRepository, TokenHash};
use crate::dbase::psql::models::refresh_token;

pub struct PsqlRefreshTokenRepository {
    db: DatabaseConnection,
}

impl PsqlRefreshTokenRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl RefreshTokenRepository for PsqlRefreshTokenRepository {
    async fn insert(&self, t: &RefreshToken) -> Result<(), AuthError> {
        to_active(t).insert(&self.db).await.map_err(db_err)?;
        Ok(())
    }

    async fn find_by_hash(&self, hash: &TokenHash) -> Result<Option<RefreshToken>, AuthError> {
        let row = refresh_token::Entity::find()
            .filter(refresh_token::Column::TokenHash.eq(hash.0.as_str()))
            .one(&self.db)
            .await
            .map_err(db_err)?;
        Ok(row.map(from_row))
    }

    async fn rotate(&self, old: &RefreshToken, next: &RefreshToken, now: DateTime<Utc>) -> Result<bool, AuthError> {
        // ADR 0008 Transactions: writes that belong together are one repository method.
        let txn = self.db.begin().await.map_err(db_err)?;
        let spent = refresh_token::Entity::update_many()
            .col_expr(refresh_token::Column::UsedAt, Expr::value(now))
            .filter(refresh_token::Column::Id.eq(old.id))
            .filter(refresh_token::Column::UsedAt.is_null())
            .filter(refresh_token::Column::RevokedAt.is_null())
            .exec(&txn)
            .await
            .map_err(db_err)?;
        if spent.rows_affected != 1 {
            txn.rollback().await.map_err(db_err)?;
            return Ok(false);
        }
        to_active(next).insert(&txn).await.map_err(db_err)?;
        txn.commit().await.map_err(db_err)?;
        Ok(true)
    }

    async fn revoke_family(&self, family_id: Uuid, now: DateTime<Utc>) -> Result<(), AuthError> {
        // A `rotate` that commits while this runs adds a token this statement can't see yet.
        // Each new statement sees it, so repeat until nothing is left (`rotate` can no longer
        // succeed once its old token is revoked, so this ends).
        loop {
            let revoked = refresh_token::Entity::update_many()
                .col_expr(refresh_token::Column::RevokedAt, Expr::value(now))
                .filter(refresh_token::Column::FamilyId.eq(family_id))
                .filter(refresh_token::Column::RevokedAt.is_null())
                .exec(&self.db)
                .await
                .map_err(db_err)?;
            if revoked.rows_affected == 0 {
                return Ok(());
            }
        }
    }

    async fn delete_dead(&self, now: DateTime<Utc>, revoked_before: DateTime<Utc>) -> Result<u64, AuthError> {
        let result = refresh_token::Entity::delete_many()
            .filter(refresh_token::Column::ExpiresAt.lte(now).or(refresh_token::Column::RevokedAt.lt(revoked_before)))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(result.rows_affected)
    }
}

// ---------- conversions: DB model <-> entity (only here) ----------

fn from_row(m: refresh_token::Model) -> RefreshToken {
    RefreshToken {
        id: m.id,
        user_id: m.user_id,
        family_id: m.family_id,
        session_started_at: m.session_started_at,
        token_hash: TokenHash(m.token_hash),
        created_at: m.created_at,
        expires_at: m.expires_at,
        used_at: m.used_at,
        revoked_at: m.revoked_at,
    }
}

fn to_active(t: &RefreshToken) -> refresh_token::ActiveModel {
    refresh_token::ActiveModel {
        id: Set(t.id),
        user_id: Set(t.user_id),
        family_id: Set(t.family_id),
        session_started_at: Set(t.session_started_at),
        token_hash: Set(t.token_hash.0.clone()),
        created_at: Set(t.created_at),
        expires_at: Set(t.expires_at),
        used_at: Set(t.used_at),
        revoked_at: Set(t.revoked_at),
    }
}

fn db_err(e: DbErr) -> AuthError {
    tracing::error!(error = %e, "refresh token repository");
    AuthError::Unavailable
}
