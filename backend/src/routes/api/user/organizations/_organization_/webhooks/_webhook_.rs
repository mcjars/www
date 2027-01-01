use super::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod get {
    use crate::{
        models::webhook::Webhook,
        response::{ApiResponse, ApiResponseResult},
        routes::{ApiError, GetState, api::user::organizations::_organization_::GetOrganization},
    };
    use axum::{extract::Path, http::StatusCode};
    use serde::Serialize;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize)]
    struct Response {
        success: bool,
        webhook: Webhook,
    }

    #[utoipa::path(get, path = "/", responses(
        (status = OK, body = inline(Response)),
        (status = NOT_FOUND, body = inline(ApiError)),
    ), params(
        (
            "organization" = i32,
            description = "The organization ID",
            example = 1,
        ),
        (
            "webhook" = i32,
            description = "The webhook ID",
            example = 1,
        ),
    ))]
    pub async fn route(
        state: GetState,
        organization: GetOrganization,
        Path((_organization, webhook)): Path<(i32, i32)>,
    ) -> ApiResponseResult {
        let Some(webhook) =
            Webhook::by_id_and_organization(&state.database, webhook, organization.id).await?
        else {
            return ApiResponse::error("webhook not found")
                .with_status(StatusCode::NOT_FOUND)
                .ok();
        };

        ApiResponse::new_serialized(Response {
            success: true,
            webhook,
        })
        .ok()
    }
}

mod patch {
    use crate::{
        models::webhook::{Webhook, WebhookOptions},
        response::{ApiResponse, ApiResponseResult},
        routes::{ApiError, GetState, api::user::organizations::_organization_::GetOrganization},
    };
    use axum::{extract::Path, http::StatusCode};
    use garde::Validate;
    use serde::{Deserialize, Serialize};
    use utoipa::ToSchema;

    #[derive(ToSchema, Validate, Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[schema(rename_all = "camelCase")]
    pub struct Payload {
        #[garde(dive)]
        #[serde(flatten)]
        #[schema(inline)]
        webhook: WebhookOptions,
        #[garde(skip)]
        #[serde(default)]
        reset_counters: bool,
    }

    #[derive(ToSchema, Serialize)]
    struct Response {
        success: bool,
        webhook: Webhook,
    }

    #[utoipa::path(patch, path = "/", responses(
        (status = OK, body = inline(Response)),
        (status = BAD_REQUEST, body = inline(ApiError)),
        (status = FORBIDDEN, body = inline(ApiError)),
        (status = NOT_FOUND, body = inline(ApiError)),
    ), params(
        (
            "organization" = i32,
            description = "The organization ID",
            example = 1,
        ),
        (
            "webhook" = i32,
            description = "The webhook ID",
            example = 1,
        ),
    ), request_body = inline(Payload))]
    pub async fn route(
        state: GetState,
        organization: GetOrganization,
        Path((_organization, webhook)): Path<(i32, i32)>,
        crate::Payload(data): crate::Payload<Payload>,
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
            return ApiResponse::error("organization must be verified to edit webhooks")
                .with_status(StatusCode::FORBIDDEN)
                .ok();
        }

        let Some(mut webhook) =
            Webhook::by_id_and_organization(&state.database, webhook, organization.id).await?
        else {
            return ApiResponse::error("webhook not found")
                .with_status(StatusCode::NOT_FOUND)
                .ok();
        };

        webhook.update(data.webhook);
        if data.reset_counters {
            webhook.successful = 0;
            webhook.failed = 0;
        }

        webhook.save(&state.database, data.reset_counters).await?;

        state.cache.invalidate("webhooks").await?;

        ApiResponse::new_serialized(Response {
            success: true,
            webhook,
        })
        .ok()
    }
}

mod delete {
    use crate::{
        models::webhook::Webhook,
        response::{ApiResponse, ApiResponseResult},
        routes::{ApiError, GetState, api::user::organizations::_organization_::GetOrganization},
    };
    use axum::{extract::Path, http::StatusCode};
    use serde::Serialize;
    use utoipa::ToSchema;

    #[derive(ToSchema, Serialize)]
    struct Response {
        success: bool,
    }

    #[utoipa::path(delete, path = "/", responses(
        (status = OK, body = inline(Response)),
        (status = NOT_FOUND, body = inline(ApiError)),
    ), params(
        (
            "organization" = i32,
            description = "The organization ID",
            example = 1,
        ),
        (
            "webhook" = i32,
            description = "The webhook ID",
            example = 1,
        ),
    ))]
    pub async fn route(
        state: GetState,
        organization: GetOrganization,
        Path((_organization, webhook)): Path<(i32, i32)>,
    ) -> ApiResponseResult {
        let Some(webhook) =
            Webhook::by_id_and_organization(&state.database, webhook, organization.id).await?
        else {
            return ApiResponse::error("webhook not found")
                .with_status(StatusCode::NOT_FOUND)
                .ok();
        };

        webhook.delete(&state.database).await?;

        state.cache.invalidate("webhooks").await?;

        ApiResponse::new_serialized(Response { success: true }).ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .routes(routes!(patch::route))
        .routes(routes!(delete::route))
        .with_state(state.clone())
}
