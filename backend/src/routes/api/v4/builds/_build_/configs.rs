use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod get {
    use crate::{
        models::build::{ApiBuildConfigV4, ApiBuildV4},
        response::{ApiResponse, ApiResponseResult},
        routes::{ApiErrorV3, GetData, GetState},
    };
    use axum::{extract::Path, http::StatusCode};
    use serde::Serialize;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize)]
    struct Response {
        configs: Vec<ApiBuildConfigV4>,
    }

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = inline(Response)),
        (status = NOT_FOUND, body = inline(ApiErrorV3)),
    ), params(
        (
            "build" = String,
            description = "The build uuid or hash",
            example = "2cd3b3b9-1250-47ff-9a18-81ab1a9bc348",
        ),
    ))]
    pub async fn route(
        state: GetState,
        request_data: GetData,
        Path(identifier): Path<String>,
    ) -> ApiResponseResult {
        let Some(build) =
            ApiBuildV4::by_identifier(&state.database, &state.cache, &identifier).await?
        else {
            return ApiResponse::error("build not found")
                .with_status(StatusCode::NOT_FOUND)
                .ok();
        };

        *request_data.lock().unwrap() = build.lookup_data();

        let configs = build.configs(&state.database, &state.cache).await?;

        ApiResponse::new_serialized(Response { configs }).ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .with_state(state.clone())
}
