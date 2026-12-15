use std::sync::Arc;

use serde_json::json;
use uuid::Uuid;

use crate::modules::project::build_with;
use crate::modules::project::events::register;
use crate::modules::project::tests::repositories::project_memory::MemoryProjectRepository;
use crate::shared::domain::PageRequest;
use crate::shared::tests::fakes::{FixedClock, member_ctx};
use crate::worker::Registry;

#[tokio::test]
async fn user_registered_creates_the_inbox() {
    let state = build_with(Arc::new(MemoryProjectRepository::default()), Arc::new(FixedClock::at(2026, 1, 1)));
    let registry = register(Registry::default(), &state);
    let user = Uuid::now_v7();

    let handlers = registry.event_handlers("user.registered");
    assert_eq!(handlers.len(), 1);
    handlers[0].handle(&json!({ "user_id": user, "email": "a@x.io" })).await.unwrap();
    handlers[0].handle(&json!({ "user_id": user, "email": "a@x.io" })).await.unwrap();

    let page = state.list.execute(&member_ctx(user), PageRequest::default()).await.unwrap();
    assert_eq!(page.total, 1, "delivered twice, created once");
}
