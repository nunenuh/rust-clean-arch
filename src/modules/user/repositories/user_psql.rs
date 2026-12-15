use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ActiveValue::NotSet, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect, Set, SqlErr, TransactionTrait,
};

use crate::dbase::psql::models::user;
use crate::modules::user::domain::{Email, PasswordHash, User, UserError, UserId, UserMessage, UserRepository};
use crate::shared::domain::{Page, PageRequest, Role};
use crate::shared::repositories::{Message, add_messages};

pub struct PsqlUserRepository {
    db: DatabaseConnection,
}

impl PsqlUserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl UserRepository for PsqlUserRepository {
    async fn insert(&self, u: &User, messages: &[UserMessage]) -> Result<(), UserError> {
        // ADR 0008 Transactions + ADR 0019: the user and its messages are saved together.
        let txn = self.db.begin().await.map_err(db_err)?;
        to_active(u).insert(&txn).await.map_err(|e| match e.sql_err() {
            Some(SqlErr::UniqueConstraintViolation(_)) => UserError::EmailTaken,
            _ => db_err(e),
        })?;
        let messages: Vec<Message> = messages.iter().map(to_message).collect();
        add_messages(&txn, &messages, u.created_at).await.map_err(db_err)?;
        txn.commit().await.map_err(db_err)
    }

    async fn get(&self, id: UserId) -> Result<Option<User>, UserError> {
        let row = user::Entity::find_by_id(id.0).one(&self.db).await.map_err(db_err)?;
        row.map(from_row).transpose()
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, UserError> {
        let row =
            user::Entity::find().filter(user::Column::Email.eq(email.as_str())).one(&self.db).await.map_err(db_err)?;
        row.map(from_row).transpose()
    }

    async fn update(&self, u: &User) -> Result<User, UserError> {
        // Write only if nobody changed the row since it was read (optimistic lock).
        let saved = User { version: u.version + 1, ..u.clone() };
        let mut changes = to_active(&saved);
        changes.id = NotSet;
        changes.created_at = NotSet;
        let result = user::Entity::update_many()
            .set(changes)
            .filter(user::Column::Id.eq(u.id.0))
            .filter(user::Column::Version.eq(u.version))
            .exec(&self.db)
            .await
            .map_err(|e| match e.sql_err() {
                Some(SqlErr::UniqueConstraintViolation(_)) => UserError::EmailTaken,
                _ => db_err(e),
            })?;
        if result.rows_affected == 1 {
            return Ok(saved);
        }
        let exists = user::Entity::find_by_id(u.id.0).count(&self.db).await.map_err(db_err)? > 0;
        Err(if exists { UserError::Conflict } else { UserError::NotFound })
    }

    async fn list(&self, page: PageRequest) -> Result<Page<User>, UserError> {
        let total = user::Entity::find().count(&self.db).await.map_err(db_err)?;
        let rows = user::Entity::find()
            .order_by_desc(user::Column::CreatedAt)
            .order_by_desc(user::Column::Id)
            .offset(page.offset())
            .limit(page.page_size)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        let items = rows.into_iter().map(from_row).collect::<Result<Vec<_>, _>>()?;
        Ok(Page { items, total, request: page })
    }
}

// ---------- conversions: DB model <-> entity (only here) ----------

/// A stored row that breaks a domain rule is a data bug: log it and fail, never patch it up.
fn from_row(m: user::Model) -> Result<User, UserError> {
    let broken = |what: &str| {
        tracing::error!(user_id = %m.id, "stored user has an invalid {what}");
        UserError::Unavailable
    };
    let email = Email::parse(&m.email).map_err(|_| broken("email"))?;
    let role = Role::parse(&m.role).ok_or_else(|| broken("role"))?;
    Ok(User {
        id: UserId(m.id),
        email,
        password_hash: PasswordHash::new(m.password_hash),
        role,
        created_at: m.created_at,
        updated_at: m.updated_at,
        version: m.version,
    })
}

fn to_active(u: &User) -> user::ActiveModel {
    user::ActiveModel {
        id: Set(u.id.0),
        email: Set(u.email.as_str().to_owned()),
        password_hash: Set(u.password_hash.as_str().to_owned()),
        role: Set(u.role.as_str().to_owned()),
        created_at: Set(u.created_at),
        updated_at: Set(u.updated_at),
        version: Set(u.version),
    }
}

/// The outbox contract documented on `UserMessage`.
fn to_message(m: &UserMessage) -> Message {
    match m {
        UserMessage::Registered { user_id, email } => {
            Message::event("user.registered", serde_json::json!({ "user_id": user_id.0, "email": email.as_str() }))
        }
        UserMessage::SendWelcomeEmail { user_id } => {
            Message::job("user.send_welcome_email", serde_json::json!({ "user_id": user_id.0 }))
        }
    }
}

fn db_err(e: DbErr) -> UserError {
    tracing::error!(error = %e, "user repository");
    UserError::Unavailable
}
