use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod latest;

mod get {
    use crate::{
        models::{
            Pagination, PaginationParamsWithSearchAndFields,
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
    use serde::Serialize;
    use serde_json::json;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize)]
    struct Response {
        #[schema(inline)]
        builds: Pagination<ApiBuildV4>,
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
        (
            "page" = Option<i64>, Query,
            description = "The page number (starting from 1)",
            minimum = 1,
            example = 1,
        ),
        (
            "per_page" = Option<i64>, Query,
            description = "The number of items per page (maximum 200)",
            minimum = 1,
            maximum = 200,
            example = 50,
        ),
        (
            "search" = Option<String>, Query,
            description = "Search term to filter builds by name",
        ),
    ))]
    pub async fn route(
        state: GetState,
        request_data: GetData,
        params: Query<PaginationParamsWithSearchAndFields>,
        filter: Query<ApiBuildFilterV4>,
        Path((software, version)): Path<(ServerSoftware, String)>,
    ) -> ApiResponseResult {
        if let Err(errors) = crate::utils::validate_data(&params.0) {
            return ApiResponse::new_serialized(ApiErrorV3::new_strings_value(errors))
                .with_status(StatusCode::BAD_REQUEST)
                .ok();
        }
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

        let data = Pagination::cached(
            &state.cache,
            &format!(
                "builds::{software}::{version}::{}::{}",
                filter.cache_key()?,
                params.search.as_deref().unwrap_or("")
            ),
            900,
            params.page,
            params.per_page,
            |page, per_page| {
                ApiBuildV4::all_by_version_with_pagination(
                    &state.database,
                    software,
                    &version,
                    &filter,
                    page,
                    per_page,
                    params.search.as_deref(),
                )
            },
        )
        .await?;

        *request_data.lock().unwrap() = json!({
            "type": "builds",
            "search": {
                "type": software.type_name(),
                "version": version,
            }
        });

        ApiResponse::new_serialized(json!({
            "builds": data.map(|build| crate::utils::extract_fields(build, &params.fields)),
        }))
        .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .nest("/latest", latest::router(state))
        .with_state(state.clone())
}
