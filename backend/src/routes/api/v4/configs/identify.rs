use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod post {
    use crate::{
        configs::{ConfigSettings, KnownConfig},
        models::config::ApiConfigMatchV4,
        response::{ApiResponse, ApiResponseResult},
        routes::{ApiErrorV3, GetState},
    };
    use axum::http::StatusCode;
    use serde::{Deserialize, Serialize};
    use utoipa::ToSchema;

    #[derive(ToSchema, Deserialize)]
    pub struct Payload {
        #[schema(example = "server.properties")]
        file: String,
        config: String,
    }

    #[derive(ToSchema, Serialize)]
    struct Response {
        formatted: String,
        matches: Vec<ApiConfigMatchV4>,
    }

    fn parse(file: &str, config: &str) -> Result<(String, ConfigSettings), anyhow::Error> {
        let (formatted, _) = config_format::format(file, config)?;
        let settings = match config_format::parse(file, &formatted)? {
            Some(parsed) => ConfigSettings::from_json(&parsed),
            None => ConfigSettings::from_hocon(&formatted),
        };

        Ok((formatted, settings))
    }

    #[utoipa::path(post, path = "/", responses(
        (status = OK, body = inline(Response)),
        (status = BAD_REQUEST, body = inline(ApiErrorV3)),
        (status = NOT_FOUND, body = inline(ApiErrorV3)),
    ), request_body = inline(Payload))]
    pub async fn route(
        state: GetState,
        crate::Payload(data): crate::Payload<Payload>,
    ) -> ApiResponseResult {
        let configs = KnownConfig::by_file(&state.database, &data.file).await?;

        let Some(config) = configs.first() else {
            return ApiResponse::error("unknown config file")
                .with_status(StatusCode::NOT_FOUND)
                .ok();
        };

        let location = config.location.clone();
        let parsed = tokio::task::spawn_blocking(move || parse(&location, &data.config)).await?;

        let Ok((formatted, settings)) = parsed else {
            return ApiResponse::error("unable to parse config")
                .with_status(StatusCode::BAD_REQUEST)
                .ok();
        };

        let matches = state
            .configs
            .identify(configs, &formatted, settings)
            .await?;
        let matches = futures_util::future::try_join_all(
            matches
                .into_iter()
                .map(|found| ApiConfigMatchV4::load(&state.database, &state.cache, found)),
        )
        .await?;

        ApiResponse::new_serialized(Response { formatted, matches }).ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(post::route))
        .with_state(state.clone())
}
