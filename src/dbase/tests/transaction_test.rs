//! Proves the transaction pattern of ADR 0008 Transactions on real Postgres:
//! writes inside one SeaORM transaction are undone together when a later write fails.

use chrono::Utc;
use sea_orm::{ActiveModelTrait, EntityTrait, PaginatorTrait, Set, TransactionTrait};
use uuid::Uuid;

use super::test_db::TestDb;
use crate::dbase::psql::models::{project, todo};

fn new_project() -> project::ActiveModel {
    project::ActiveModel {
        id: Set(Uuid::now_v7()),
        owner_id: Set(Uuid::now_v7()),
        name: Set("p".into()),
        description: Set(None),
        created_at: Set(Utc::now()),
        updated_at: Set(Utc::now()),
        version: Set(1),
    }
}

fn new_todo(project_id: Uuid) -> todo::ActiveModel {
    todo::ActiveModel {
        id: Set(Uuid::now_v7()),
        project_id: Set(project_id),
        title: Set("t".into()),
        description: Set(None),
        done: Set(false),
        started_at: Set(None),
        ended_at: Set(None),
        created_at: Set(Utc::now()),
        updated_at: Set(Utc::now()),
        version: Set(1),
    }
}

#[tokio::test]
async fn failed_second_write_undoes_the_first() {
    let Some(t) = TestDb::create().await else { return };

    let txn = t.db.begin().await.unwrap();
    new_project().insert(&txn).await.unwrap();
    // Unknown project id: the foreign key makes this insert fail.
    let failed = new_todo(Uuid::now_v7()).insert(&txn).await;
    assert!(failed.is_err());
    txn.rollback().await.unwrap();

    assert_eq!(project::Entity::find().count(&t.db).await.unwrap(), 0);
    t.drop_db().await;
}

#[tokio::test]
async fn committed_writes_are_saved_together() {
    let Some(t) = TestDb::create().await else { return };

    let txn = t.db.begin().await.unwrap();
    let p = new_project().insert(&txn).await.unwrap();
    new_todo(p.id).insert(&txn).await.unwrap();
    txn.commit().await.unwrap();

    assert_eq!(project::Entity::find().count(&t.db).await.unwrap(), 1);
    assert_eq!(todo::Entity::find().count(&t.db).await.unwrap(), 1);
    t.drop_db().await;
}
