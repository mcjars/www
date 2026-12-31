use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod get {
    use crate::{
        models::{
            artifact::{ArtifactArch, ArtifactLibc, ArtifactOs},
            build::ApiBuildFilterV4,
        },
        response::{ApiResponse, ApiResponseResult},
        routes::{GetData, GetState, api::v4::builds::_build_::script::Params},
        script::quote_sh,
    };
    use axum::{body::Body, extract::Path};
    use axum_extra::extract::{Query, QueryRejection};

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = String, content_type = "text/x-shellscript; charset=utf-8"),
        (status = BAD_REQUEST, body = String, content_type = "text/x-shellscript; charset=utf-8"),
        (status = NOT_FOUND, body = String, content_type = "text/x-shellscript; charset=utf-8"),
    ), params(
        (
            "build" = String,
            description = "The build uuid or hash",
            example = "2cd3b3b9-1250-47ff-9a18-81ab1a9bc348",
        ),
        (
            "start" = Option<bool>, Query,
            description = "Whether to also create a start.sh, an existing one is kept",
        ),
        (
            "memory" = Option<u32>, Query,
            description = "The memory in MB that the start.sh gives to Java",
            minimum = 256,
            maximum = 1048576,
            example = 4096,
        ),
        (
            "os" = Option<ArtifactOs>, Query,
            description = "The operating system to install for, linux by default",
        ),
        (
            "arch" = Option<ArtifactArch>, Query,
            description = "The architecture to install for",
        ),
        (
            "libc" = Option<ArtifactLibc>, Query,
            description = "The libc to install for (requires os=linux)",
        ),
        (
            "cpu_level" = Option<i16>, Query,
            description = "The x86-64 level to install for (requires arch=amd64)",
            minimum = 1,
            maximum = 4,
        ),
    ))]
    pub async fn route(
        state: GetState,
        request_data: GetData,
        params: Result<Query<Params>, QueryRejection>,
        filter: Result<Query<ApiBuildFilterV4>, QueryRejection>,
        Path(identifier): Path<String>,
    ) -> ApiResponseResult {
        let (status, script) = match super::super::generate(
            &state,
            &identifier,
            params,
            filter,
            &[ArtifactOs::Linux, ArtifactOs::Macos, ArtifactOs::Android],
            |script| script.bash(),
        )
        .await?
        {
            Ok((script, build)) => {
                *request_data.lock().unwrap() = build.lookup_data();

                (axum::http::StatusCode::OK, script)
            }
            Err((status, message)) => (
                status,
                format!(
                    "#!/usr/bin/env bash\n(\necho {} >&2\nexit 1\n)\n",
                    quote_sh(&format!("Error: {message}"))
                ),
            ),
        };

        ApiResponse::new(Body::from(script))
            .with_status(status)
            .with_header("Content-Type", "text/x-shellscript; charset=utf-8")
            .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .with_state(state.clone())
}
