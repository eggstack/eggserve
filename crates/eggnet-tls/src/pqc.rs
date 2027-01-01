//! Explicit AWS-LC provider selection for hybrid key exchange.

use std::sync::Arc;

use rustls::crypto::aws_lc_rs::{
    self,
    cipher_suite::TLS13_AES_256_GCM_SHA384,
    kx_group::{SECP384R1MLKEM1024, X25519MLKEM768},
};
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

pub(crate) fn require_hybrid_provider() -> Arc<CryptoProvider> {
    let mut provider = aws_lc_rs::default_provider();
    provider.kx_groups = vec![X25519MLKEM768];
    Arc::new(provider)
}

pub(crate) fn require_category5_provider() -> Arc<CryptoProvider> {
    let mut provider = aws_lc_rs::default_provider();
    provider.kx_groups = vec![SECP384R1MLKEM1024];
    provider.cipher_suites = vec![TLS13_AES_256_GCM_SHA384];
    Arc::new(provider)
}

/// Build a TLS 1.3 client that requires hybrid X25519MLKEM768 on each handshake.
///
/// Retains WebPKI certificate and hostname verification using the supplied
/// roots. Resumption and early data are disabled. The optional identity is
/// the certificate chain and private key used for client authentication.
///
/// # Errors
///
/// Returns a rustls error if the protocol or client identity is invalid.
pub fn require_hybrid_client_config(
    roots: rustls::RootCertStore,
    identity: Option<(
        Vec<rustls::pki_types::CertificateDer<'static>>,
        rustls::pki_types::PrivateKeyDer<'static>,
    )>,
) -> Result<rustls::ClientConfig, rustls::Error> {
    strict_client_config(require_hybrid_provider(), roots, identity)
}

/// Require TLS 1.3 with RFC 10024 P384MLKEM1024 and AES-256-GCM/SHA-384.
///
/// Certificates and hostnames are verified with the supplied trust roots.
/// Resumption and early data are disabled. This is a strict key-establishment
/// profile, not a post-quantum certificate-authentication or CNSA claim.
///
/// # Errors
///
/// Returns a rustls error if the protocol or client identity is invalid.
pub fn require_category5_client_config(
    roots: rustls::RootCertStore,
    identity: Option<(
        Vec<rustls::pki_types::CertificateDer<'static>>,
        rustls::pki_types::PrivateKeyDer<'static>,
    )>,
) -> Result<rustls::ClientConfig, rustls::Error> {
    strict_client_config(require_category5_provider(), roots, identity)
}

fn strict_client_config(
    provider: Arc<CryptoProvider>,
    roots: rustls::RootCertStore,
    identity: Option<(
        Vec<rustls::pki_types::CertificateDer<'static>>,
        rustls::pki_types::PrivateKeyDer<'static>,
    )>,
) -> Result<rustls::ClientConfig, rustls::Error> {
    let builder = rustls::ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_root_certificates(roots);
    let mut config = match identity {
        Some((chain, key)) => builder.with_client_auth_cert(chain, key)?,
        None => builder.with_no_client_auth(),
    };
    config.resumption = rustls::client::Resumption::disabled();
    config.enable_early_data = false;
    Ok(config)
}

/// Build a single-identity TLS 1.3 server requiring hybrid X25519MLKEM768.
///
/// No TLS 1.3 session tickets or early data are permitted. Client-auth mode,
/// trust roots and revocation material have the same meaning as on the
/// legacy server builder. This constructor does not change existing defaults.
///
/// # Errors
///
/// Returns a configuration error for invalid identity or client-auth material.
pub fn require_hybrid_server_config(
    chain: Vec<rustls::pki_types::CertificateDer<'static>>,
    key: rustls::pki_types::PrivateKeyDer<'static>,
    client_auth: crate::ClientAuthMode,
    client_roots: &[rustls::pki_types::CertificateDer<'static>],
    client_crls: Vec<rustls::pki_types::CertificateRevocationListDer<'static>>,
) -> Result<rustls::ServerConfig, crate::TlsError> {
    strict_server_config(
        require_hybrid_provider(),
        chain,
        key,
        client_auth,
        client_roots,
        client_crls,
    )
}

/// Require TLS 1.3 with RFC 10024 P384MLKEM1024 and AES-256-GCM/SHA-384.
///
/// Client authentication and CRLs retain their normal meaning. No session
/// tickets or early data are allowed. This profile does not constrain the
/// certificate signature algorithms or imply CNSA or FIPS validation.
///
/// # Errors
///
/// Returns a configuration error for invalid identity or client-auth material.
pub fn require_category5_server_config(
    chain: Vec<rustls::pki_types::CertificateDer<'static>>,
    key: rustls::pki_types::PrivateKeyDer<'static>,
    client_auth: crate::ClientAuthMode,
    client_roots: &[rustls::pki_types::CertificateDer<'static>],
    client_crls: Vec<rustls::pki_types::CertificateRevocationListDer<'static>>,
) -> Result<rustls::ServerConfig, crate::TlsError> {
    strict_server_config(
        require_category5_provider(),
        chain,
        key,
        client_auth,
        client_roots,
        client_crls,
    )
}

fn strict_server_config(
    provider: Arc<CryptoProvider>,
    chain: Vec<rustls::pki_types::CertificateDer<'static>>,
    key: rustls::pki_types::PrivateKeyDer<'static>,
    client_auth: crate::ClientAuthMode,
    client_roots: &[rustls::pki_types::CertificateDer<'static>],
    client_crls: Vec<rustls::pki_types::CertificateRevocationListDer<'static>>,
) -> Result<rustls::ServerConfig, crate::TlsError> {
    let verifier = crate::build_client_verifier_with_provider(
        client_auth,
        client_roots,
        client_crls,
        Arc::clone(&provider),
    )?;
    let mut config = rustls::ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|error| crate::TlsError::InvalidCryptoProvider(error.to_string()))?
        .with_client_cert_verifier(verifier)
        .with_single_cert(chain, key)
        .map_err(|error| crate::TlsError::InvalidKey(error.to_string()))?;
    apply_strict_server_settings(&mut config);
    Ok(config)
}

pub(crate) fn apply_strict_server_settings(config: &mut rustls::ServerConfig) {
    config.send_tls13_tickets = 0;
    config.session_storage = Arc::new(rustls::server::NoServerSessionStorage {});
    config.max_early_data_size = 0;
    config.send_half_rtt_data = false;
}
