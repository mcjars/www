use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod identify;

mod get {
    use crate::{
        models::config::ApiConfigStatsV4,
        response::{ApiResponse, ApiResponseResult},
        routes::GetState,
    };
    use serde::Serialize;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize)]
    struct Response {
        configs: Vec<ApiConfigStatsV4>,
    }

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = inline(Response)),
    ))]
    pub async fn route(state: GetState) -> ApiResponseResult {
        let configs = ApiConfigStatsV4::all(&state.database, &state.cache).await?;

        ApiResponse::new_serialized(Response { configs }).ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .nest("/identify", identify::router(state))
        .with_state(state.clone())
}
