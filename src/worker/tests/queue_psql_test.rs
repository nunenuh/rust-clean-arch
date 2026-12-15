//! `PsqlQueue` on real Postgres. Runs only when `TEST_PSQL_URL` is set.

use chrono::{Duration, TimeZone, Utc};
use sea_orm::{EntityTrait, PaginatorTrait};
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
    q.done(claimed[0].id, now).await.unwrap();
    q.failed(claimed[1].id, "boom", Some(now + Duration::minutes(1)), now).await.unwrap();
    assert!(q.claim(10, now, lock).await.unwrap().is_empty());
    let again = q.claim(10, now + Duration::minutes(1), lock).await.unwrap();
    assert_eq!((again.len(), again[0].attempts), (1, 2));

    // dead is never claimed again
    q.failed(again[0].id, "boom", None, now).await.unwrap();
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
