use anyhow::{Context, Result};
use grammers_client::{Client, Config};
use grammers_client::client::updates::AuthorizationError;
use grammers_session::Session;
use std::env;
use tracing::{debug, info};

/// What kind of Telegram entity was resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntityKind {
    User,
    /// Supergroup or Channel — IDs are prefixed with -100 in Bot API style.
    Channel,
    /// Legacy small group chat.
    Group,
}

impl EntityKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            EntityKind::User => "user",
            EntityKind::Channel => "channel",
            EntityKind::Group => "group",
        }
    }
}

/// Result of a successful username resolution.
pub struct ResolvedEntity {
    /// Bot-API-style ID: plain for users, -100<id> for channels/supergroups.
    pub id: i64,
    pub username: String,
    pub kind: EntityKind,
}

/// Wraps the grammers MTProto client and provides high-level helpers.
pub struct MtprotoClient {
    client: Client,
}

impl MtprotoClient {
    /// Connect to Telegram MTProto and sign in as a bot.
    pub async fn connect() -> Result<Self> {
        let api_id: i32 = env::var("TG_API_ID")
            .context("TG_API_ID not set")?
            .parse()
            .context("TG_API_ID must be an integer")?;

        let api_hash = env::var("TG_API_HASH").context("TG_API_HASH not set")?;
        let bot_token = env::var("TG_BOT_TOKEN").context("TG_BOT_TOKEN not set")?;

        info!("Connecting to Telegram MTProto (api_id={})", api_id);

        let session = Session::new();

        let client = Client::connect(Config {
            session,
            api_id,
            api_hash: api_hash.clone(),
            params: Default::default(),
        })
        .await
        .context("Failed to connect to Telegram MTProto")?;

        if !client.is_authorized().await? {
            info!("Signing in as bot…");
            match client.bot_sign_in(&bot_token).await {
                Ok(_) => info!("Bot signed in successfully"),
                Err(e) => return Err(anyhow::anyhow!("Sign-in failed: {e}")),
            }
        } else {
            info!("Already authorized");
        }

        Ok(Self { client })
    }

    /// Resolve a username to a Telegram entity.
    pub async fn resolve_username(&self, username: &str) -> Result<Option<ResolvedEntity>> {
        let username = username.trim_start_matches('@');
        debug!("Resolving username: {}", username);

        match self.client.resolve_username(username).await {
            Ok(Some(chat)) => {
                let entity = match chat {
                    grammers_client::types::Chat::User(user) => ResolvedEntity {
                        id: user.id(),
                        username: user.username().unwrap_or(username).to_string(),
                        kind: EntityKind::User,
                    },
                    grammers_client::types::Chat::Channel(channel) => {
                        let bot_api_id = -(channel.id() + 1_000_000_000_000);
                        ResolvedEntity {
                            id: bot_api_id,
                            username: channel.username().unwrap_or(username).to_string(),
                            kind: EntityKind::Channel,
                        }
                    },
                    grammers_client::types::Chat::Group(group) => ResolvedEntity {
                        id: (-(group.id() + 1_000_000_000_000)),
                        username: username.to_string(),
                        kind: EntityKind::Group,
                    },
                };

                debug!(
                    "Resolved @{} -> id={} kind={}",
                    username, entity.id, entity.kind.as_str()
                );
                Ok(Some(entity))
            }
            Ok(None) => {
                debug!("Username not found: {}", username);
                Ok(None)
            }
            Err(e) => Err(anyhow::anyhow!("MTProto resolve error: {e}")),
        }
    }
}
