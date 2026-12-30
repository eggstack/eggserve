//! Restricted no-policy TCP certificate profile. Cryptography and path trust remain
//! with the existing AWS-LC and WebPKI verifier.
use super::{provider, validate_identity, Cnsa2DraftIdentity, Cnsa2DraftTrust};
use crate::{TlsError, MAX_IDENTITY_CHAIN, MAX_IDENTITY_PEM_BYTES};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, DistinguishedName, Error, ServerConfig,
    SignatureScheme,
};
use std::collections::HashSet;
use std::sync::Arc;
use x509_parser::asn1_rs::Any;
use x509_parser::certificate::X509Certificate;
use x509_parser::der_parser::oid;
use x509_parser::error::X509Error;
use x509_parser::extensions::{
    AuthorityKeyIdentifier, BasicConstraints, CRLDistributionPoints, DistributionPointName,
    ExtendedKeyUsage, GeneralName, KeyIdentifier, KeyUsage, ParsedExtension, X509Extension,
};
use x509_parser::prelude::{parse_x509_certificate, parse_x509_crl, FromDer};
use x509_parser::time::ASN1Time;
use x509_parser::x509::AlgorithmIdentifier;

const ML_DSA_87_PUBLIC_BYTES: usize = 2592;
const ML_DSA_87_SIGNATURE_BYTES: usize = 4627;
const MAX_EXTENSIONS: usize = 64;

#[derive(Clone, Copy)]
enum Purpose {
    Either,
    Server,
    Client,
    Ca,
}

type ProfileResult<T> = Result<T, &'static str>;

fn is_mldsa87(algorithm: &AlgorithmIdentifier<'_>) -> bool {
    algorithm.algorithm == oid!(2.16.840 .1 .101 .3 .4 .3 .19) && algorithm.parameters.is_none()
}

fn exact_extension<'a, T: FromDer<'a, X509Error>>(value: &'a [u8]) -> ProfileResult<()> {
    let (rest, _) = T::from_der(value).map_err(|_| "invalid extension encoding")?;
    if !rest.is_empty() {
        return Err("trailing extension bytes");
    }
    Ok(())
}

fn extensions(extensions: &[X509Extension<'_>]) -> ProfileResult<()> {
    if extensions.len() > MAX_EXTENSIONS {
        return Err("too many extensions");
    }
    let mut seen = HashSet::new();
    for extension in extensions {
        if !seen.insert(&extension.oid) {
            return Err("duplicate extension");
        }
        // The generic extension dispatcher discards a typed parser's remainder.
        let (rest, _) = Any::from_der(extension.value).map_err(|_| "invalid extension encoding")?;
        if !rest.is_empty() {
            return Err("trailing extension bytes");
        }
        match extension.parsed_extension() {
            ParsedExtension::SubjectKeyIdentifier(_) => {
                exact_extension::<KeyIdentifier<'_>>(extension.value)?
            }
            ParsedExtension::AuthorityKeyIdentifier(_) => {
                exact_extension::<AuthorityKeyIdentifier<'_>>(extension.value)?
            }
            ParsedExtension::BasicConstraints(_) => {
                exact_extension::<BasicConstraints>(extension.value)?
            }
            ParsedExtension::KeyUsage(_) => exact_extension::<KeyUsage>(extension.value)?,
            ParsedExtension::ExtendedKeyUsage(_) => {
                exact_extension::<ExtendedKeyUsage<'_>>(extension.value)?
            }
            ParsedExtension::CRLDistributionPoints(_) => {
                exact_extension::<CRLDistributionPoints<'_>>(extension.value)?
            }
            ParsedExtension::ParseError { .. } | ParsedExtension::Unparsed => {
                return Err("malformed extension");
            }
            ParsedExtension::CertificatePolicies(_)
            | ParsedExtension::PolicyMappings(_)
            | ParsedExtension::PolicyConstraints(_)
            | ParsedExtension::InhibitAnyPolicy(_) => {
                return Err("certificate policy processing is unsupported");
            }
            ParsedExtension::UnsupportedExtension { .. } if extension.critical => {
                return Err("unsupported critical extension");
            }
            _ => {}
        }
        if matches!(
            extension.oid.to_id_string().as_str(),
            "2.5.29.32" | "2.5.29.33" | "2.5.29.36" | "2.5.29.54"
        ) {
            return Err("certificate policy processing is unsupported");
        }
    }
    Ok(())
}

fn parse_cert(der: &[u8]) -> ProfileResult<X509Certificate<'_>> {
    if der.is_empty() || der.len() > MAX_IDENTITY_PEM_BYTES {
        return Err("certificate exceeds profile bounds");
    }
    let (rest, cert) = parse_x509_certificate(der).map_err(|_| "invalid certificate encoding")?;
    if !rest.is_empty() {
        return Err("trailing certificate bytes");
    }
    Ok(cert)
}

fn check_cert<'a>(
    der: &'a [u8],
    purpose: Purpose,
    provider: &CryptoProvider,
) -> ProfileResult<X509Certificate<'a>> {
    let cert = parse_cert(der)?;
    if cert.version().0 != 2
        || !is_mldsa87(&cert.signature_algorithm)
        || !is_mldsa87(&cert.tbs_certificate.signature)
        || !is_mldsa87(&cert.public_key().algorithm)
        || cert.signature_value.unused_bits != 0
        || cert.signature_value.data.len() != ML_DSA_87_SIGNATURE_BYTES
        || cert.public_key().subject_public_key.unused_bits != 0
        || cert.public_key().subject_public_key.data.len() != ML_DSA_87_PUBLIC_BYTES
    {
        return Err("invalid ML-DSA-87 certificate profile");
    }
    extensions(cert.extensions())?;
    let mut ski = false;
    let mut aki = false;
    let mut has_cdp = false;
    for extension in cert.extensions() {
        if extension.critical
            && !matches!(
                extension.oid.to_id_string().as_str(),
                "2.5.29.15" | "2.5.29.17" | "2.5.29.19" | "2.5.29.30" | "2.5.29.31" | "2.5.29.37"
            )
        {
            return Err("critical extension outside restricted profile");
        }
        match extension.parsed_extension() {
            ParsedExtension::SubjectKeyIdentifier(id) => ski = !id.0.is_empty(),
            ParsedExtension::AuthorityKeyIdentifier(id) => {
                aki = id
                    .key_identifier
                    .as_ref()
                    .is_some_and(|key| !key.0.is_empty());
            }
            ParsedExtension::CRLDistributionPoints(points) => {
                has_cdp = !points.is_empty() && points.iter().all(|point| {
                    point.crl_issuer.is_none()
                        && point.reasons.is_none()
                        && matches!(&point.distribution_point, Some(DistributionPointName::FullName(names))
                            if !names.is_empty() && names.iter().all(|name| matches!(name, GeneralName::URI(uri) if !uri.is_empty())))
                });
            }
            ParsedExtension::KeyUsage(_) if extension.value.len() > 4 => {
                return Err("key usage exceeds allowed bit range");
            }
            _ => {}
        }
    }
    let ku = cert
        .key_usage()
        .map_err(|_| "invalid key usage")?
        .ok_or("missing key usage")?;
    if !ku.critical || !ski {
        return Err("missing critical key usage or subject key identifier");
    }
    let bc = cert
        .basic_constraints()
        .map_err(|_| "invalid basic constraints")?;
    let eku = cert
        .extended_key_usage()
        .map_err(|_| "invalid extended key usage")?;
    let self_issued = cert.subject() == cert.issuer();
    if matches!(purpose, Purpose::Ca) {
        let bc = bc.ok_or("missing CA basic constraints")?;
        if !bc.critical
            || !bc.value.ca
            || (self_issued && bc.value.path_len_constraint.is_some())
            || !ku.value.key_cert_sign()
            || !ku.value.crl_sign()
            || ku.value.flags & !0x63 != 0
            || eku.is_some()
            || (!self_issued && !aki)
        {
            return Err("invalid CA constraints or usage");
        }
        if self_issued {
            check_signature(&cert, &cert, provider)?;
        } else if !has_cdp {
            return Err("missing CA revocation distribution point");
        }
    } else {
        let eku = eku.ok_or("missing extended key usage")?;
        let role_ok = match purpose {
            Purpose::Either => eku.value.server_auth || eku.value.client_auth,
            Purpose::Server => eku.value.server_auth,
            Purpose::Client => eku.value.client_auth,
            Purpose::Ca => false,
        };
        if self_issued
            || !aki
            || !has_cdp
            || !ku.value.digital_signature()
            || ku.value.flags & !0x03 != 0
            || !role_ok
            || eku.value.any
            || eku.value.code_signing
            || eku.value.email_protection
            || eku.value.ocsp_signing
            || eku.value.time_stamping
            || !eku.value.other.is_empty()
            || bc.is_some_and(|ext| ext.value.ca || ext.value.path_len_constraint.is_some())
        {
            return Err("invalid TLS leaf usage or status metadata");
        }
    }
    Ok(cert)
}

fn check_signature(
    cert: &X509Certificate<'_>,
    issuer: &X509Certificate<'_>,
    provider: &CryptoProvider,
) -> ProfileResult<()> {
    if cert.issuer() != issuer.subject() {
        return Err("presented certificate chain is not ordered");
    }
    provider.signature_verification_algorithms.all[0]
        .verify_signature(
            issuer.public_key().subject_public_key.data.as_ref(),
            cert.tbs_certificate.as_ref(),
            cert.signature_value.data.as_ref(),
        )
        .map_err(|_| "certificate signature failed")
}

fn check_chain(
    leaf: &CertificateDer<'_>,
    intermediates: &[CertificateDer<'_>],
    purpose: Purpose,
    provider: &CryptoProvider,
    now: ASN1Time,
) -> ProfileResult<()> {
    if intermediates.len() >= MAX_IDENTITY_CHAIN
        || intermediates
            .iter()
            .try_fold(leaf.as_ref().len(), |n, cert| {
                n.checked_add(cert.as_ref().len())
            })
            .is_none_or(|n| n > MAX_IDENTITY_PEM_BYTES)
    {
        return Err("certificate chain exceeds profile bounds");
    }
    let mut child = check_cert(leaf.as_ref(), purpose, provider)?;
    if !child.validity().is_valid_at(now) {
        return Err("certificate outside validity period");
    }
    for der in intermediates {
        let issuer = check_cert(der.as_ref(), Purpose::Ca, provider)?;
        if !issuer.validity().is_valid_at(now) || child.as_raw() == issuer.as_raw() {
            return Err("invalid or duplicate presented issuer");
        }
        check_signature(&child, &issuer, provider)?;
        child = issuer;
    }
    Ok(())
}

fn check_crl(
    der: &[u8],
    roots: &[CertificateDer<'_>],
    provider: &CryptoProvider,
) -> ProfileResult<i64> {
    let (rest, crl) = parse_x509_crl(der).map_err(|_| "invalid CRL encoding")?;
    if !rest.is_empty()
        || crl.version().is_none_or(|version| version.0 != 1)
        || !is_mldsa87(&crl.signature_algorithm)
        || !is_mldsa87(&crl.tbs_cert_list.signature)
        || crl.signature_value.unused_bits != 0
        || crl.signature_value.data.len() != ML_DSA_87_SIGNATURE_BYTES
    {
        return Err("invalid ML-DSA-87 CRL profile");
    }
    extensions(crl.extensions())?;
    if crl.crl_number().is_none() || !crl.extensions().iter().any(|ext| matches!(ext.parsed_extension(), ParsedExtension::AuthorityKeyIdentifier(id) if id.key_identifier.as_ref().is_some_and(|key| !key.0.is_empty())))
        || crl.extensions().iter().any(|ext| ext.critical || matches!(ext.oid.to_id_string().as_str(), "2.5.29.27" | "2.5.29.28")) {
        return Err("CRL outside direct complete profile");
    }
    for entry in crl.iter_revoked_certificates() {
        extensions(entry.extensions())?;
        if entry
            .extensions()
            .iter()
            .any(|ext| ext.critical || ext.oid.to_id_string() == "2.5.29.29")
        {
            return Err("indirect or critical CRL entry extension");
        }
    }
    if crl
        .next_update()
        .is_none_or(|next| next <= crl.last_update())
    {
        return Err("invalid CRL update interval");
    }
    let mut issuer_known = false;
    let mut valid_signature = false;
    for root in roots {
        let root = parse_cert(root.as_ref())?;
        if crl.issuer() == root.subject() {
            issuer_known = true;
            valid_signature |= provider.signature_verification_algorithms.all[0]
                .verify_signature(
                    root.public_key().subject_public_key.data.as_ref(),
                    crl.tbs_cert_list.as_ref(),
                    crl.signature_value.data.as_ref(),
                )
                .is_ok();
        }
    }
    if issuer_known && !valid_signature {
        return Err("root-issued CRL signature failed");
    }
    Ok(crl.last_update().timestamp())
}

fn verify_error(_: &'static str) -> Error {
    Error::InvalidCertificate(CertificateError::ApplicationVerificationFailure)
}

fn time(now: UnixTime) -> ProfileResult<ASN1Time> {
    let seconds = i64::try_from(now.as_secs()).map_err(|_| "invalid verification time")?;
    ASN1Time::from_timestamp(seconds).map_err(|_| "invalid verification time")
}

#[derive(Debug)]
struct ProfileVerifier<V: ?Sized> {
    inner: Arc<V>,
    provider: Arc<CryptoProvider>,
    root_not_before: i64,
    root_not_after: i64,
    crl_not_before: i64,
}

impl<V: ?Sized> ProfileVerifier<V> {
    fn check(
        &self,
        leaf: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
        purpose: Purpose,
    ) -> Result<(), Error> {
        let now = time(now).map_err(verify_error)?;
        if now.timestamp() < self.root_not_before || now.timestamp() > self.root_not_after {
            return Err(verify_error(
                "configured trust root outside validity period",
            ));
        }
        if now.timestamp() < self.crl_not_before {
            return Err(verify_error("CRL not yet valid"));
        }
        check_chain(leaf, intermediates, purpose, &self.provider, now).map_err(verify_error)
    }
}

impl ServerCertVerifier for ProfileVerifier<rustls::client::WebPkiServerVerifier> {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        self.check(end_entity, intermediates, now, Purpose::Server)?;
        self.inner
            .verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now)
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Err(verify_error("TLS 1.2 unavailable in this profile"))
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }

    fn root_hint_subjects(&self) -> Option<&[DistinguishedName]> {
        self.inner.root_hint_subjects()
    }
}

impl ClientCertVerifier for ProfileVerifier<dyn ClientCertVerifier> {
    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Result<ClientCertVerified, Error> {
        self.check(end_entity, intermediates, now, Purpose::Client)?;
        self.inner
            .verify_client_cert(end_entity, intermediates, now)
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Err(verify_error("TLS 1.2 unavailable in this profile"))
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }

    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        self.inner.root_hint_subjects()
    }

    fn offer_client_auth(&self) -> bool {
        self.inner.offer_client_auth()
    }

    fn client_auth_mandatory(&self) -> bool {
        self.inner.client_auth_mandatory()
    }
}

/// A bounded, no-policy ML-DSA-87 TLS identity for the restricted PKIX draft subset.
pub struct Cnsa2PkixIdentity(Cnsa2DraftIdentity);

impl Cnsa2PkixIdentity {
    /// Parse and inspect the identity; the peer still authenticates its trust path.
    ///
    /// # Errors
    /// Refuses malformed or non-profile certificate and key material.
    pub fn from_pem(cert_pem: &[u8], key_pem: &[u8]) -> Result<Self, TlsError> {
        let identity = Cnsa2DraftIdentity::from_pem(cert_pem, key_pem)?;
        let provider = provider()?;
        check_chain(
            &identity.certs[0],
            &identity.certs[1..],
            Purpose::Either,
            &provider,
            ASN1Time::now(),
        )
        .map_err(|e| TlsError::InvalidKey(e.into()))?;
        Ok(Self(identity))
    }
}

/// Explicit bounded self-signed root trust and CRL material for the restricted profile.
pub struct Cnsa2PkixTrust {
    trust: Cnsa2DraftTrust,
    root_not_before: i64,
    root_not_after: i64,
    crl_not_before: i64,
}

impl Cnsa2PkixTrust {
    /// Checks every supplied root and CRL's structure, root self-signatures, and
    /// any CRL issued by a supplied root. WebPKI verifies path-specific CRLs at use.
    ///
    /// # Errors
    /// Refuses malformed or non-profile roots and CRLs.
    pub fn from_pem(roots_pem: &[u8], crls_pem: &[u8]) -> Result<Self, TlsError> {
        let provider = provider()?;
        let roots = crate::parse_trust_roots_pem(roots_pem)?;
        let mut root_not_before = i64::MIN;
        let mut root_not_after = i64::MAX;
        for der in &roots {
            let root = check_cert(der.as_ref(), Purpose::Ca, &provider)
                .map_err(|e| TlsError::InvalidTrustRoots(e.into()))?;
            if root.issuer() != root.subject() || !root.validity().is_valid() {
                return Err(TlsError::InvalidTrustRoots(
                    "expected current self-signed CA".into(),
                ));
            }
            root_not_before = root_not_before.max(root.validity().not_before.timestamp());
            root_not_after = root_not_after.min(root.validity().not_after.timestamp());
        }
        let trust = Cnsa2DraftTrust::from_pem(roots_pem, crls_pem)?;
        let mut crl_not_before = i64::MIN;
        for der in &trust.crls {
            let this_update = check_crl(der.as_ref(), &roots, &provider)
                .map_err(|e| TlsError::InvalidCrl(e.into()))?;
            crl_not_before = crl_not_before.max(this_update);
        }
        Ok(Self {
            trust,
            root_not_before,
            root_not_after,
            crl_not_before,
        })
    }

    fn verifier<V: ?Sized>(
        &self,
        inner: Arc<V>,
        provider: Arc<CryptoProvider>,
    ) -> ProfileVerifier<V> {
        ProfileVerifier {
            inner,
            provider,
            root_not_before: self.root_not_before,
            root_not_after: self.root_not_after,
            crl_not_before: self.crl_not_before,
        }
    }
}

/// TCP TLS client restricted to draft algorithms plus the no-policy PKIX subset.
pub struct Cnsa2PkixTcpClientConfig(Arc<ClientConfig>);

impl Cnsa2PkixTcpClientConfig {
    /// Builds a client with mandatory restricted certificate inspection and WebPKI.
    ///
    /// # Errors
    /// Invalid trust, client identity, or ALPN is rejected.
    pub fn new(
        trust: &Cnsa2PkixTrust,
        identity: Option<&Cnsa2PkixIdentity>,
        alpn: Vec<Vec<u8>>,
    ) -> Result<Self, TlsError> {
        crate::validate_alpn(&alpn)?;
        let provider = provider()?;
        let verifier = rustls::client::WebPkiServerVerifier::builder_with_provider(
            Arc::clone(&trust.trust.roots),
            Arc::clone(&provider),
        )
        .with_crls(trust.trust.crls.clone())
        .enforce_revocation_expiration()
        .build()
        .map_err(|e| TlsError::InvalidCrl(e.to_string()))?;
        let verifier = Arc::new(trust.verifier(verifier, Arc::clone(&provider)));
        let builder = ClientConfig::builder_with_provider(Arc::clone(&provider))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|e| TlsError::InvalidCryptoProvider(e.to_string()))?
            .dangerous()
            .with_custom_certificate_verifier(verifier);
        let mut config = if let Some(identity) = identity {
            let identity = &identity.0;
            check_chain(
                &identity.certs[0],
                &identity.certs[1..],
                Purpose::Client,
                &provider,
                ASN1Time::now(),
            )
            .map_err(|e| TlsError::InvalidKey(e.into()))?;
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

    /// Borrows the immutable validated configuration for caller-owned TCP TLS.
    #[must_use]
    pub fn client_config(&self) -> &Arc<ClientConfig> {
        &self.0
    }
}

/// TCP TLS server restricted to draft algorithms plus the no-policy PKIX subset.
pub struct Cnsa2PkixTcpServerConfig(Arc<ServerConfig>);

impl Cnsa2PkixTcpServerConfig {
    /// Builds a server; supplied client trust requires a valid client certificate.
    ///
    /// # Errors
    /// Invalid identity, trust or ALPN is rejected.
    pub fn new(
        identity: &Cnsa2PkixIdentity,
        client_trust: Option<&Cnsa2PkixTrust>,
        alpn: Vec<Vec<u8>>,
    ) -> Result<Self, TlsError> {
        crate::validate_alpn(&alpn)?;
        let provider = provider()?;
        let identity = &identity.0;
        check_chain(
            &identity.certs[0],
            &identity.certs[1..],
            Purpose::Server,
            &provider,
            ASN1Time::now(),
        )
        .map_err(|e| TlsError::InvalidKey(e.into()))?;
        validate_identity(&identity.certs, &identity.key, &provider)?;
        let verifier: Arc<dyn ClientCertVerifier> = if let Some(trust) = client_trust {
            let inner = rustls::server::WebPkiClientVerifier::builder_with_provider(
                Arc::clone(&trust.trust.roots),
                Arc::clone(&provider),
            )
            .with_crls(trust.trust.crls.clone())
            .enforce_revocation_expiration()
            .build()
            .map_err(|e| TlsError::InvalidCrl(e.to_string()))?;
            Arc::new(trust.verifier(inner, Arc::clone(&provider)))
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

    /// Borrows the immutable validated configuration for caller-owned TCP TLS.
    #[must_use]
    pub fn server_config(&self) -> &Arc<ServerConfig> {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn algorithm_identifier_requires_exact_oid_and_absent_parameters() {
        let (rest, null) = Any::from_der(&[0x05, 0x00]).unwrap();
        assert!(rest.is_empty());
        assert!(is_mldsa87(&AlgorithmIdentifier::new(
            oid!(2.16.840 .1 .101 .3 .4 .3 .19),
            None,
        )));
        assert!(!is_mldsa87(&AlgorithmIdentifier::new(
            oid!(2.16.840 .1 .101 .3 .4 .3 .19),
            Some(null),
        )));
        assert!(!is_mldsa87(&AlgorithmIdentifier::new(
            oid!(2.16.840 .1 .101 .3 .4 .3 .18),
            None,
        )));
    }

    #[test]
    fn extension_profile_rejects_duplicate_and_trailing_values() {
        let value = [0x04, 0x01, 0x01];
        let ski = X509Extension::new(
            oid!(2.5.29 .14),
            false,
            &value,
            ParsedExtension::SubjectKeyIdentifier(KeyIdentifier(&[1])),
        );
        assert!(extensions(std::slice::from_ref(&ski)).is_ok());
        assert_eq!(extensions(&[ski.clone(), ski]), Err("duplicate extension"));
        let malformed = X509Extension::new(
            oid!(2.5.29 .14),
            false,
            &[0x04, 0x01, 0x01, 0x00],
            ParsedExtension::SubjectKeyIdentifier(KeyIdentifier(&[1])),
        );
        assert_eq!(extensions(&[malformed]), Err("trailing extension bytes"));
    }
}
