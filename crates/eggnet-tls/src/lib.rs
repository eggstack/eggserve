//! Neutral rustls server identity, trust, client-authentication, and reload
//! configuration.
//!
//! This crate intentionally contains no EggServe, Eggress, HTTP runtime, proxy,
//! tracing, CLI, or Python dependencies. Applications own transport adapters,
//! filesystem watching, and operational logging.
//!
//! The crate provides bounded PEM parsing, validated SNI identity selection,
//! explicit WebPKI client authentication, and atomic replacement of immutable
//! snapshots for new handshakes. It does not provide certificate management,
//! filesystem watching, or application-level TLS policy.
use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::{Arc, RwLock};

/// Shared hybrid provider construction, separate from application policy.
#[cfg(feature = "pqc")]
pub mod pqc;

use rustls::ServerConfig;
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, CertificateRevocationListDer, PrivateKeyDer};

/// Maximum named SNI identities per [`TlsServerConfig`] (exact + wildcard
/// combined; the optional default identity is separate).
pub const MAX_TLS_IDENTITIES: usize = 64;
/// Maximum DNS length for an SNI identity (DNS limit, without `*.` prefix).
pub const MAX_SNI_LEN: usize = 253;
/// Maximum identity certificate or key PEM size accepted before parsing.
///
/// Plan 324: matches [`MAX_TRUST_PEM_BYTES`] so an oversized or adversarial
/// local identity file cannot consume parser time/memory before the chain and
/// key-count checks run.
pub const MAX_IDENTITY_PEM_BYTES: usize = 1024 * 1024;
/// Maximum trust anchors for client authentication.
pub const MAX_TRUST_ROOTS: usize = 256;
/// Maximum CRLs for client authentication.
pub const MAX_CRLS: usize = 16;
/// Maximum ALPN protocols advertised by one server configuration.
pub const MAX_ALPN_PROTOCOLS: usize = 16;
/// Maximum bytes per ALPN protocol identifier (TLS wire limit).
pub const MAX_ALPN_PROTOCOL_LEN: usize = 255;
/// Maximum certificates per server identity chain.
pub const MAX_IDENTITY_CHAIN: usize = 8;
/// Maximum PEM bytes accepted for trust-root/CRL parsing (1 MiB).
pub const MAX_TRUST_PEM_BYTES: usize = 1024 * 1024;

/// Errors from TLS identity, trust, and ALPN configuration.
#[derive(Debug)]
pub enum TlsError {
    /// The certificate file could not be opened.
    CertFileNotFound(String),
    /// The private key file could not be opened.
    KeyFileNotFound(String),
    /// The certificate file could not be parsed as PEM.
    CertReadError(String),
    /// The private key file could not be parsed as PEM.
    KeyReadError(String),
    /// The certificate material contained no usable certificate.
    NoCertificatesFound,
    /// The key material contained no usable private key.
    NoPrivateKeyFound,
    /// The key material contained more than one private key; exactly one is
    /// required.
    MultiplePrivateKeysFound,
    /// The private key was malformed or did not match the certificate chain.
    InvalidKey(String),
    /// The SNI identity name was malformed.
    InvalidSniName(String),
    /// The same SNI identity name was configured more than once.
    DuplicateIdentity(String),
    /// More SNI identities than [`MAX_TLS_IDENTITIES`] were configured.
    TooManyIdentities,
    /// No SNI identity was configured.
    NoIdentities,
    /// The trust anchors were malformed or not usable as trust anchors.
    InvalidTrustRoots(String),
    /// More trust anchors than [`MAX_TRUST_ROOTS`] were supplied.
    TooManyTrustRoots,
    /// The certificate revocation list was malformed.
    InvalidCrl(String),
    /// More CRLs than [`MAX_CRLS`] were supplied.
    TooManyCrls,
    /// Client authentication was requested without any trust anchor.
    TrustRootsRequired,
    /// The ALPN advertisement was malformed or out of bounds.
    InvalidAlpn(String),
    /// The configured crypto provider could not serve the requested
    /// protocol versions.
    InvalidCryptoProvider(String),
    /// A transport adapter's TLS configuration was out of range.
    InvalidTransportConfig(String),
}

impl fmt::Display for TlsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CertFileNotFound(path) => write!(f, "certificate file not found: {path}"),
            Self::KeyFileNotFound(path) => write!(f, "key file not found: {path}"),
            Self::CertReadError(msg) => write!(f, "failed to read certificate: {msg}"),
            Self::KeyReadError(msg) => write!(f, "failed to read key: {msg}"),
            Self::NoCertificatesFound => {
                write!(f, "no valid certificates found in certificate file")
            }
            Self::NoPrivateKeyFound => write!(f, "no valid private key found in key file"),
            Self::MultiplePrivateKeysFound => {
                write!(f, "multiple private keys found; exactly one is required")
            }
            Self::InvalidKey(msg) => write!(f, "invalid private key: {msg}"),
            Self::InvalidSniName(msg) => write!(f, "invalid SNI identity: {msg}"),
            Self::DuplicateIdentity(name) => write!(f, "duplicate TLS identity: {name}"),
            Self::TooManyIdentities => {
                write!(f, "too many TLS identities (max {MAX_TLS_IDENTITIES})")
            }
            Self::NoIdentities => write!(f, "no TLS identities configured"),
            Self::InvalidTrustRoots(msg) => write!(f, "invalid trust roots: {msg}"),
            Self::TooManyTrustRoots => {
                write!(f, "too many trust roots (max {MAX_TRUST_ROOTS})")
            }
            Self::InvalidCrl(msg) => write!(f, "invalid CRL: {msg}"),
            Self::TooManyCrls => write!(f, "too many CRLs (max {MAX_CRLS})"),
            Self::TrustRootsRequired => {
                write!(f, "client authentication requires at least one trust root")
            }
            Self::InvalidAlpn(msg) => write!(f, "invalid ALPN protocols: {msg}"),
            Self::InvalidCryptoProvider(msg) => {
                write!(f, "invalid TLS crypto provider: {msg}")
            }
            Self::InvalidTransportConfig(msg) => {
                write!(f, "invalid transport configuration: {msg}")
            }
        }
    }
}

impl std::error::Error for TlsError {}

/// Client-certificate authentication policy (Plan 203 Track C).
///
/// Built-in verification uses rustls/WebPKI against explicit trust roots.
/// No Python callback is invoked during verification. Revocation is explicit:
/// when no CRL policy is configured, no revocation checking is implied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClientAuthMode {
    /// No client authentication offered (default, backwards compatible).
    #[default]
    Disabled,
    /// Client authentication offered; unauthenticated clients allowed.
    /// Authenticated clients expose verified metadata.
    Optional,
    /// Handshake fails when no acceptable client certificate is supplied.
    Required,
}

/// Load a rustls server configuration from PEM certificate and key files.
pub fn load_tls_config(cert_path: &Path, key_path: &Path) -> Result<Arc<ServerConfig>, TlsError> {
    load_tls_config_with_http2(cert_path, key_path, cfg!(feature = "http2"))
}

/// Load a rustls server configuration and explicitly choose the advertised
/// application protocols.
///
/// Rust CLI callers built with `http2` normally use the default loader, which
/// advertises `h2` before `http/1.1`. Compatibility frontends can pass
/// `false` to keep their HTTP/1.1-only contract even when linked with a core
/// build that has H2 enabled.
pub fn load_tls_config_with_http2(
    cert_path: &Path,
    key_path: &Path,
    http2: bool,
) -> Result<Arc<ServerConfig>, TlsError> {
    load_tls_config_with_alpn(cert_path, key_path, http_alpn_protocols(http2))
}

/// Load a rustls server configuration with an explicit ALPN advertisement.
///
/// This is the neutral hook for non-HTTP transports (Plan 222): the caller
/// supplies its own protocol identifiers (e.g. proxy-negotiated ALPN) instead
/// of the HTTP `h2`/`http/1.1` convenience. An empty list advertises no ALPN.
/// Entries are bounded ([`MAX_ALPN_PROTOCOLS`] × [`MAX_ALPN_PROTOCOL_LEN`]).
pub fn load_tls_config_with_alpn(
    cert_path: &Path,
    key_path: &Path,
    alpn: Vec<Vec<u8>>,
) -> Result<Arc<ServerConfig>, TlsError> {
    validate_alpn(&alpn)?;
    let (certs, key) = load_identity(cert_path, key_path)?;
    build_single_cert_config(certs, key, alpn)
}

/// Validate an explicit ALPN advertisement list (neutral hook, Plan 222).
fn validate_alpn(alpn: &[Vec<u8>]) -> Result<(), TlsError> {
    if alpn.len() > MAX_ALPN_PROTOCOLS {
        return Err(TlsError::InvalidAlpn(format!(
            "too many ALPN protocols (max {MAX_ALPN_PROTOCOLS})"
        )));
    }
    for protocol in alpn {
        if protocol.is_empty() || protocol.len() > MAX_ALPN_PROTOCOL_LEN {
            return Err(TlsError::InvalidAlpn(format!(
                "ALPN protocol length must be 1..={MAX_ALPN_PROTOCOL_LEN}"
            )));
        }
    }
    Ok(())
}

/// Parse one identity from PEM bytes (caller-supplied in-memory material).
///
/// Validates exactly one private key and at least one certificate; key/cert
/// pairing is checked via the active crypto provider before return.
pub fn parse_identity_pem(
    cert_pem: &[u8],
    key_pem: &[u8],
) -> Result<(Vec<CertificateDer<'static>>, PrivateKeyDer<'static>), TlsError> {
    use std::io::Cursor;
    if cert_pem.len() > MAX_IDENTITY_PEM_BYTES {
        return Err(TlsError::CertReadError(format!(
            "certificate PEM too large (max {MAX_IDENTITY_PEM_BYTES} bytes)"
        )));
    }
    if key_pem.len() > MAX_IDENTITY_PEM_BYTES {
        return Err(TlsError::KeyReadError(format!(
            "key PEM too large (max {MAX_IDENTITY_PEM_BYTES} bytes)"
        )));
    }
    let certs = CertificateDer::pem_reader_iter(Cursor::new(cert_pem))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| TlsError::CertReadError(e.to_string()))?;
    if certs.is_empty() {
        return Err(TlsError::NoCertificatesFound);
    }
    if certs.len() > MAX_IDENTITY_CHAIN {
        return Err(TlsError::InvalidKey(format!(
            "certificate chain too long (max {MAX_IDENTITY_CHAIN})"
        )));
    }
    let mut private_key = None;
    let mut key_count = 0;
    for item in PrivateKeyDer::pem_reader_iter(Cursor::new(key_pem)) {
        let key = item.map_err(|e| TlsError::KeyReadError(e.to_string()))?;
        key_count += 1;
        private_key = Some(key);
    }
    if key_count > 1 {
        return Err(TlsError::MultiplePrivateKeysFound);
    }
    let key = private_key.ok_or(TlsError::NoPrivateKeyFound)?;
    validate_key_pair(&certs, &key)?;
    Ok((certs, key))
}

/// Parse trust anchors from PEM bytes (bounded, validated at load).
pub fn parse_trust_roots_pem(pem: &[u8]) -> Result<Vec<CertificateDer<'static>>, TlsError> {
    if pem.len() > MAX_TRUST_PEM_BYTES {
        return Err(TlsError::InvalidTrustRoots("trust PEM too large".into()));
    }
    use std::io::Cursor;
    let certs = CertificateDer::pem_reader_iter(Cursor::new(pem))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| TlsError::InvalidTrustRoots(e.to_string()))?;
    if certs.is_empty() {
        return Err(TlsError::InvalidTrustRoots("no certificates found".into()));
    }
    if certs.len() > MAX_TRUST_ROOTS {
        return Err(TlsError::TooManyTrustRoots);
    }
    // Validate each anchor parses as a trust anchor now (fail before ready).
    let mut store = rustls::RootCertStore::empty();
    for cert in &certs {
        store
            .add(cert.clone())
            .map_err(|e| TlsError::InvalidTrustRoots(e.to_string()))?;
    }
    Ok(certs)
}

/// Parse CRLs from PEM bytes (bounded, validated at load).
pub fn parse_crls_pem(pem: &[u8]) -> Result<Vec<CertificateRevocationListDer<'static>>, TlsError> {
    if pem.len() > MAX_TRUST_PEM_BYTES {
        return Err(TlsError::InvalidCrl("CRL PEM too large".into()));
    }
    use std::io::Cursor;
    let crls = CertificateRevocationListDer::pem_reader_iter(Cursor::new(pem))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| TlsError::InvalidCrl(e.to_string()))?;
    if crls.len() > MAX_CRLS {
        return Err(TlsError::TooManyCrls);
    }
    Ok(crls)
}

/// The rustls crypto provider used for every configuration this crate builds.
///
/// The provider is explicit rather than process-global: construction must not
/// panic when a downstream dependency graph enables both `ring` and
/// `aws-lc-rs`, and key validation must use the same provider as handshakes.
///
/// rustls 0.23.48 deprecates `crypto::ring::default_provider()` because the
/// *ring* backend offers no post-quantum key exchange. EggServe's production
/// graph is *ring*-only by policy (`deny.toml` bans `openssl-sys` and keeps
/// `aws-lc-rs` dev-only through `rcgen`), and rustls exposes no other public
/// constructor for a *ring*-backed provider, so this call stays until the
/// provider policy itself changes (recorded in `docs/dependency-policy.md`).
#[allow(deprecated)]
fn crypto_provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

fn build_single_cert_config(
    certs: Vec<CertificateDer<'static>>,
    key: PrivateKeyDer<'static>,
    alpn: Vec<Vec<u8>>,
) -> Result<Arc<ServerConfig>, TlsError> {
    if certs.len() > MAX_IDENTITY_CHAIN {
        return Err(TlsError::InvalidKey(format!(
            "certificate chain too long (max {MAX_IDENTITY_CHAIN})"
        )));
    }
    let mut config = ServerConfig::builder_with_provider(crypto_provider())
        .with_safe_default_protocol_versions()
        .map_err(|e| TlsError::InvalidCryptoProvider(e.to_string()))?
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .map_err(|e| TlsError::InvalidKey(e.to_string()))?;
    config.alpn_protocols = alpn;
    // Conservative defaults: no 0-RTT, rustls default ticket policy (stateless
    // disabled / NeverProducesTickets). Set explicitly so upgrades cannot
    // silently enable early data.
    config.max_early_data_size = 0;
    Ok(Arc::new(config))
}

/// Load one certificate chain and exactly one private key from PEM files.
///
/// Both files are read through [`MAX_IDENTITY_PEM_BYTES`] before parsing, so a
/// very large or adversarial identity cannot consume parser time/memory; the
/// in-memory parser then applies the chain/key-count checks (Plan 324).
pub fn load_identity(
    cert_path: &Path,
    key_path: &Path,
) -> Result<(Vec<CertificateDer<'static>>, PrivateKeyDer<'static>), TlsError> {
    let cert_pem = read_identity_pem_file(
        cert_path,
        TlsError::CertFileNotFound,
        TlsError::CertReadError,
    )?;
    let key_pem =
        read_identity_pem_file(key_path, TlsError::KeyFileNotFound, TlsError::KeyReadError)?;
    parse_identity_pem(&cert_pem, &key_pem)
}

/// Read at most [`MAX_IDENTITY_PEM_BYTES`] bytes from one identity file.
///
/// `take(MAX + 1)` is authoritative: a file that grows after `open` is still
/// rejected, and the buffer never exceeds the ceiling. The `not_found` and
/// `read_error` constructors keep the existing certificate/key error variants.
fn read_identity_pem_file(
    path: &Path,
    not_found: fn(String) -> TlsError,
    read_error: fn(String) -> TlsError,
) -> Result<Vec<u8>, TlsError> {
    let file = File::open(path).map_err(|_| not_found(path.display().to_string()))?;
    let mut buf = Vec::new();
    file.take((MAX_IDENTITY_PEM_BYTES as u64) + 1)
        .read_to_end(&mut buf)
        .map_err(|e| read_error(e.to_string()))?;
    if buf.len() > MAX_IDENTITY_PEM_BYTES {
        return Err(read_error(format!(
            "identity PEM too large (max {MAX_IDENTITY_PEM_BYTES} bytes)"
        )));
    }
    Ok(buf)
}

/// Validate key/cert pairing early via the ring provider (never defer an
/// obvious mismatch to the first hostile connection).
fn validate_key_pair(
    certs: &[CertificateDer<'static>],
    key: &PrivateKeyDer<'static>,
) -> Result<(), TlsError> {
    validate_key_pair_with_provider(certs, key, &crypto_provider())
}

fn validate_key_pair_with_provider(
    certs: &[CertificateDer<'static>],
    key: &PrivateKeyDer<'static>,
    provider: &rustls::crypto::CryptoProvider,
) -> Result<(), TlsError> {
    let signing_key = provider
        .key_provider
        .load_private_key(key.clone_key())
        .map_err(|e| TlsError::InvalidKey(e.to_string()))?;
    let ck = rustls::sign::CertifiedKey::new(certs.to_vec(), signing_key);
    ck.keys_match()
        .map_err(|e| TlsError::InvalidKey(e.to_string()))?;
    Ok(())
}

/// Normalize and validate an SNI identity name.
///
/// Returns `(is_wildcard, normalized)` where wildcard names keep the `*.`
/// prefix lowercased (e.g. `*.example.com`). Exact names are lowercased DNS
/// names. Validation is DNS-conventional: ASCII, length bounds, label rules;
/// wildcard is single-level only (`*.example.com` matches one label, never
/// bare `example.com` or multi-level).
fn normalize_sni_name(name: &str) -> Result<(bool, String), TlsError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(TlsError::InvalidSniName("empty SNI name".into()));
    }
    if trimmed.len() > MAX_SNI_LEN + 2 {
        return Err(TlsError::InvalidSniName(format!(
            "SNI name too long (max {MAX_SNI_LEN})"
        )));
    }
    let lower = trimmed.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("*.") {
        if rest.is_empty() || rest.contains('*') {
            return Err(TlsError::InvalidSniName(
                "wildcard must be exactly '*.suffix'".into(),
            ));
        }
        validate_dns_labels(rest)?;
        // Conventional wildcard: suffix should contain a dot (avoid `*.com`).
        if !rest.contains('.') {
            return Err(TlsError::InvalidSniName(
                "wildcard suffix must contain a dot (e.g. *.example.com)".into(),
            ));
        }
        if rest.len() > MAX_SNI_LEN {
            return Err(TlsError::InvalidSniName(format!(
                "wildcard suffix too long (max {MAX_SNI_LEN})"
            )));
        }
        Ok((true, format!("*.{rest}")))
    } else {
        if lower.contains('*') {
            return Err(TlsError::InvalidSniName(
                "wildcard only allowed as leading '*.'".into(),
            ));
        }
        validate_dns_labels(&lower)?;
        // Extra strictness via rustls DNS parsing for exact names.
        if rustls::pki_types::DnsName::try_from(lower.as_str()).is_err() {
            return Err(TlsError::InvalidSniName(format!(
                "invalid DNS name: {trimmed}"
            )));
        }
        Ok((false, lower))
    }
}

fn validate_dns_labels(name: &str) -> Result<(), TlsError> {
    if name.is_empty() || name.len() > MAX_SNI_LEN {
        return Err(TlsError::InvalidSniName(format!(
            "DNS name length must be 1..={MAX_SNI_LEN}"
        )));
    }
    if name.starts_with('.') || name.ends_with('.') || name.starts_with('-') {
        return Err(TlsError::InvalidSniName(
            "invalid DNS label placement".into(),
        ));
    }
    for label in name.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err(TlsError::InvalidSniName("invalid DNS label length".into()));
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err(TlsError::InvalidSniName(
                "DNS label must not start/end with '-'".into(),
            ));
        }
        if !label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(TlsError::InvalidSniName(
                "DNS labels must be ASCII alphanumeric or '-'".into(),
            ));
        }
    }
    Ok(())
}

/// SNI resolver with exact priority, single-level wildcard fallback, and an
/// optional default for no-SNI/no-match clients.
///
/// No blocking filesystem/network IO occurs in [`rustls::server::ResolvesServerCert::resolve`];
/// it is pure in-memory map lookup. SNI input is bounded (253 chars) before
/// use; key/cert bytes are never logged.
#[derive(Debug)]
struct SniResolver {
    exact: HashMap<String, Arc<rustls::sign::CertifiedKey>>,
    wildcards: Vec<(String, Arc<rustls::sign::CertifiedKey>)>,
    default: Option<Arc<rustls::sign::CertifiedKey>>,
}

impl rustls::server::ResolvesServerCert for SniResolver {
    fn resolve(
        &self,
        client_hello: rustls::server::ClientHello<'_>,
    ) -> Option<Arc<rustls::sign::CertifiedKey>> {
        if let Some(name) = client_hello.server_name() {
            if name.len() > MAX_SNI_LEN {
                return self.default.clone();
            }
            let lower = name.to_ascii_lowercase();
            if let Some(k) = self.exact.get(&lower) {
                return Some(k.clone());
            }
            // Single-level wildcard: `*.example.com` matches `foo.example.com`
            // only (one label, non-empty, no extra dots in the label).
            if let Some(dot) = lower.find('.') {
                let (label, suffix) = lower.split_at(dot);
                let suffix = &suffix[1..];
                if !label.is_empty() && !label.contains('.') {
                    for (w_suffix, key) in &self.wildcards {
                        if suffix == w_suffix {
                            return Some(key.clone());
                        }
                    }
                }
            }
            self.default.clone()
        } else {
            self.default.clone()
        }
    }
}

/// Validated production TLS identity configuration (Plan 203 Tracks A–C).
///
/// Immutable once built; reload via [`TlsReloadHandle`] (all-or-nothing for
/// new handshakes; established connections keep their session). Exposes only
/// sanitized metadata (identity names, client-auth mode, ALPN); never private
/// keys.
#[derive(Debug, Clone)]
pub struct TlsServerConfig {
    config: Arc<ServerConfig>,
    strict_policy: StrictPolicy,
    identities: Vec<String>,
    has_default: bool,
    client_auth: ClientAuthMode,
    alpn: Vec<Vec<u8>>,
}

impl TlsServerConfig {
    /// Builder for [`TlsServerConfig`].
    pub fn builder() -> TlsServerConfigBuilder {
        TlsServerConfigBuilder::new()
    }

    /// The validated rustls server configuration for new handshakes.
    pub fn server_config(&self) -> &Arc<ServerConfig> {
        &self.config
    }

    /// Clone the inner server configuration (for reload handles / acceptors).
    pub fn into_server_config(&self) -> Arc<ServerConfig> {
        self.config.clone()
    }

    /// Configured SNI identity names (exact and `*.` wildcards, lowercased).
    pub fn identities(&self) -> &[String] {
        &self.identities
    }

    /// Whether a default identity exists for no-SNI/no-match clients.
    pub fn has_default_identity(&self) -> bool {
        self.has_default
    }

    /// Configured client-authentication policy.
    pub fn client_auth(&self) -> ClientAuthMode {
        self.client_auth
    }

    /// Advertised ALPN protocols.
    pub fn alpn_protocols(&self) -> &[Vec<u8>] {
        &self.alpn
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum StrictPolicy {
    #[default]
    None,
    #[cfg(feature = "pqc")]
    Hybrid768,
    #[cfg(feature = "pqc")]
    Category5,
}

/// Builder for [`TlsServerConfig`].
#[derive(Debug, Default)]
pub struct TlsServerConfigBuilder {
    strict_policy: StrictPolicy,
    identities: Vec<(String, Vec<CertificateDer<'static>>, PrivateKeyDer<'static>)>,
    default: Option<(Vec<CertificateDer<'static>>, PrivateKeyDer<'static>)>,
    client_auth: ClientAuthMode,
    roots: Vec<CertificateDer<'static>>,
    crls: Vec<CertificateRevocationListDer<'static>>,
    http2: bool,
    alpn: Option<Vec<Vec<u8>>>,
}

impl TlsServerConfigBuilder {
    /// Create an empty builder (ALPN defaults to crate `http2` feature).
    pub fn new() -> Self {
        Self {
            http2: cfg!(feature = "http2"),
            ..Default::default()
        }
    }

    /// Require TLS 1.3 with hybrid X25519MLKEM768 for each handshake.
    ///
    /// Select this before adding identities so the selected provider validates
    /// them. Existing SNI, client authentication and ALPN settings still apply.
    #[cfg(feature = "pqc")]
    #[must_use]
    pub fn require_hybrid(mut self) -> Self {
        if self.strict_policy == StrictPolicy::None {
            self.strict_policy = StrictPolicy::Hybrid768;
        }
        self
    }

    /// Require TLS 1.3, P384MLKEM1024 and AES-256-GCM/SHA-384.
    ///
    /// This key-establishment profile does not constrain certificate signatures.
    /// Select before adding identities. A later call to
    /// [`Self::require_hybrid`] cannot lower the selected profile.
    #[cfg(feature = "pqc")]
    #[must_use]
    pub fn require_category5(mut self) -> Self {
        self.strict_policy = StrictPolicy::Category5;
        self
    }

    fn selected_provider(&self) -> Arc<rustls::crypto::CryptoProvider> {
        match self.strict_policy {
            StrictPolicy::None => crypto_provider(),
            #[cfg(feature = "pqc")]
            StrictPolicy::Hybrid768 => pqc::require_hybrid_provider(),
            #[cfg(feature = "pqc")]
            StrictPolicy::Category5 => pqc::require_category5_provider(),
        }
    }

    /// Advertise H2 before HTTP/1.1 when `true` (default follows the crate
    /// `http2` feature). Coherent with `RuntimeConfig::http2.enabled`.
    /// Clears any explicit [`Self::alpn_protocols`] override (last call wins).
    pub fn http2(mut self, enabled: bool) -> Self {
        self.http2 = enabled;
        self.alpn = None;
        self
    }

    /// Advertise an explicit ALPN list instead of the HTTP convenience.
    ///
    /// Neutral hook for non-HTTP transports (Plan 222): proxy or custom
    /// transports supply their own protocol identifiers. An empty list
    /// advertises no ALPN. Entries are bounded ([`MAX_ALPN_PROTOCOLS`] ×
    /// [`MAX_ALPN_PROTOCOL_LEN`]); out-of-range input fails here, never at
    /// the first handshake. Overrides [`Self::http2`] (last call wins).
    pub fn alpn_protocols(mut self, protocols: Vec<Vec<u8>>) -> Result<Self, TlsError> {
        validate_alpn(&protocols)?;
        self.alpn = Some(protocols);
        Ok(self)
    }

    /// Add one SNI identity (exact DNS or `*.suffix` wildcard).
    pub fn add_identity(
        mut self,
        name: &str,
        certs: Vec<CertificateDer<'static>>,
        key: PrivateKeyDer<'static>,
    ) -> Result<Self, TlsError> {
        if self.identities.len() >= MAX_TLS_IDENTITIES {
            return Err(TlsError::TooManyIdentities);
        }
        let (is_wildcard, normalized) = normalize_sni_name(name)?;
        let _ = is_wildcard;
        if self.identities.iter().any(|(n, _, _)| n == &normalized) {
            return Err(TlsError::DuplicateIdentity(normalized));
        }
        if certs.is_empty() {
            return Err(TlsError::NoCertificatesFound);
        }
        if certs.len() > MAX_IDENTITY_CHAIN {
            return Err(TlsError::InvalidKey(format!(
                "certificate chain too long (max {MAX_IDENTITY_CHAIN})"
            )));
        }
        validate_key_pair_with_provider(&certs, &key, &self.selected_provider())?;
        self.identities.push((normalized, certs, key));
        Ok(self)
    }

    /// Set the default identity for no-SNI/no-match clients.
    pub fn default_identity(
        mut self,
        certs: Vec<CertificateDer<'static>>,
        key: PrivateKeyDer<'static>,
    ) -> Result<Self, TlsError> {
        if certs.is_empty() {
            return Err(TlsError::NoCertificatesFound);
        }
        if certs.len() > MAX_IDENTITY_CHAIN {
            return Err(TlsError::InvalidKey(format!(
                "certificate chain too long (max {MAX_IDENTITY_CHAIN})"
            )));
        }
        validate_key_pair_with_provider(&certs, &key, &self.selected_provider())?;
        self.default = Some((certs, key));
        Ok(self)
    }

    /// Convenience for a single identity (default-only, SNI-agnostic).
    pub fn single_identity(
        self,
        certs: Vec<CertificateDer<'static>>,
        key: PrivateKeyDer<'static>,
    ) -> Result<Self, TlsError> {
        self.default_identity(certs, key)
    }

    /// Disable client authentication (default).
    pub fn client_auth_disabled(mut self) -> Self {
        self.client_auth = ClientAuthMode::Disabled;
        self.roots.clear();
        self.crls.clear();
        self
    }

    /// Require client certificates verified against `roots`.
    pub fn client_auth_required(
        mut self,
        roots: Vec<CertificateDer<'static>>,
    ) -> Result<Self, TlsError> {
        if roots.is_empty() {
            return Err(TlsError::TrustRootsRequired);
        }
        if roots.len() > MAX_TRUST_ROOTS {
            return Err(TlsError::TooManyTrustRoots);
        }
        self.client_auth = ClientAuthMode::Required;
        self.roots = roots;
        Ok(self)
    }

    /// Offer client authentication; allow unauthenticated clients.
    pub fn client_auth_optional(
        mut self,
        roots: Vec<CertificateDer<'static>>,
    ) -> Result<Self, TlsError> {
        if roots.is_empty() {
            return Err(TlsError::TrustRootsRequired);
        }
        if roots.len() > MAX_TRUST_ROOTS {
            return Err(TlsError::TooManyTrustRoots);
        }
        self.client_auth = ClientAuthMode::Optional;
        self.roots = roots;
        Ok(self)
    }

    /// Attach CRLs to the current client-auth policy (explicit revocation).
    ///
    /// Without CRLs no revocation checking is implied. Bounded and validated
    /// at build time.
    pub fn with_crls(
        mut self,
        crls: Vec<CertificateRevocationListDer<'static>>,
    ) -> Result<Self, TlsError> {
        if crls.len() > MAX_CRLS {
            return Err(TlsError::TooManyCrls);
        }
        self.crls = crls;
        Ok(self)
    }

    /// Build the validated [`TlsServerConfig`].
    ///
    /// Fails before readiness on invalid names, key/cert mismatch, empty
    /// trust, or unparsable CRLs. Never defers obvious pairing errors to the
    /// first hostile connection.
    pub fn build(self) -> Result<TlsServerConfig, TlsError> {
        if self.identities.is_empty() && self.default.is_none() {
            return Err(TlsError::NoIdentities);
        }
        if self.client_auth != ClientAuthMode::Disabled && self.roots.is_empty() {
            return Err(TlsError::TrustRootsRequired);
        }
        let provider = self.selected_provider();
        let mut exact: HashMap<String, Arc<rustls::sign::CertifiedKey>> = HashMap::new();
        let mut wildcards: Vec<(String, Arc<rustls::sign::CertifiedKey>)> = Vec::new();
        let mut identity_names: Vec<String> = Vec::new();
        for (name, certs, key) in self.identities {
            let signing_key = provider
                .key_provider
                .load_private_key(key)
                .map_err(|e| TlsError::InvalidKey(e.to_string()))?;
            let ck = Arc::new(rustls::sign::CertifiedKey::new(certs, signing_key));
            ck.keys_match()
                .map_err(|e| TlsError::InvalidKey(e.to_string()))?;
            if let Some(suffix) = name.strip_prefix("*.") {
                wildcards.push((suffix.to_owned(), ck));
            } else {
                exact.insert(name.clone(), ck);
            }
            identity_names.push(name);
        }
        let default = match self.default {
            Some((certs, key)) => {
                let signing_key = provider
                    .key_provider
                    .load_private_key(key)
                    .map_err(|e| TlsError::InvalidKey(e.to_string()))?;
                let ck = Arc::new(rustls::sign::CertifiedKey::new(certs, signing_key));
                ck.keys_match()
                    .map_err(|e| TlsError::InvalidKey(e.to_string()))?;
                Some(ck)
            }
            None => None,
        };
        let has_default = default.is_some();
        let resolver = Arc::new(SniResolver {
            exact,
            wildcards,
            default,
        });
        let verifier = build_client_verifier_with_provider(
            self.client_auth,
            &self.roots,
            self.crls,
            Arc::clone(&provider),
        )?;
        let builder = ServerConfig::builder_with_provider(provider);
        let builder = if self.strict_policy != StrictPolicy::None {
            builder.with_protocol_versions(&[&rustls::version::TLS13])
        } else {
            builder.with_safe_default_protocol_versions()
        };
        let mut config = builder
            .map_err(|e| TlsError::InvalidCryptoProvider(e.to_string()))?
            .with_client_cert_verifier(verifier)
            .with_cert_resolver(resolver);
        let alpn = self.alpn.unwrap_or_else(|| http_alpn_protocols(self.http2));
        config.alpn_protocols = alpn.clone();
        config.max_early_data_size = 0;
        #[cfg(feature = "pqc")]
        if self.strict_policy != StrictPolicy::None {
            pqc::apply_strict_server_settings(&mut config);
        }
        identity_names.sort();
        Ok(TlsServerConfig {
            config: Arc::new(config),
            strict_policy: self.strict_policy,
            identities: identity_names,
            has_default,
            client_auth: self.client_auth,
            alpn,
        })
    }
}

fn build_client_verifier_with_provider(
    mode: ClientAuthMode,
    roots: &[CertificateDer<'static>],
    crls: Vec<CertificateRevocationListDer<'static>>,
    provider: Arc<rustls::crypto::CryptoProvider>,
) -> Result<Arc<dyn rustls::server::danger::ClientCertVerifier>, TlsError> {
    use rustls::server::WebPkiClientVerifier;
    match mode {
        ClientAuthMode::Disabled => Ok(WebPkiClientVerifier::no_client_auth()),
        ClientAuthMode::Optional | ClientAuthMode::Required => {
            if roots.is_empty() {
                return Err(TlsError::TrustRootsRequired);
            }
            let mut store = rustls::RootCertStore::empty();
            for root in roots {
                store
                    .add(root.clone())
                    .map_err(|e| TlsError::InvalidTrustRoots(e.to_string()))?;
            }
            let builder = WebPkiClientVerifier::builder_with_provider(Arc::new(store), provider);
            let builder = if crls.is_empty() {
                builder
            } else {
                builder.with_crls(crls)
            };
            let builder = match mode {
                ClientAuthMode::Optional => builder.allow_unauthenticated(),
                _ => builder,
            };
            builder
                .build()
                .map_err(|e| TlsError::InvalidTrustRoots(e.to_string()))
        }
    }
}

/// Atomic reload handle for TLS identity/trust state (Plan 203 Track F).
///
/// Immutable validated [`ServerConfig`] snapshots are swapped atomically;
/// new handshakes read the current snapshot while established connections
/// keep their session. Reload is all-or-nothing: build the replacement
/// [`TlsServerConfig`] first (which validates), then
/// [`Self::try_replace_tls_server_config`]. A failed build or update never
/// touches the live snapshot. Operators load PEM and decide when to reload.
#[derive(Clone, Debug)]
pub struct TlsReloadHandle {
    inner: Arc<RwLock<Arc<ServerConfig>>>,
    required_policy: StrictPolicy,
}

impl TlsReloadHandle {
    /// Create a handle around an initial validated configuration.
    pub fn new(initial: Arc<ServerConfig>) -> Self {
        Self {
            inner: Arc::new(RwLock::new(initial)),
            required_policy: StrictPolicy::None,
        }
    }

    /// Create a handle from a validated TLS snapshot.
    ///
    /// A strict hybrid initial snapshot pins that exact policy for later updates.
    pub fn from_tls_server_config(config: &TlsServerConfig) -> Self {
        Self {
            inner: Arc::new(RwLock::new(config.into_server_config())),
            required_policy: config.strict_policy,
        }
    }

    /// Current snapshot for the next handshake (cheap `Arc` clone).
    pub fn current(&self) -> Arc<ServerConfig> {
        self.inner
            .read()
            .map(|g| g.clone())
            .unwrap_or_else(|poisoned| poisoned.into_inner().clone())
    }

    /// Atomically replace the snapshot for new handshakes.
    ///
    /// Existing connections are unaffected. Raw replacements are ignored
    /// on handles pinned to a strict hybrid policy.
    pub fn replace(&self, next: Arc<ServerConfig>) {
        drop(self.try_replace(next));
    }

    /// Replace a raw snapshot, reporting rejection rather than ignoring it.
    /// # Errors
    /// Returns an error if the handle pins strict hybrid policy or the reload
    /// lock is poisoned. Use validated replacement for strict snapshots.
    pub fn try_replace(&self, next: Arc<ServerConfig>) -> Result<(), TlsError> {
        if self.required_policy != StrictPolicy::None {
            return Err(TlsError::InvalidTransportConfig(
                "strict hybrid reload requires a validated snapshot".into(),
            ));
        }
        self.replace_snapshot(next)
    }

    /// Replace a validated configuration, ignoring rejected updates.
    pub fn replace_tls_server_config(&self, next: &TlsServerConfig) {
        drop(self.try_replace_tls_server_config(next));
    }

    /// Replace a validated configuration while preserving any pinned policy.
    ///
    /// # Errors
    ///
    /// Returns an error on a different policy replacement of a strict handle, or
    /// if the reload lock is poisoned.
    pub fn try_replace_tls_server_config(&self, next: &TlsServerConfig) -> Result<(), TlsError> {
        if self.required_policy != StrictPolicy::None && self.required_policy != next.strict_policy
        {
            return Err(TlsError::InvalidTransportConfig(
                if next.strict_policy == StrictPolicy::None {
                    "strict hybrid reload requires a strict hybrid snapshot".into()
                } else {
                    "strict hybrid reload requires the original strict policy".into()
                },
            ));
        }
        self.replace_snapshot(next.into_server_config())
    }

    fn replace_snapshot(&self, next: Arc<ServerConfig>) -> Result<(), TlsError> {
        let mut current = self
            .inner
            .write()
            .map_err(|_| TlsError::InvalidTransportConfig("TLS reload lock is poisoned".into()))?;
        *current = next;
        Ok(())
    }
}

/// HTTP ALPN advertisement for the [`TlsServerConfigBuilder::http2`]
/// convenience: `h2` before `http/1.1` when enabled, else `http/1.1` only.
///
/// Non-HTTP transports must not reuse this helper; they supply their own
/// identifiers via [`TlsServerConfigBuilder::alpn_protocols`] (Plan 222).
pub fn http_alpn_protocols(http2: bool) -> Vec<Vec<u8>> {
    if http2 {
        vec![b"h2".to_vec(), b"http/1.1".to_vec()]
    } else {
        vec![b"http/1.1".to_vec()]
    }
}

#[cfg(test)]
mod tests {
    use super::{http_alpn_protocols, normalize_sni_name, ClientAuthMode, TlsServerConfig};
    use rustls_pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

    #[test]
    fn h2_alpn_is_preferred_only_when_enabled() {
        assert_eq!(
            http_alpn_protocols(true),
            vec![b"h2".to_vec(), b"http/1.1".to_vec()]
        );
        assert_eq!(http_alpn_protocols(false), vec![b"http/1.1".to_vec()]);
    }

    #[test]
    fn sni_names_validate() {
        assert!(normalize_sni_name("example.com").is_ok());
        assert!(normalize_sni_name("LOCALHOST").is_ok());
        assert!(normalize_sni_name("*.example.com").is_ok());
        assert!(normalize_sni_name("").is_err());
        assert!(normalize_sni_name("*").is_err());
        assert!(normalize_sni_name("*.com").is_err());
        assert!(normalize_sni_name("*.example.com.evil.*").is_err());
        assert!(normalize_sni_name("bad_host!").is_err());
        let (wild, norm) = normalize_sni_name("*.Example.COM").unwrap();
        assert!(wild);
        assert_eq!(norm, "*.example.com");
        let (wild, norm) = normalize_sni_name("Example.COM").unwrap();
        assert!(!wild);
        assert_eq!(norm, "example.com");
    }

    /// This test binary links both rustls providers (the `tokio-rustls`
    /// dev-dependency enables `aws-lc-rs`), so the process-default builder
    /// would panic here. Construction must be provider-explicit.
    #[test]
    fn construction_does_not_require_a_process_default_provider() {
        let key_pair = rcgen::KeyPair::generate().expect("key pair");
        let params = rcgen::CertificateParams::new(vec!["provider.test".to_owned()])
            .expect("certificate params");
        let cert = params.self_signed(&key_pair).expect("certificate");
        let cert_der: CertificateDer<'static> = cert.into();
        let key: PrivateKeyDer<'static> = PrivatePkcs8KeyDer::from(key_pair.serialize_der()).into();
        let config = TlsServerConfig::builder()
            .single_identity(vec![cert_der.clone()], key)
            .expect("identity")
            .client_auth_required(vec![cert_der])
            .expect("trust roots")
            .build()
            .expect("provider-explicit build");
        assert_eq!(config.client_auth(), ClientAuthMode::Required);
    }
}
