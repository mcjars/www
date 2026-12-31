use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod _version_;

mod get {
    use crate::{
        models::{
            PaginationParamsWithSearchAndFields,
            r#type::ServerSoftware,
            version::{ApiVersionFilterV4, ApiVersionTypeV4, Version},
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
        versions: crate::models::Pagination<crate::models::version::ApiVersionV4>,
    }

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = inline(Response)),
        (status = BAD_REQUEST, body = inline(ApiErrorV3)),
    ), params(
        (
            "software" = ServerSoftware,
            description = "The server software",
            example = "vanilla",
        ),
        (
            "type" = Option<Vec<ApiVersionTypeV4>>, Query,
            description = "HTML form data array of version types to include (e.g. type=release&type=snapshot)",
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
            description = "Search term to filter versions by name",
        ),
    ))]
    pub async fn route(
        state: GetState,
        request_data: GetData,
        params: Query<PaginationParamsWithSearchAndFields>,
        filter: Query<ApiVersionFilterV4>,
        Path(software): Path<ServerSoftware>,
    ) -> ApiResponseResult {
        if let Err(errors) = crate::utils::validate_data(&params.0) {
            return ApiResponse::new_serialized(ApiErrorV3::new_strings_value(errors))
                .with_status(StatusCode::BAD_REQUEST)
                .ok();
        }

        let data = Version::all_v4_with_pagination(
            &state.database,
            &state.cache,
            software,
            &filter,
            params.page,
            params.per_page,
            params.search.as_deref(),
        )
        .await?;

        *request_data.lock().unwrap() = json!({
            "type": "builds",
            "search": {
                "type": software.type_name(),
            }
        });

        ApiResponse::new_serialized(json!({
            "versions": data.map(|version| version.into_json(&params.fields)),
        }))
        .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .nest("/{version}", _version_::router(state))
        .with_state(state.clone())
}
