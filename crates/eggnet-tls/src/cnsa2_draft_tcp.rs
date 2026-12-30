//! Experimental TCP TLS algorithm profile based on the CNSA 2.0 TLS draft.
//!
//! This profile restricts negotiation and WebPKI validation. It is not a
//! complete CNSA PKIX profile validator, FIPS validation, or certification.
//! It does not change the legacy or hybrid profiles, and is not a QUIC API.

/// Restricted, no-policy PKIX draft subset with mandatory profile inspection.
#[cfg(feature = "cnsa2-pkix")]
pub mod pkix;

use std::sync::Arc;

use rustls::crypto::aws_lc_rs::{self, cipher_suite, kx_group};
use rustls::crypto::{CryptoProvider, WebPkiSupportedAlgorithms};
use rustls::pki_types::{CertificateDer, CertificateRevocationListDer, PrivateKeyDer};
use rustls::{ClientConfig, RootCertStore, ServerConfig, SignatureScheme};

use crate::TlsError;

fn provider() -> Result<Arc<CryptoProvider>, TlsError> {
    let mut provider = aws_lc_rs::default_provider();
    provider.kx_groups = vec![kx_group::MLKEM1024];
    provider.cipher_suites = vec![cipher_suite::TLS13_AES_256_GCM_SHA384];
    let mapping = provider.signature_verification_algorithms.mapping;
    let entry = mapping
        .iter()
        .find(|(scheme, _)| *scheme == SignatureScheme::ML_DSA_87)
        .filter(|(_, algorithms)| algorithms.len() == 1)
        .ok_or_else(|| {
            TlsError::InvalidCryptoProvider("ML-DSA-87 verification unavailable".into())
        })?;
    provider.signature_verification_algorithms = WebPkiSupportedAlgorithms {
        all: entry.1,
        mapping: std::slice::from_ref(entry),
    };
    Ok(Arc::new(provider))
}

fn validate_identity(
    certs: &[CertificateDer<'static>],
    key: &PrivateKeyDer<'static>,
    provider: &CryptoProvider,
) -> Result<(), TlsError> {
    let signing_key = provider
        .key_provider
        .load_private_key(key.clone_key())
        .map_err(|e| TlsError::InvalidKey(e.to_string()))?;
    let signer = signing_key
        .choose_scheme(&[SignatureScheme::ML_DSA_87])
        .filter(|signer| signer.scheme() == SignatureScheme::ML_DSA_87)
        .ok_or_else(|| TlsError::InvalidKey("identity must use ML-DSA-87".into()))?;
    drop(signer);
    rustls::sign::CertifiedKey::new(certs.to_vec(), signing_key)
        .keys_match()
        .map_err(|e| TlsError::InvalidKey(e.to_string()))
}

/// A bounded PEM identity with an ML-DSA-87 key matched to its leaf certificate.
///
/// This validates key compatibility and pairing, not the full PKIX draft
/// certificate profile or the trustworthiness of a chain.
pub struct Cnsa2DraftIdentity {
    certs: Vec<CertificateDer<'static>>,
    key: PrivateKeyDer<'static>,
}

impl Cnsa2DraftIdentity {
    /// Parse one private key and a bounded certificate chain using the
    /// explicit AWS-LC profile, rejecting non-ML-DSA-87 or unmatched keys.
    ///
    /// # Errors
    ///
    /// Returns a configuration error for malformed, oversized, unsupported,
    /// or mismatched identity material.
    pub fn from_pem(cert_pem: &[u8], key_pem: &[u8]) -> Result<Self, TlsError> {
        let provider = provider()?;
        let (certs, key) = crate::parse_identity_pem_material(cert_pem, key_pem)?;
        validate_identity(&certs, &key, &provider)?;
        Ok(Self { certs, key })
    }
}

/// Explicit private trust anchors and CRLs accepted for the TCP draft profile.
///
/// The handshake checks chain signatures, role-specific certificate usage,
/// the client-side server name, and revocation status using WebPKI. This
/// container does not validate the complete CNSA PKIX draft. Operators must
/// provide appropriate CA certificates and current, complete CRLs.
pub struct Cnsa2DraftTrust {
    roots: Arc<RootCertStore>,
    crls: Vec<CertificateRevocationListDer<'static>>,
}

impl Cnsa2DraftTrust {
    /// Parse bounded private trust roots and a nonempty bounded CRL set.
    ///
    /// No platform roots are consulted, and no revocation data is fetched.
    /// CRL applicability, signatures, expiry and status are checked during
    /// certificate verification.
    ///
    /// # Errors
    ///
    /// Returns a configuration error for invalid or missing trust material.
    pub fn from_pem(roots_pem: &[u8], crls_pem: &[u8]) -> Result<Self, TlsError> {
        let roots_der = crate::parse_trust_roots_pem(roots_pem)?;
        let crls = crate::parse_crls_pem(crls_pem)?;
        if crls.is_empty() {
            return Err(TlsError::InvalidCrl(
                "strict TCP profile requires CRLs".into(),
            ));
        }
        let mut roots = RootCertStore::empty();
        for cert in roots_der {
            roots
                .add(cert)
                .map_err(|e| TlsError::InvalidTrustRoots(e.to_string()))?;
        }
        // Validate CRL encoding at construction, not when first used.
        let roots = Arc::new(roots);
        rustls::client::WebPkiServerVerifier::builder_with_provider(
            Arc::clone(&roots),
            provider()?,
        )
        .with_crls(crls.clone())
        .enforce_revocation_expiration()
        .build()
        .map_err(|e| TlsError::InvalidCrl(e.to_string()))?;
        Ok(Self { roots, crls })
    }
}

/// Immutable validated TCP client configuration for the experimental draft
/// algorithm and private-trust profile.
pub struct Cnsa2DraftTcpClientConfig(Arc<ClientConfig>);

impl Cnsa2DraftTcpClientConfig {
    /// Build a TLS 1.3-only client that negotiates ML-KEM-1024,
    /// AES-256-GCM-SHA384 and ML-DSA-87, with explicit WebPKI trust and
    /// chain revocation checks. Resumption and early data are disabled.
    ///
    /// The optional identity is sent when required by a server. ALPN is
    /// bounded and explicitly chosen by the TCP application.
    ///
    /// # Errors
    ///
    /// Returns a configuration error for invalid trust, identity or ALPN.
    pub fn new(
        trust: &Cnsa2DraftTrust,
        identity: Option<&Cnsa2DraftIdentity>,
        alpn: Vec<Vec<u8>>,
    ) -> Result<Self, TlsError> {
        crate::validate_alpn(&alpn)?;
        let provider = provider()?;
        let verifier = rustls::client::WebPkiServerVerifier::builder_with_provider(
            Arc::clone(&trust.roots),
            Arc::clone(&provider),
        )
        .with_crls(trust.crls.clone())
        .enforce_revocation_expiration()
        .build()
        .map_err(|e| TlsError::InvalidCrl(e.to_string()))?;
        let builder = ClientConfig::builder_with_provider(Arc::clone(&provider))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|e| TlsError::InvalidCryptoProvider(e.to_string()))?
            .dangerous()
            .with_custom_certificate_verifier(verifier);
        let mut config = if let Some(identity) = identity {
            validate_identity(&identity.certs, &identity.key, &provider)?;
            builder
                .with_client_auth_cert(identity.certs.clone(), identity.key.clone_key())
                .map_err(|e| TlsError::InvalidKey(e.to_string()))?
        } else {
            builder.with_no_client_auth()
        };
        config.alpn_protocols = alpn;
        config.resumption = rustls::client::Resumption::disabled();
        config.enable_early_data = false;
        Ok(Self(Arc::new(config)))
    }

    /// Borrow the immutable validated configuration for a caller-owned TCP
    /// TLS connection. A separately modified Rustls configuration is not
    /// covered by this profile.
    #[must_use]
    pub fn client_config(&self) -> &Arc<ClientConfig> {
        &self.0
    }
}

/// Immutable validated single-identity TCP server configuration for the
/// experimental draft algorithm and private-trust profile.
pub struct Cnsa2DraftTcpServerConfig(Arc<ServerConfig>);

impl Cnsa2DraftTcpServerConfig {
    /// Construct the TLS 1.3-only server with the draft algorithm restrictions.
    ///
    /// If client trust is supplied, client certificates are required and
    /// verified with explicit trust roots and full-chain CRL checks. Otherwise
    /// client certificate authentication is not requested. Anonymous fallback
    /// after requesting a certificate is not supported.
    ///
    /// No early data, resumption, stateless ticket configuration, SNI
    /// resolver, or raw-config reload surface is exposed by this constructor.
    ///
    /// # Errors
    ///
    /// Returns a configuration error for invalid trust, identity or ALPN.
    pub fn new(
        identity: &Cnsa2DraftIdentity,
        client_trust: Option<&Cnsa2DraftTrust>,
        alpn: Vec<Vec<u8>>,
    ) -> Result<Self, TlsError> {
        crate::validate_alpn(&alpn)?;
        let provider = provider()?;
        validate_identity(&identity.certs, &identity.key, &provider)?;
        let verifier = if let Some(trust) = client_trust {
            rustls::server::WebPkiClientVerifier::builder_with_provider(
                Arc::clone(&trust.roots),
                Arc::clone(&provider),
            )
            .with_crls(trust.crls.clone())
            .enforce_revocation_expiration()
            .build()
            .map_err(|e| TlsError::InvalidCrl(e.to_string()))?
        } else {
            rustls::server::WebPkiClientVerifier::no_client_auth()
        };
        let mut config = ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|e| TlsError::InvalidCryptoProvider(e.to_string()))?
            .with_client_cert_verifier(verifier)
            .with_single_cert(identity.certs.clone(), identity.key.clone_key())
            .map_err(|e| TlsError::InvalidKey(e.to_string()))?;
        config.alpn_protocols = alpn;
        crate::pqc::apply_strict_server_settings(&mut config);
        Ok(Self(Arc::new(config)))
    }

    /// Borrow the immutable validated configuration for a caller-owned TCP
    /// TLS acceptor. A separately modified Rustls configuration is not
    /// covered by this profile.
    #[must_use]
    pub fn server_config(&self) -> &Arc<ServerConfig> {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::{CipherSuite, NamedGroup};

    #[test]
    fn provider_restricts_algorithms_without_changing_aws_lc_defaults() {
        let provider = provider().unwrap();
        assert_eq!(provider.kx_groups.len(), 1);
        assert_eq!(provider.kx_groups[0].name(), NamedGroup::MLKEM1024);
        assert_eq!(provider.cipher_suites.len(), 1);
        assert_eq!(
            provider.cipher_suites[0].suite(),
            CipherSuite::TLS13_AES_256_GCM_SHA384
        );
        assert_eq!(
            provider
                .signature_verification_algorithms
                .supported_schemes(),
            [SignatureScheme::ML_DSA_87]
        );
        assert_eq!(provider.signature_verification_algorithms.all.len(), 1);
        let default = aws_lc_rs::default_provider();
        assert!(default.kx_groups.len() > 1);
        assert!(default.signature_verification_algorithms.all.len() > 1);
    }

    #[test]
    fn identity_parse_preserves_input_bound() {
        let oversized = vec![b'A'; crate::MAX_IDENTITY_PEM_BYTES + 1];
        assert!(matches!(
            Cnsa2DraftIdentity::from_pem(&oversized, b""),
            Err(TlsError::CertReadError(_))
        ));
        assert!(matches!(
            Cnsa2DraftIdentity::from_pem(b"", &oversized),
            Err(TlsError::KeyReadError(_))
        ));
    }
}
