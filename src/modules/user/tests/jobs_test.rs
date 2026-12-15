//! The `jobs/` input: payload in, usecase called.

use serde_json::json;

use crate::modules::user::jobs::register;
use crate::modules::user::tests::fakes::world;
use crate::modules::user::usecases::RegisterInput;
use crate::shared::domain::Ctx;
use crate::worker::Registry;

#[tokio::test]
async fn welcome_job_parses_its_payload_and_mails() {
    let w = world();
    let input = RegisterInput { email: "ann@x.io".into(), password: "long-enough".into() };
    let user = w.state.register.execute(&Ctx::system(), input).await.unwrap();
    let registry = register(Registry::default(), &w.state);

    let handler = registry.job_handler("user.send_welcome_email").unwrap();
    handler.handle(&json!({ "user_id": user.id.0 })).await.unwrap();
    assert_eq!(w.mailer.sent.lock().unwrap().len(), 1);
    assert!(handler.handle(&json!({ "wrong": 1 })).await.is_err(), "a bad payload fails the job");
}
