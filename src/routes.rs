use axum::{
    extract::{Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::error::AppError;
use crate::state::AppState;

// ---------- Request / Response types ----------

#[derive(Debug, Deserialize)]
pub struct GetUserIdQuery {
    pub username: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GetUserIdResponse {
    /// Bot-API-style ID.
    /// Users:            positive  (e.g.  1234567)
    /// Channels/supers:  -100<id>  (e.g. -1001234567)
    /// Legacy groups:    negative  (e.g.  -1234567)
    pub user_id: i64,
    pub username: String,
    /// "user" | "channel" | "group"
    #[serde(rename = "type")]
    pub kind: String,
}

// ---------- Handler ----------

/// GET /getUserID?username=<username>
///
/// Resolves a Telegram username to a numeric ID via MTProto.
/// Channels and supergroups are returned with the -100 prefix
/// used by the Telegram Bot API.
pub async fn get_user_id(
    State(state): State<AppState>,
    Query(params): Query<GetUserIdQuery>,
) -> Result<Json<GetUserIdResponse>, AppError> {
    let username = params
        .username
        .filter(|s| !s.is_empty())
        .ok_or(AppError::MissingUsername)?;

    info!("Resolving username: {}", username);

    let entity = state
        .mtproto
        .resolve_username(&username)
        .await
        .map_err(AppError::Mtproto)?
        .ok_or_else(|| AppError::UserNotFound(username))?;

    Ok(Json(GetUserIdResponse {
        user_id: entity.id,
        username: entity.username,
        kind: entity.kind.as_str().to_string(),
    }))
}
