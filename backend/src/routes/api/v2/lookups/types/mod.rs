use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod history;

mod get {
    use crate::{
        models::r#type::V3_TYPES,
        response::{ApiResponse, ApiResponseResult},
        routes::GetState,
    };
    use indexmap::IndexMap;
    use serde::{Deserialize, Serialize};
    use sqlx::Row;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct TypeStats {
        total: i64,
        unique_ips: i64,
    }

    #[derive(ToSchema, Serialize)]
    struct Response {
        success: bool,

        #[schema(inline)]
        types: IndexMap<compact_str::CompactString, TypeStats>,
    }

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = inline(Response)),
    ))]
    pub async fn route(state: GetState) -> ApiResponseResult {
        let types = state
            .cache
            .cached("lookups::types::all", 10800, || async {
                let data = sqlx::query(
                    r#"
                    SELECT
                        search_type AS type,
                        SUM(total_requests)::bigint AS total,
                        SUM(unique_ips)::bigint AS unique_ips
                    FROM ch_request_stats
                    WHERE
                        request_type = 'builds'
                        AND search_type = ANY($1::text[])
                    GROUP BY search_type
                    ORDER BY total DESC
                    "#,
                )
                .bind(&V3_TYPES[..])
                .fetch_all(state.database.read())
                .await?;

                let mut types = IndexMap::new();

                for row in data {
                    types.insert(
                        row.try_get("type")?,
                        TypeStats {
                            total: row.try_get("total")?,
                            unique_ips: row.try_get("unique_ips")?,
                        },
                    );
                }

                Ok::<_, anyhow::Error>(types)
            })
            .await?;

        ApiResponse::new_serialized(Response {
            success: true,
            types,
        })
        .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .nest("/history", history::router(state))
        .with_state(state.clone())
}
