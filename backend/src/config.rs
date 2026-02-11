//! Configuration loading. Environment variables per developer-guide.md.

use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub xrpl_ws_url: String,
    pub xrpl_relayer_seed: String,
    pub xrpl_token_issuer: Option<String>,
    pub xrpl_platform_pool_address: String,
    pub confirmation_depth: u32,
}

impl Config {
    pub fn from_env() -> Result<Self, env::VarError> {
        Ok(Self {
            xrpl_ws_url: env::var("XRPL_WS_URL")
                .unwrap_or_else(|_| "wss://s.altnet.rippletest.net:51233".to_string()),
            xrpl_relayer_seed: env::var("XRPL_RELAYER_SEED")
                .map_err(|_| env::VarError::NotPresent)?,
            xrpl_token_issuer: env::var("XRPL_TOKEN_ISSUER").ok(),
            xrpl_platform_pool_address: env::var("XRPL_PLATFORM_POOL_ADDRESS")
                .map_err(|_| env::VarError::NotPresent)?,
            confirmation_depth: env::var("XRPL_CONFIRMATION_DEPTH")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(1),
        })
    }
}
