use crate::routes::{ApiError, ApiErrorV3};
use axum::response::IntoResponse;
use headers_accept::Accept;
use mediatype::{MediaType, names};
use std::{borrow::Cow, fmt::Display};

pub type ApiResponseResult = Result<ApiResponse, ApiResponse>;

tokio::task_local! {
    pub static ACCEPT_HEADER: Option<Accept>;
    pub static IS_V3: bool;
}

pub fn accept_from_headers(headers: &axum::http::HeaderMap) -> Option<Accept> {
    let header_value = headers.get(axum::http::header::ACCEPT)?;

    Accept::try_from(header_value).ok()
}
#[derive(Debug)]
pub struct ApiResponse {
    pub body: axum::body::Body,
    pub status: axum::http::StatusCode,
    pub headers: axum::http::HeaderMap,
}

impl ApiResponse {
    #[inline]
    pub fn new(body: axum::body::Body) -> Self {
        Self {
            body,
            status: axum::http::StatusCode::OK,
            headers: axum::http::HeaderMap::new(),
        }
    }

    pub fn new_serialized(body: impl serde::Serialize) -> Self {
        const APPLICATION_JSON: MediaType = MediaType::new(names::APPLICATION, names::JSON);
        const APPLICATION_MSGPACK: MediaType = MediaType::new(names::APPLICATION, names::MSGPACK);
        const TEXT_XML: MediaType = MediaType::new(names::TEXT, names::XML);
        const AVAILABLE_SERIALIZERS: &[MediaType] =
            &[APPLICATION_JSON, APPLICATION_MSGPACK, TEXT_XML];

        let negotiated = ACCEPT_HEADER
            .try_with(|h| {
                h.as_ref()
                    .and_then(|accept| accept.negotiate(AVAILABLE_SERIALIZERS))
            })
            .ok()
            .flatten()
            .cloned()
            .unwrap_or(APPLICATION_JSON);

        let (content_type, body) = match negotiated {
            m if m == APPLICATION_MSGPACK => {
                let mut bytes = Vec::new();
                let mut se = rmp_serde::Serializer::new(&mut bytes)
                    .with_struct_map()
                    .with_human_readable();
                if let Err(err) = body.serialize(&mut se) {
                    tracing::error!(
                        "failed to serialize response body to MessagePack: {:?}",
                        err
                    );

                    (
                        axum::http::HeaderValue::from_static("application/json"),
                        axum::body::Body::from("{}"),
                    )
                } else {
                    (
                        axum::http::HeaderValue::from_static("application/msgpack"),
                        axum::body::Body::from(bytes),
                    )
                }
            }
            m if m == TEXT_XML => {
                let string = serde_xml_rs::to_string(&body).unwrap_or_else(|err| {
                    tracing::error!("failed to serialize response body to XML: {:?}", err);
                    "<error>serialization failed</error>".to_string()
                });

                (
                    axum::http::HeaderValue::from_static("text/xml"),
                    axum::body::Body::from(string),
                )
            }
            _ => {
                let bytes = serde_json::to_vec(&body).unwrap_or_else(|err| {
                    tracing::error!("failed to serialize response body to JSON: {:?}", err);
                    b"{}".to_vec()
                });

                (
                    axum::http::HeaderValue::from_static("application/json"),
                    axum::body::Body::from(bytes),
                )
            }
        };

        Self {
            body,
            status: axum::http::StatusCode::OK,
            headers: axum::http::HeaderMap::from_iter([
                (axum::http::header::CONTENT_TYPE, content_type),
                (
                    axum::http::header::VARY,
                    axum::http::HeaderValue::from_static("Accept"),
                ),
            ]),
        }
    }

    #[inline]
    pub fn error(err: &str) -> Self {
        if IS_V3.try_get().unwrap_or(false) {
            Self::new_serialized(ApiErrorV3::new(&[err]))
                .with_status(axum::http::StatusCode::BAD_REQUEST)
        } else {
            Self::new_serialized(ApiError::new(&[err]))
                .with_status(axum::http::StatusCode::BAD_REQUEST)
        }
    }

    #[inline]
    pub fn with_status(mut self, status: axum::http::StatusCode) -> Self {
        self.status = status;
        self
    }

    #[inline]
    pub fn with_header(mut self, key: &'static str, value: &str) -> Self {
        if let Ok(header_value) = axum::http::HeaderValue::from_str(value) {
            self.headers.insert(key, header_value);
        }

        self
    }

    #[inline]
    pub fn with_cookie(mut self, cookie: axum_extra::extract::cookie::Cookie<'_>) -> Self {
        if let Ok(header_value) = axum::http::HeaderValue::from_str(&cookie.to_string()) {
            self.headers
                .append(axum::http::header::SET_COOKIE, header_value);
        }

        self
    }

    #[inline]
    pub fn ok(self) -> ApiResponseResult {
        Ok(self)
    }
}

impl<T> From<T> for ApiResponse
where
    T: Into<anyhow::Error>,
{
    #[inline]
    fn from(err: T) -> Self {
        let err: anyhow::Error = err.into();

        if let Some(error) = err.downcast_ref::<DisplayError>() {
            return ApiResponse::error(&error.message).with_status(error.status);
        }

        tracing::error!("a request error occurred: {:?}", err);
        sentry_anyhow::capture_anyhow(&err);

        ApiResponse::error("internal server error")
            .with_status(axum::http::StatusCode::INTERNAL_SERVER_ERROR)
    }
}

impl IntoResponse for ApiResponse {
    #[inline]
    fn into_response(self) -> axum::response::Response {
        let mut response = axum::http::Response::new(self.body);
        *response.status_mut() = self.status;
        *response.headers_mut() = self.headers;

        response
    }
}

#[derive(Debug)]
pub struct DisplayError<'a> {
    status: axum::http::StatusCode,
    message: Cow<'a, str>,
}

impl<'a> DisplayError<'a> {
    pub fn new(message: impl Into<Cow<'a, str>>) -> Self {
        Self {
            status: axum::http::StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }

    pub fn with_status(mut self, status: axum::http::StatusCode) -> Self {
        self.status = status;

        self
    }
}

impl<'a> Display for DisplayError<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DisplayError")
            .field("status", &self.status)
            .field("message", &self.message)
            .finish()
    }
}

impl<'a> std::error::Error for DisplayError<'a> {}
