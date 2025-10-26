use tower_http::cors::{Any, CorsLayer};

pub fn get_cors() -> CorsLayer {
  return CorsLayer::new().allow_origin(Any);
}