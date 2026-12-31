use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod versions;

mod get {
    use crate::{
        models::{
            r#type::{ApiServerSoftwareV4, ServerSoftware},
            version::{ApiMinifiedVersionV4, Version},
        },
        response::{ApiResponse, ApiResponseResult},
        routes::{ApiErrorV3, GetData, GetState},
    };
    use axum::{extract::Path, http::StatusCode};
    use serde::Serialize;
    use serde_json::json;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize)]
    struct Response {
        software: ApiServerSoftwareV4,
        versions: Vec<ApiMinifiedVersionV4>,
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
    ))]
    pub async fn route(
        state: GetState,
        request_data: GetData,
        Path(software): Path<ServerSoftware>,
    ) -> ApiResponseResult {
        let (all, versions) = tokio::try_join!(
            ServerSoftware::all(&state.database, &state.cache, &state.env),
            Version::all_v4(&state.database, &state.cache, software),
        )?;

        let Some(infos) = all.into_iter().find(|infos| infos.id == software) else {
            return ApiResponse::error("software not found")
                .with_status(StatusCode::NOT_FOUND)
                .ok();
        };

        *request_data.lock().unwrap() = json!({
            "type": "builds",
            "search": {
                "type": software.type_name(),
            }
        });

        ApiResponse::new_serialized(Response {
            software: infos,
            versions: versions
                .into_iter()
                .map(|version| ApiMinifiedVersionV4 {
                    id: version.id,
                    r#type: version.r#type,
                    supported: version.supported,
                })
                .collect(),
        })
        .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .nest("/versions", versions::router(state))
        .with_state(state.clone())
}
