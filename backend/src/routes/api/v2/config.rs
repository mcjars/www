use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod post {
    use crate::{
        models::{
            BaseModel,
            build::Build,
            config::{Config, V3_CONFIG_TYPES, V3_MAX_CONFIG_SIZE},
            r#type::ServerType,
        },
        response::{ApiResponse, ApiResponseResult},
        routes::{ApiError, GetState},
    };
    use axum::http::StatusCode;
    use serde::{Deserialize, Serialize};
    use sqlx::Row;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize, Deserialize)]
    pub struct Payload {
        file: String,
        config: String,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    struct Result {
        from: ServerType,
        value: String,
        build: Option<Build>,
    }

    #[derive(ToSchema, Serialize)]
    struct Response {
        success: bool,
        formatted: String,

        #[schema(inline)]
        configs: Vec<Result>,
    }

    #[utoipa::path(post, path = "/", responses(
        (status = OK, body = inline(Response)),
        (status = NOT_FOUND, body = inline(ApiError)),
        (status = PAYLOAD_TOO_LARGE, body = inline(ApiError)),
    ), request_body = inline(Payload))]
    pub async fn route(
        state: GetState,
        crate::Payload(data): crate::Payload<Payload>,
    ) -> ApiResponseResult {
        let config = match Config::by_alias(&data.file) {
            Some(config) => config,
            None => {
                return ApiResponse::error("invalid config file")
                    .with_status(StatusCode::BAD_GATEWAY)
                    .ok();
            }
        };

        let (formatted, key_value) = match config_format::format(&data.file, &data.config) {
            Ok((formatted, key_value)) => (formatted, key_value),
            Err(_) => {
                return ApiResponse::error("unable to format config")
                    .with_status(StatusCode::BAD_REQUEST)
                    .ok();
            }
        };

        if key_value.is_none() && formatted.len() > V3_MAX_CONFIG_SIZE {
            return ApiResponse::error("config is too large")
                .with_status(StatusCode::PAYLOAD_TOO_LARGE)
                .ok();
        }

        let configs = state
            .cache
            .cached(
                &format!(
                    "config::{}",
                    crate::utils::cache_key_hash(&serde_json::to_string(&data).unwrap())
                ),
                10800,
                || async {
                    let data = if let Some((key, value)) = key_value {
                        sqlx::query(sqlx::AssertSqlSafe(format!(
                            r#"
                            SELECT
                                {},
                                config_values.value
                            FROM build_configs
                            INNER JOIN config_values ON config_values.id = build_configs.config_value_id
                            INNER JOIN configs ON configs.id = config_values.config_id
                            INNER JOIN builds ON
                                builds.id = build_configs.build_id
                                AND builds.type = $1
                            WHERE
                                configs.type = $1
                                AND configs.format = $2
                                AND configs.location = $3
                                AND configs.type = ANY($6)
                                AND config_values.parsed->$4 = $5
                            GROUP BY config_values.id, builds.id
                            LIMIT 3
                            "#,
                            Build::columns_sql(None, None)
                        )))
                        .bind(config.r#type)
                        .bind(config.format)
                        .bind(config.aliases[0])
                        .bind(key)
                        .bind(serde_json::to_value(value)?)
                        .bind(&V3_CONFIG_TYPES[..])
                        .fetch_all(state.database.read())
                        .await
                    } else {
                        sqlx::query(sqlx::AssertSqlSafe(format!(
                            r#"
                            WITH scored_values AS MATERIALIZED (
                                SELECT
                                    config_values.id,
                                    config_values.value,
                                    SIMILARITY(config_values.value, $4) AS similarity
                                FROM config_values
                                INNER JOIN configs ON configs.id = config_values.config_id
                                WHERE
                                    configs.type = $1
                                    AND configs.format = $2
                                    AND configs.location = $3
                                    AND configs.type = ANY($5)
                            )

                            SELECT
                                {},
                                scored_values.value,
                                scored_values.similarity
                            FROM scored_values
                            INNER JOIN build_configs ON build_configs.config_value_id = scored_values.id
                            INNER JOIN builds ON
                                builds.id = build_configs.build_id
                                AND builds.type = $1
                            ORDER BY similarity DESC
                            LIMIT 3
                            "#,
                            Build::columns_sql(None, None)
                        )))
                        .bind(config.r#type)
                        .bind(config.format)
                        .bind(config.aliases[0])
                        .bind(&formatted)
                        .bind(&V3_CONFIG_TYPES[..])
                        .fetch_all(state.database.read())
                        .await
                    }?;

                    let mut results = Vec::with_capacity(data.len());
                    for row in data {
                        let build = Build::map(None, &row)?;
                        let value: String = row.try_get("value")?;

                        results.push(Result {
                            from: build.r#type,
                            value,
                            build: Some(build),
                        });
                    }

                    Ok::<_, anyhow::Error>(results)
                },
            )
            .await?;

        ApiResponse::new_serialized(Response {
            success: true,
            formatted,
            configs,
        })
        .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(post::route))
        .with_state(state.clone())
}
