use axum_core::extract::FromRequestParts;

static HX_REQUEST_HEADER_NAME: http::HeaderName = http::HeaderName::from_static("hx-request");
static HX_PRELOADED_HEADER_NAME: http::HeaderName = http::HeaderName::from_static("hx-preloaded");
static HEADER_BOOL_DEFAULT_VALUE: http::HeaderValue = http::HeaderValue::from_static("false");

#[derive(Clone, Copy, Debug)]
pub struct HxRequest(pub bool);

#[derive(Clone, Copy, Debug)]
pub struct HxPreloaded(pub bool);

impl<S: Send + Sync> FromRequestParts<S> for HxRequest {
    type Rejection = !;

    fn from_request_parts(
        parts: &mut http::request::Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let value = parts
            .headers
            .get(&HX_REQUEST_HEADER_NAME)
            .unwrap_or(&HEADER_BOOL_DEFAULT_VALUE);
        std::future::ready(Ok(Self(value == "true")))
    }
}

impl<S: Send + Sync> FromRequestParts<S> for HxPreloaded {
    type Rejection = !;

    fn from_request_parts(
        parts: &mut http::request::Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let value = parts
            .headers
            .get(&HX_PRELOADED_HEADER_NAME)
            .unwrap_or(&HEADER_BOOL_DEFAULT_VALUE);
        std::future::ready(Ok(Self(value == "true")))
    }
}
