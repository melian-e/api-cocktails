use std::{ convert::Infallible, future::Future, pin::Pin, task::{ Context, Poll } };
use axum::{ extract::Request, http::StatusCode, response::Response, body::Body };
use tower::{ Layer, Service };

#[derive(Clone)]
pub struct RightGuard<S> {
    inner: S,
    required_right: &'static str,
}

impl<S> RightGuard<S> {
    fn new(inner: S, required_right: &'static str) -> Self {
        Self { inner, required_right }
    }
}

impl<S> Service<Request>
    for RightGuard<S>
    where
        S: Service<Request, Response = Response, Error = Infallible> + Clone + Send + 'static,
        S::Future: Send + 'static
{
    type Response = Response;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<Response, Infallible>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request) -> Self::Future {
        let required_right = self.required_right;
        let mut inner = self.inner.clone();

        Box::pin(async move {
            let has_right = req
                .extensions()
                .get::<Vec<String>>()
                .map(|rights| rights.iter().any(|r| r == required_right))
                .unwrap_or(false);

            if !has_right {
                let res = Response::builder()
                    .status(StatusCode::FORBIDDEN)
                    .body(Body::from("Forbidden"))
                    .unwrap();
                return Ok(res);
            }

            inner.call(req).await
        })
    }
}

/// A `Layer` so you can use it in `.layer(...)`
#[derive(Clone)]
pub struct RightGuardLayer {
    required_right: &'static str,
}

impl RightGuardLayer {
    pub fn new(required_right: &'static str) -> Self {
        Self { required_right }
    }
}

impl<S> Layer<S> for RightGuardLayer {
    type Service = RightGuard<S>;

    fn layer(&self, inner: S) -> Self::Service {
        RightGuard::new(inner, self.required_right)
    }
}
