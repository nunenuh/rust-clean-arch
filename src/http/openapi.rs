use utoipa::OpenApi;

use crate::modules::{auth, health, project, todo, user};

#[derive(OpenApi)]
#[openapi(
    info(title = "rust-clean-arch", description = "Reference app for the specs in specs/"),
    components(schemas(crate::http::error::ErrorBody, crate::http::error::ErrorDetail, crate::http::response::Pagination)),
    modifiers(&BearerAuth)
)]
struct RootDoc;

struct BearerAuth;

impl utoipa::Modify for BearerAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        use utoipa::openapi::security::{Http, HttpAuthScheme, SecurityScheme};
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme("bearer", SecurityScheme::Http(Http::new(HttpAuthScheme::Bearer)));
    }
}

/// The whole API spec: root + every module's `ApiDoc`. Served at `/openapi.json`.
pub fn spec() -> utoipa::openapi::OpenApi {
    let mut doc = RootDoc::openapi();
    doc.merge(auth::apiv1::ApiDoc::openapi());
    doc.merge(health::apiv1::ApiDoc::openapi());
    doc.merge(project::apiv1::ApiDoc::openapi());
    doc.merge(todo::apiv1::ApiDoc::openapi());
    doc.merge(user::apiv1::ApiDoc::openapi());
    // new-module: openapi
    doc
}
