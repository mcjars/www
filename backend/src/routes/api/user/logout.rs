use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod post {
    use crate::{
        models::user::UserSession,
        response::{ApiResponse, ApiResponseResult},
        routes::GetState,
    };
    use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
    use serde::Serialize;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize)]
    struct Response {
        success: bool,
    }

    #[utoipa::path(post, path = "/", responses(
        (status = OK, body = inline(Response)),
    ))]
    pub async fn route(state: GetState, cookies: CookieJar) -> ApiResponseResult {
        let session = cookies.get("session").unwrap();
        UserSession::delete_by_session(&state.database, &state.cache, session.value()).await?;

        ApiResponse::new_serialized(Response { success: true })
            .with_cookie(
                Cookie::build(("session", ""))
                    .http_only(true)
                    .same_site(SameSite::Lax)
                    .secure(true)
                    .domain(state.env.app_cookie_domain.clone())
                    .path("/")
                    .expires(time::OffsetDateTime::now_utc() + time::Duration::seconds(2))
                    .build(),
            )
            .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(post::route))
        .with_state(state.clone())
}
