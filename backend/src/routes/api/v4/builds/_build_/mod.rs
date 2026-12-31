use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod configs;
mod script;

mod get {
    use crate::{
        models::{
            build::ApiBuildV4,
            version::{ApiVersionInfoV4, Version},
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
        build: ApiBuildV4,
        latest: Option<ApiBuildV4>,
        version: Option<ApiVersionInfoV4>,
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
        (
            "fields" = Option<Vec<String>>, Query,
            description = "HTML form data array of build fields to include in the response (e.g. fields=created&fields=artifacts)",
        ),
    ))]
    pub async fn route(
        state: GetState,
        request_data: GetData,
        params: Query<Params>,
        Path(identifier): Path<String>,
    ) -> ApiResponseResult {
        let Some(build) =
            ApiBuildV4::by_identifier(&state.database, &state.cache, &identifier).await?
        else {
            return ApiResponse::error("build not found")
                .with_status(StatusCode::NOT_FOUND)
                .ok();
        };

        let (latest, version) =
            tokio::try_join!(build.latest(&state.database, &state.cache), async {
                match build.version() {
                    Some(id) => {
                        Version::by_id_v4(&state.database, &state.cache, build.software, id).await
                    }
                    None => Ok(None),
                }
            },)?;

        *request_data.lock().unwrap() = build.lookup_data();

        ApiResponse::new_serialized(json!({
            "build": crate::utils::extract_fields(build, &params.fields),
            "latest": latest.map(|latest| crate::utils::extract_fields(latest, &params.fields)),
            "version": version,
        }))
        .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .nest("/configs", configs::router(state))
        .nest("/script", script::router(state))
        .with_state(state.clone())
}
