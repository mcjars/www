use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod _webhook_;

mod get {
    use crate::{
        models::webhook::Webhook,
        response::{ApiResponse, ApiResponseResult},
        routes::{GetState, api::user::organizations::_organization_::GetOrganization},
    };
    use serde::Serialize;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize)]
    struct Response {
        success: bool,
        webhooks: Vec<Webhook>,
    }

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = inline(Response)),
    ), params(
        (
            "organization" = i32,
            description = "The organization ID",
            example = 1,
        ),
    ))]
    pub async fn route(state: GetState, organization: GetOrganization) -> ApiResponseResult {
        ApiResponse::new_serialized(Response {
            success: true,
            webhooks: Webhook::all_by_organization(&state.database, organization.id).await?,
        })
        .ok()
    }
}

mod post {
    use crate::{
        models::webhook::{Webhook, WebhookOptions},
        response::{ApiResponse, ApiResponseResult},
        routes::{ApiError, GetState, api::user::organizations::_organization_::GetOrganization},
    };
    use axum::http::StatusCode;
    use serde::Serialize;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize)]
    struct Response {
        success: bool,
        id: i32,
    }

    #[utoipa::path(post, path = "/", responses(
        (status = CREATED, body = inline(Response)),
        (status = BAD_REQUEST, body = inline(ApiError)),
        (status = FORBIDDEN, body = inline(ApiError)),
        (status = CONFLICT, body = inline(ApiError)),
    ), params(
        (
            "organization" = i32,
            description = "The organization ID",
            example = 1,
        ),
    ), request_body = inline(WebhookOptions))]
    pub async fn route(
        state: GetState,
        organization: GetOrganization,
        crate::Payload(data): crate::Payload<WebhookOptions>,
    ) -> ApiResponseResult {
        if let Err(errors) = crate::utils::validate_data(&data) {
            return ApiResponse::new_serialized(serde_json::json!({
                "success": false,
                "errors": errors,
            }))
            .with_status(StatusCode::BAD_REQUEST)
            .ok();
        }

        if !organization.verified {
            return ApiResponse::error("organization must be verified to create webhooks")
                .with_status(StatusCode::FORBIDDEN)
                .ok();
        }

        let count = Webhook::count_by_organization(&state.database, organization.id).await?;
        if count >= 5 {
            return ApiResponse::error("you cannot have more than 5 webhooks")
                .with_status(StatusCode::CONFLICT)
                .ok();
        }

        let id = Webhook::new(&state.database, Some(organization.id), &data).await?;

        state.cache.invalidate("webhooks").await?;

        ApiResponse::new_serialized(Response { success: true, id })
            .with_status(StatusCode::CREATED)
            .ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .routes(routes!(post::route))
        .nest("/{webhook}", _webhook_::router(state))
        .with_state(state.clone())
}
