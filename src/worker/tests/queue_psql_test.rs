//! `PsqlQueue` on real Postgres. Runs only when `TEST_PSQL_URL` is set.

use chrono::{Duration, TimeZone, Utc};
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter};
use serde_json::json;

use crate::dbase::psql::models::job;
use crate::dbase::tests::test_db::TestDb;
use crate::shared::repositories::{Message, add_messages};
use crate::worker::{PsqlQueue, Queue};

#[tokio::test]
async fn claim_lock_done_retry_dead_and_schedule() {
    let Some(t) = TestDb::create().await else { return };
    let q = PsqlQueue::new(t.db.clone());
    let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let lock = Duration::minutes(5);

    add_messages(&t.db, &[Message::job("m.a", json!({"n": 1})), Message::event("m.b", json!({}))], now).await.unwrap();

    // claimed once, then locked
    let claimed = q.claim(10, now, lock).await.unwrap();
    assert_eq!(claimed.len(), 2);
    assert_eq!((claimed[0].attempts, claimed[0].payload.clone()), (1, json!({"n": 1})));
    assert!(q.claim(10, now, lock).await.unwrap().is_empty());

    // done stays done; a retry waits until its time
    q.done(&claimed[0], now).await.unwrap();
    q.failed(&claimed[1], "boom", Some(now + Duration::minutes(1)), now).await.unwrap();
    assert!(q.claim(10, now, lock).await.unwrap().is_empty());
    let again = q.claim(10, now + Duration::minutes(1), lock).await.unwrap();
    assert_eq!((again.len(), again[0].attempts), (1, 2));

    // dead is never claimed again
    q.failed(&again[0], "boom", None, now).await.unwrap();
    assert!(q.claim(10, now + Duration::days(1), lock).await.unwrap().is_empty());

    // a worker that died: its lock runs out and the row comes back
    add_messages(&t.db, &[Message::job("m.c", json!({}))], now).await.unwrap();
    assert_eq!(q.claim(10, now, lock).await.unwrap().len(), 1);
    assert_eq!(q.claim(10, now + lock + Duration::seconds(1), lock).await.unwrap().len(), 1);

    // scheduling twice with one key adds one row
    q.schedule("m.daily", "m.daily:2026-01-01", now).await.unwrap();
    q.schedule("m.daily", "m.daily:2026-01-01", now).await.unwrap();
    assert_eq!(job::Entity::find().count(&t.db).await.unwrap(), 4);

    t.drop_db().await;
}

#[tokio::test]
async fn a_stale_worker_cannot_overwrite_the_new_claim() {
    let Some(t) = TestDb::create().await else { return };
    let q = PsqlQueue::new(t.db.clone());
    let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let lock = Duration::minutes(5);
    add_messages(&t.db, &[Message::job("m.a", json!({}))], now).await.unwrap();

    let first = q.claim(10, now, lock).await.unwrap().remove(0);
    let later = now + lock + Duration::seconds(1);
    let second = q.claim(10, later, lock).await.unwrap().remove(0);
    q.done(&first, later).await.unwrap(); // the stale worker finishes late: ignored
    let row = job::Entity::find_by_id(second.id).one(&t.db).await.unwrap().unwrap();
    assert_eq!((row.status.as_str(), row.attempts), ("pending", 2));

    q.done(&second, later).await.unwrap();
    let row = job::Entity::find_by_id(second.id).one(&t.db).await.unwrap().unwrap();
    assert_eq!(row.status, "done");

    t.drop_db().await;
}

#[tokio::test]
async fn a_row_whose_worker_kept_dying_goes_dead() {
    let Some(t) = TestDb::create().await else { return };
    let q = PsqlQueue::new(t.db.clone());
    let mut now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let lock = Duration::minutes(5);
    add_messages(&t.db, &[Message::job("m.crash", json!({}))], now).await.unwrap();

    // every claim ends without an outcome (the worker was killed)
    for _ in 0..crate::shared::repositories::MAX_ATTEMPTS {
        assert_eq!(q.claim(10, now, lock).await.unwrap().len(), 1);
        now += lock + Duration::seconds(1);
    }
    assert!(q.claim(10, now, lock).await.unwrap().is_empty());
    let dead = job::Entity::find().filter(job::Column::Status.eq("dead")).count(&t.db).await.unwrap();
    assert_eq!(dead, 1);

    t.drop_db().await;
}

#[tokio::test]
async fn purge_deletes_old_done_rows_only() {
    let Some(t) = TestDb::create().await else { return };
    let q = PsqlQueue::new(t.db.clone());
    let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let lock = Duration::minutes(5);
    add_messages(&t.db, &[Message::job("m.a", json!({})), Message::job("m.b", json!({}))], now).await.unwrap();
    let claimed = q.claim(10, now, lock).await.unwrap();
    q.done(&claimed[0], now).await.unwrap();
    q.failed(&claimed[1], "boom", None, now).await.unwrap();

    assert_eq!(q.purge_done(now).await.unwrap(), 0); // not older than `before`
    assert_eq!(q.purge_done(now + Duration::seconds(1)).await.unwrap(), 1);
    assert_eq!(job::Entity::find().count(&t.db).await.unwrap(), 1); // the dead row stays

    t.drop_db().await;
}

#[tokio::test]
async fn two_workers_never_claim_the_same_row() {
    let Some(t) = TestDb::create().await else { return };
    let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let messages: Vec<Message> = (0..20).map(|n| Message::job("m.x", json!({ "n": n }))).collect();
    add_messages(&t.db, &messages, now).await.unwrap();

    let (a, b) = (PsqlQueue::new(t.db.clone()), PsqlQueue::new(t.db.clone()));
    let (ra, rb) = tokio::join!(a.claim(15, now, Duration::minutes(5)), b.claim(15, now, Duration::minutes(5)));
    let (ra, rb) = (ra.unwrap(), rb.unwrap());
    assert_eq!(ra.len() + rb.len(), 20);
    assert!(ra.iter().all(|x| rb.iter().all(|y| x.id != y.id)));

    t.drop_db().await;
}
