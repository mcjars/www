use super::{ApiError, GetState, State};
use crate::{
    models::user::{User, UserSession},
    response::ApiResponse,
};
use axum::{
    body::Body,
    extract::Request,
    http::{StatusCode, header::SET_COOKIE},
    middleware::Next,
    response::{IntoResponse, Response},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use compact_str::ToCompactString;
use utoipa_axum::{router::OpenApiRouter, routes};

mod admin;
mod invites;
mod logout;
mod organizations;

pub type GetUser = axum::extract::Extension<User>;

async fn auth(
    state: GetState,
    cookies: CookieJar,
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let session_id = cookies
        .get("session")
        .map(|c| c.value().to_string())
        .unwrap_or_default();

    if session_id.len() != 81 || !session_id.contains(':') {
        return Ok(Response::builder()
            .status(StatusCode::UNAUTHORIZED)
            .header("Content-Type", "application/json")
            .body(Body::from(
                serde_json::to_string(&ApiError::new(&["invalid authorization cookie"])).unwrap(),
            ))
            .unwrap());
    }

    let user = state
        .cache
        .cached(&UserSession::cache_key(&session_id), 300, || {
            User::by_session(&state.database, &session_id)
        })
        .await;

    let (user, mut session) = match user {
        Ok(Some(data)) => data,
        Ok(None) => return Ok(ApiResponse::error("invalid session").into_response()),
        Err(err) => return Ok(ApiResponse::from(err).into_response()),
    };

    if let Some(ip) = crate::utils::extract_ip(req.headers()) {
        session.ip = ip.into();
    }
    session.user_agent = req
        .headers()
        .get("User-Agent")
        .map(|ua| crate::utils::slice_up_to(ua.to_str().unwrap_or("unknown"), 255))
        .unwrap_or("unknown")
        .to_compact_string();
    if let Err(err) = session.save(&state.database).await {
        return Ok(ApiResponse::from(err).into_response());
    }

    req.extensions_mut().insert(user);

    let mut response = next.run(req).await;

    let handler_set_session = response
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .any(|value| value.as_bytes().starts_with(b"session="));

    if !handler_set_session {
        let cookie = Cookie::build(("session", session_id))
            .http_only(true)
            .same_site(SameSite::Lax)
            .secure(true)
            .domain(state.env.app_cookie_domain.clone())
            .path("/")
            .expires(time::OffsetDateTime::now_utc() + time::Duration::days(7))
            .build();

        if let Ok(value) = cookie.to_string().parse() {
            response.headers_mut().append(SET_COOKIE, value);
        }
    }

    Ok(response)
}

mod get {
    use super::GetUser;
    use crate::{
        models::user::ApiUser,
        response::{ApiResponse, ApiResponseResult},
    };
    use serde::Serialize;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize)]
    struct Response {
        success: bool,
        user: ApiUser,
    }

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = inline(Response)),
    ))]
    pub async fn route(user: GetUser) -> ApiResponseResult {
        ApiResponse::new_serialized(Response {
            success: true,
            user: user.api_user(false),
        })
        .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .nest("/logout", logout::router(state))
        .nest("/invites", invites::router(state))
        .nest("/organizations", organizations::router(state))
        .nest("/admin", admin::router(state))
        .route_layer(axum::middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state.clone())
}
