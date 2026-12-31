use super::State;
use crate::{
    models::{
        artifact::ArtifactOs,
        build::{ApiBuildFilterV4, ApiBuildV4},
    },
    script::{InstallScript, StartCommand},
};
use axum::http::StatusCode;
use axum_extra::extract::{Query, QueryRejection};
use garde::Validate;
use serde::Deserialize;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;

mod bash;
mod powershell;

#[derive(ToSchema, Validate, Deserialize)]
pub struct Params {
    #[garde(skip)]
    #[serde(default)]
    pub start: bool,
    #[garde(range(min = 256, max = 1048576))]
    #[serde(default = "default_memory")]
    pub memory: u32,
}

fn default_memory() -> u32 {
    4096
}

type ScriptError = (StatusCode, String);

/// Generates a script for the artifact that fits best, `os` is the system that is assumed without the `os` parameter.
async fn generate(
    state: &State,
    identifier: &str,
    params: Result<Query<Params>, QueryRejection>,
    filter: Result<Query<ApiBuildFilterV4>, QueryRejection>,
    allowed_os: &[ArtifactOs],
    render: fn(&InstallScript) -> Result<String, anyhow::Error>,
) -> Result<Result<(String, ApiBuildV4), ScriptError>, anyhow::Error> {
    let bad_request = |message: String| Ok(Err((StatusCode::BAD_REQUEST, message)));

    let (params, mut filter) = match (params, filter) {
        (Ok(Query(params)), Ok(Query(filter))) => (params, filter),
        (Err(err), _) | (_, Err(err)) => return bad_request(err.to_string()),
    };

    let (check_os, check_arch) = (filter.os.is_none(), filter.arch.is_none());
    let os = *filter.os.get_or_insert(allowed_os[0]);
    if !allowed_os.contains(&os) {
        return bad_request("os: not supported by this script".to_string());
    }
    if let Err(errors) =
        crate::utils::validate_data(&params).and_then(|_| crate::utils::validate_data(&filter))
    {
        return bad_request(errors.join(", "));
    }

    let Some(build) = ApiBuildV4::by_identifier(&state.database, &state.cache, identifier).await?
    else {
        return Ok(Err((StatusCode::NOT_FOUND, "build not found".to_string())));
    };
    let Some(artifact) = filter.best_artifact(&build.artifacts) else {
        return Ok(Err((
            StatusCode::NOT_FOUND,
            "the build has no files for this platform".to_string(),
        )));
    };

    let title = [
        Some(build.software.infos(&state.env).name.as_str()),
        build.version(),
        Some(build.name.as_str()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");

    let script = render(&InstallScript {
        title,
        artifact,
        start_command: params
            .start
            .then(|| StartCommand::new(&build, artifact, params.memory))
            .flatten(),
        check_os,
        check_arch,
    })?;

    Ok(Ok((script, build)))
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .nest("/bash", bash::router(state))
        .nest("/powershell", powershell::router(state))
        .with_state(state.clone())
}
