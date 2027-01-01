use crate::routes::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod get {
    use crate::{
        models::r#type::{ApiServerSoftwareV4, ServerSoftware},
        response::{ApiResponse, ApiResponseResult},
        routes::{GetState, api::organization::GetOrganization},
    };
    use serde::Serialize;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize)]
    struct Response {
        software: Vec<ApiServerSoftwareV4>,
    }

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = inline(Response)),
    ))]
    pub async fn route(state: GetState, organization: GetOrganization) -> ApiResponseResult {
        let mut software = ServerSoftware::all(&state.database, &state.cache, &state.env).await?;

        if !organization.types.is_empty() {
            let position = |software: &ApiServerSoftwareV4| {
                organization
                    .types
                    .iter()
                    .position(|r#type| *r#type == software.id)
            };

            software.retain(|software| position(software).is_some());
            software.sort_by_key(position);
        }

        ApiResponse::new_serialized(Response { software }).ok()
    }
}

mod patch {
    use crate::{
        models::{
            organization::{Organization, OrganizationKey},
            r#type::ServerSoftware,
        },
        response::{ApiResponse, ApiResponseResult},
        routes::{ApiErrorV3, GetState, api::organization::GetOrganization},
    };
    use axum::http::StatusCode;
    use serde::{Deserialize, Serialize};
    use utoipa::ToSchema;

    #[derive(ToSchema, Deserialize)]
    pub struct Payload {
        software: Vec<ServerSoftware>,
    }

    #[derive(ToSchema, Serialize)]
    struct Response {}

    #[utoipa::path(patch, path = "/", responses(
        (status = OK, body = inline(Response)),
        (status = NOT_FOUND, body = inline(ApiErrorV3)),
    ), request_body = inline(Payload))]
    pub async fn route(
        state: GetState,
        organization: GetOrganization,
        crate::Payload(data): crate::Payload<Payload>,
    ) -> ApiResponseResult {
        let Some(mut organization) =
            Organization::by_id(&state.database, &state.cache, organization.id).await?
        else {
            return ApiResponse::new_serialized(ApiErrorV3::new(&["organization not found"]))
                .with_status(StatusCode::NOT_FOUND)
                .ok();
        };

        organization.types = data.software;
        organization.save(&state.database).await?;

        for key in OrganizationKey::all_by_organization(&state.database, organization.id).await? {
            state.cache.clear_organization_key(&key.key_id).await?;
        }
        state.cache.clear_organization(organization.id).await?;

        ApiResponse::new_serialized(Response {}).ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .routes(routes!(patch::route))
        .with_state(state.clone())
}
