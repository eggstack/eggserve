//! Opt-in static HTTP/1 origin over a caller-owned stream (Plan 346).

use std::{path::Path, sync::Arc};

use eggserve_primitives::{
    connection_info::Scheme,
    policy::{StaticMetadataPolicy, StaticPolicy},
};
use eggserve_server::{
    connection::{
        serve_http1_connection, ConnectionContext, ConnectionOutcome, ConnectionShutdown,
    },
    response_policy::ResponsePolicy,
    RuntimeConfig, RuntimeState, ServiceError,
};
use eggserve_static::StaticService;
use tokio::io::{AsyncRead, AsyncWrite};

/// A confined, static-only eepsite origin for a caller-owned HTTP/1 stream.
///
/// The profile suppresses `Date`, `Server`, and filesystem-derived validators,
/// retains generic errors, sets a zero request-body limit, and disallows
/// directory listings, dotfiles, and symlink following. Omitting `Date` is an explicit HTTP
/// compatibility tradeoff. This minimizes metadata exposure, not HTTP
/// fingerprintability or network-level timing correlation.
///
/// Construct one instance per site and reuse it across admitted streams so
/// local resource limits are shared. The caller accepts and limits streams
/// and owns transport policy and any responses it generates itself.
#[derive(Clone)]
pub struct StaticEepsite {
    service: StaticService,
    config: Arc<RuntimeConfig>,
    runtime: Arc<RuntimeState>,
}

impl StaticEepsite {
    /// Pin the site's document root and configure the opt-in profile.
    ///
    /// # Errors
    ///
    /// Returns an error if the root cannot be pinned or the runtime policy
    /// fails validation. Startup errors are local to the caller.
    pub fn new(root: impl AsRef<Path>) -> Result<Self, ServiceError> {
        let mut policy = StaticPolicy::safe_default();
        policy.static_metadata = StaticMetadataPolicy::minimal_fingerprint();
        let service = StaticService::builder(root).policy(policy).build()?;
        let config = Arc::new(
            RuntimeConfig::builder()
                .response_policy(ResponsePolicy::minimal_fingerprint())
                .max_request_body_bytes(0)
                .build()
                .map_err(|err| ServiceError::internal(err.to_string()))?,
        );
        let runtime = Arc::new(RuntimeState::new(&config));
        Ok(Self {
            service,
            config,
            runtime,
        })
    }

    /// Serve an already-admitted byte stream, without opening a listener or
    /// attaching socket endpoint metadata to requests.
    pub async fn serve<I>(&self, stream: I, shutdown: &ConnectionShutdown) -> ConnectionOutcome
    where
        I: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        serve_http1_connection(
            stream,
            self.service.clone(),
            Arc::clone(&self.config),
            ConnectionContext::for_non_socket(Scheme::Http, None),
            Arc::clone(&self.runtime),
            shutdown,
        )
        .await
    }
}
