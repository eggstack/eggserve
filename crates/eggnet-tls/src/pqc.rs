//! Explicit AWS-LC provider selection for hybrid key exchange.

use std::sync::Arc;

use rustls::crypto::aws_lc_rs::{self, kx_group::X25519MLKEM768};
use rustls::crypto::CryptoProvider;

/// Prefer hybrid X25519MLKEM768 while retaining AWS-LC's other supported groups.
///
/// Use the returned provider for a client or server configuration and its
/// certificate verification. This does not change the process-wide provider,
/// configure certificate authentication, or require a post-quantum handshake.
/// Callers still own the transport, TLS versions, trust and session policy.
#[must_use]
pub fn prefer_hybrid_provider() -> Arc<CryptoProvider> {
    let mut provider = aws_lc_rs::default_provider();
    provider
        .kx_groups
        .retain(|group| group.name() != X25519MLKEM768.name());
    provider.kx_groups.insert(0, X25519MLKEM768);
    Arc::new(provider)
}
