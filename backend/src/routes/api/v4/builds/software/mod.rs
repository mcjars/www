use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod _software_;

mod get {
    use crate::{
        models::r#type::ServerSoftware,
        response::{ApiResponse, ApiResponseResult},
        routes::GetState,
    };
    use serde::Serialize;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize)]
    struct Response {
        software: Vec<crate::models::r#type::ApiServerSoftwareV4>,
    }

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = inline(Response)),
    ))]
    pub async fn route(state: GetState) -> ApiResponseResult {
        let software = ServerSoftware::all(&state.database, &state.cache, &state.env).await?;

        ApiResponse::new_serialized(Response { software }).ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .nest("/{software}", _software_::router(state))
        .with_state(state.clone())
}
