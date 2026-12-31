use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod get {
    use crate::{
        models::{
            artifact::{ArtifactArch, ArtifactLibc, ArtifactOs},
            build::{ApiBuildFilterV4, ApiBuildV4, BuildChannel},
            r#type::ServerSoftware,
            version::Version,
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
            "channel" = Option<Vec<BuildChannel>>, Query,
            description = "HTML form data array of channels to include (e.g. channel=stable&channel=recommended)",
        ),
        (
            "os" = Option<ArtifactOs>, Query,
            description = "The operating system the build has to run on",
        ),
        (
            "arch" = Option<ArtifactArch>, Query,
            description = "The architecture the build has to run on",
        ),
        (
            "libc" = Option<ArtifactLibc>, Query,
            description = "The libc the build has to run on (requires os=linux)",
        ),
        (
            "cpu_level" = Option<i16>, Query,
            description = "The x86-64 level the build has to run on (requires arch=amd64)",
            minimum = 1,
            maximum = 4,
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
        filter: Query<ApiBuildFilterV4>,
        Path((software, version)): Path<(ServerSoftware, String)>,
    ) -> ApiResponseResult {
        if let Err(errors) = crate::utils::validate_data(&filter.0) {
            return ApiResponse::new_serialized(ApiErrorV3::new_strings_value(errors))
                .with_status(StatusCode::BAD_REQUEST)
                .ok();
        }

        let Some(version) =
            Version::resolve_v4(&state.database, &state.cache, software, &version, &filter).await?
        else {
            return ApiResponse::error("version not found")
                .with_status(StatusCode::NOT_FOUND)
                .ok();
        };

        let data = state
            .cache
            .cached(
                &format!(
                    "build::{software}::{version}::{}::latest",
                    filter.cache_key()?
                ),
                900,
                || ApiBuildV4::latest_by_version(&state.database, software, &version, &filter),
            )
            .await?;

        let Some(data) = data else {
            return ApiResponse::error("build not found")
                .with_status(StatusCode::NOT_FOUND)
                .ok();
        };

        *request_data.lock().unwrap() = json!({
            "type": "builds",
            "search": {
                "type": software.type_name(),
                "version": version,
            }
        });

        ApiResponse::new_serialized(json!({
            "build": crate::utils::extract_fields(data, &params.fields),
        }))
        .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .with_state(state.clone())
}
