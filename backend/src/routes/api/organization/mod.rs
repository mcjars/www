use super::{ApiError, State};
use crate::models::organization::Organization;
use axum::{body::Body, extract::Request, http::StatusCode, middleware::Next, response::Response};
use utoipa_axum::router::OpenApiRouter;

mod v1;
mod v4;

pub type GetOrganization = crate::extract::ConsumingExtension<Organization>;

async fn auth(req: Request, next: Next) -> Result<Response, StatusCode> {
    if req.extensions().get::<Organization>().is_none() {
        return Ok(Response::builder()
            .status(StatusCode::UNAUTHORIZED)
            .header("Content-Type", "application/json")
            .body(Body::from(
                serde_json::to_string(&ApiError::new(&["unauthorized"])).unwrap(),
            ))
            .unwrap());
    }

    Ok(next.run(req).await)
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .nest("/v1", v1::router(state))
        .nest("/v4", v4::router(state))
        .route_layer(axum::middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state.clone())
}
