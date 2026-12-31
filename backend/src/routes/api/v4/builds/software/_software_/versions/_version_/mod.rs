use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod builds;

mod get {
    use crate::{
        models::{
            r#type::ServerSoftware,
            version::{ApiVersionV4, Version},
        },
        response::{ApiResponse, ApiResponseResult},
        routes::{ApiErrorV3, GetData, GetState},
    };
    use axum::{extract::Path, http::StatusCode};
    use axum_extra::extract::Query;
    use serde::{Deserialize, Serialize};
    use serde_json::json;
    use utoipa::ToSchema;

    #[derive(ToSchema, Deserialize)]
    pub struct Params {
        #[serde(default)]
        pub fields: Vec<compact_str::CompactString>,
    }

    #[derive(ToSchema, Serialize)]
    struct Response {
        version: ApiVersionV4,
    }

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = inline(Response)),
        (status = BAD_REQUEST, body = inline(ApiErrorV3)),
        (status = NOT_FOUND, body = inline(ApiErrorV3)),
    ), params(
        (
            "software" = ServerSoftware,
            description = "The server software",
            example = "vanilla",
        ),
        (
            "version" = String,
            description = "The server version (can be 'latest'/'latest-snapshot' for the latest version)",
            example = "1.17.1",
        ),
        (
            "fields" = Option<Vec<String>>, Query,
            description = "HTML form data array of build fields to include in the response (e.g. fields=created&fields=artifacts)",
        ),
    ))]
    pub async fn route(
        state: GetState,
        request_data: GetData,
        params: Query<Params>,
        Path((software, version)): Path<(ServerSoftware, String)>,
    ) -> ApiResponseResult {
        let versions = Version::all_v4(&state.database, &state.cache, software).await?;

        let Some(version) = Version::find_v4(versions, software, &version) else {
            return ApiResponse::error("version not found")
                .with_status(StatusCode::NOT_FOUND)
                .ok();
        };

        *request_data.lock().unwrap() = json!({
            "type": "builds",
            "search": {
                "type": software.type_name(),
                "version": version.id,
            }
        });

        ApiResponse::new_serialized(json!({
            "version": version.into_json(&params.fields),
        }))
        .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .nest("/builds", builds::router(state))
        .with_state(state.clone())
}
