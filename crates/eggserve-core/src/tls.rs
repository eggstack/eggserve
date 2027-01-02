//! EggServe's compatibility facade for the neutral [`eggnet_tls`] crate.
//!
//! Identity parsing, SNI selection, client authentication, trust/CRL bounds,
//! and reload snapshots live in `eggnet-tls`. This module preserves the
//! historical `eggserve_core::tls` import path. HTTP/3-specific QUIC config
//! assembly lives in `eggserve-h3` (Plan 220); this facade delegates there.

pub use eggnet_tls::*;

#[cfg(feature = "http3")]
use std::path::Path;

#[cfg(feature = "http3")]
use eggserve_h3::quinn;

/// Build the EggServe-specific QUIC server configuration.
///
/// Delegates to the H3-owned assembly (`eggserve-h3::load_quic_server_config`);
/// no second QUIC/TLS implementation lives here.
#[cfg(feature = "http3")]
pub(crate) fn load_quic_server_config(
    cert_path: &Path,
    key_path: &Path,
    config: &crate::server::Http3Config,
) -> Result<quinn::ServerConfig, TlsError> {
    eggserve_h3::load_quic_server_config(cert_path, key_path, config)
}

/// Build an EggServe TCP TLS configuration requiring hybrid key exchange.
///
/// Pass the result to `RuntimeConfig::builder().tls_config(...)`. The
/// shared crate owns identity validation, client authentication and strict
/// TLS policy; EggServe adds the HTTP ALPN selection. This is for one
/// identity on the TCP listener, not QUIC or the reload handle.
///
/// # Errors
///
/// Returns an error if HTTP/2 isn't compiled in but was requested, or if
/// the identity, client trust material, or strict provider is invalid.
#[cfg(feature = "tls-pqc")]
pub fn require_hybrid_tcp_config(
    chain: Vec<rustls::pki_types::CertificateDer<'static>>,
    key: rustls::pki_types::PrivateKeyDer<'static>,
    client_auth: ClientAuthMode,
    client_roots: &[rustls::pki_types::CertificateDer<'static>],
    client_crls: Vec<rustls::pki_types::CertificateRevocationListDer<'static>>,
    http2: bool,
) -> Result<std::sync::Arc<rustls::ServerConfig>, TlsError> {
    if http2 && !cfg!(feature = "http2") {
        return Err(TlsError::InvalidTransportConfig(
            "HTTP/2 requires the EggServe http2 feature".into(),
        ));
    }
    let mut config =
        pqc::require_hybrid_server_config(chain, key, client_auth, client_roots, client_crls)?;
    config.alpn_protocols = http_alpn_protocols(http2);
    Ok(std::sync::Arc::new(config))
}

/// Build a single-identity TCP TLS configuration requiring RFC 10024
/// P384MLKEM1024 and TLS_AES_256_GCM_SHA384, with EggServe's HTTP ALPN.
/// Pass the result to `RuntimeConfig::builder().tls_config(...)`.
/// This constrains key establishment, not certificate signatures, and
/// does not imply full CNSA compliance or qualify QUIC.
/// # Errors
/// Returns an error if HTTP/2 isn't compiled in but was requested, or if
/// the identity, client trust material, or strict provider is invalid.
#[cfg(feature = "tls-pqc")]
pub fn require_category5_tcp_config(
    chain: Vec<rustls::pki_types::CertificateDer<'static>>,
    key: rustls::pki_types::PrivateKeyDer<'static>,
    client_auth: ClientAuthMode,
    client_roots: &[rustls::pki_types::CertificateDer<'static>],
    client_crls: Vec<rustls::pki_types::CertificateRevocationListDer<'static>>,
    http2: bool,
) -> Result<std::sync::Arc<rustls::ServerConfig>, TlsError> {
    if http2 && !cfg!(feature = "http2") {
        return Err(TlsError::InvalidTransportConfig(
            "HTTP/2 requires the EggServe http2 feature".into(),
        ));
    }
    let mut config =
        pqc::require_category5_server_config(chain, key, client_auth, client_roots, client_crls)?;
    config.alpn_protocols = http_alpn_protocols(http2);
    Ok(std::sync::Arc::new(config))
}
