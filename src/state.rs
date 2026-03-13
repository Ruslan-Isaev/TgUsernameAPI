use anyhow::Result;
use std::sync::Arc;
use crate::mtproto::MtprotoClient;

/// Shared state injected into every Axum handler via `axum::extract::State`.
#[derive(Clone)]
pub struct AppState {
    /// The MTProto client is wrapped in `Arc` so it can be cheaply cloned
    /// across request handlers without copying the underlying connection.
    pub mtproto: Arc<MtprotoClient>,
}

impl AppState {
    pub async fn new() -> Result<Self> {
        let mtproto = MtprotoClient::connect().await?;
        Ok(Self {
            mtproto: Arc::new(mtproto),
        })
    }
}
