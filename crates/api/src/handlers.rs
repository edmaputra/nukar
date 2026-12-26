// HTTP request handling & status codes.

/// Liveness check: the server is up and ready to serve requests.
pub async fn health() -> &'static str {
    "ok"
}
