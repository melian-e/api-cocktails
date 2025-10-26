use serde::Serialize;

/// Generic response structure shared by all API responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResponseBody<T: Serialize> {
    status_code: u16,
    data: T,
}

impl<T: Serialize> ResponseBody<T> {
    pub fn new(status_code: u16, data: T) -> Self {
        Self {
            status_code,
            data,
        }
    }
}

/// The response data format for all error responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErrorResponseBody {
    message: String,
}

impl ErrorResponseBody {
    pub fn new(message: String) -> Self {
        Self {
            message,
        }
    }
}
