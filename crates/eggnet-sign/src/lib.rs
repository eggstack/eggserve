//! Transport-neutral, domain-bound signature policy for application objects.

use aws_lc_rs::signature::{
    KeyPair, PqdsaKeyPair, PqdsaSigningAlgorithm, UnparsedPublicKey, VerificationAlgorithm,
    ED25519, ML_DSA_65, ML_DSA_65_SIGNING, ML_DSA_87, ML_DSA_87_SIGNING,
};
use std::fmt;

/// Maximum application message length before framing.
pub const MAX_MESSAGE_BYTES: usize = 1024 * 1024;
/// Maximum nonempty ASCII domain length.
pub const MAX_DOMAIN_BYTES: usize = 128;

/// Supported raw signature algorithms.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Algorithm {
    /// FIPS 204 category 3.
    MlDsa65,
    /// FIPS 204 category 5.
    MlDsa87,
    /// Historical verification only.
    Ed25519,
}

impl Algorithm {
    /// Exact raw public key size.
    pub const fn public_key_bytes(self) -> usize {
        match self {
            Self::MlDsa65 => 1952,
            Self::MlDsa87 => 2592,
            Self::Ed25519 => 32,
        }
    }

    /// Exact raw signature size.
    pub const fn signature_bytes(self) -> usize {
        match self {
            Self::MlDsa65 => 3309,
            Self::MlDsa87 => 4627,
            Self::Ed25519 => 64,
        }
    }

    fn tag(self) -> u8 {
        match self {
            Self::MlDsa65 => 1,
            Self::MlDsa87 => 2,
            Self::Ed25519 => 3,
        }
    }

    fn signing(self) -> Result<&'static PqdsaSigningAlgorithm, Error> {
        match self {
            Self::MlDsa65 => Ok(&ML_DSA_65_SIGNING),
            Self::MlDsa87 => Ok(&ML_DSA_87_SIGNING),
            Self::Ed25519 => Err(Error::AlgorithmPolicy),
        }
    }

    fn verification(self) -> &'static dyn VerificationAlgorithm {
        match self {
            Self::MlDsa65 => &ML_DSA_65,
            Self::MlDsa87 => &ML_DSA_87,
            Self::Ed25519 => &ED25519,
        }
    }
}

/// Exact caller-selected verification policy; there is no default or fallback.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VerificationPolicy {
    /// Require ML-DSA-65 only.
    RequireMlDsa65,
    /// Require ML-DSA-87 only.
    RequireMlDsa87,
    /// Verify an existing Ed25519 domain-framed signature during migration only.
    LegacyEd25519Migration,
}

impl VerificationPolicy {
    fn algorithm(self) -> Algorithm {
        match self {
            Self::RequireMlDsa65 => Algorithm::MlDsa65,
            Self::RequireMlDsa87 => Algorithm::MlDsa87,
            Self::LegacyEd25519Migration => Algorithm::Ed25519,
        }
    }
}

/// Nonsecret, stable error categories.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Key bytes have the wrong size.
    KeyLength,
    /// Signature bytes have the wrong size.
    SignatureLength,
    /// An algorithm differs from the explicit policy.
    AlgorithmPolicy,
    /// The domain or version is invalid.
    Context,
    /// Message exceeds the supported bound.
    MessageTooLarge,
    /// The provider rejected key generation, import or signing.
    Provider,
    /// Signature verification failed.
    InvalidSignature,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::KeyLength => "incorrect public key length",
            Self::SignatureLength => "incorrect signature length",
            Self::AlgorithmPolicy => "signature algorithm is not allowed",
            Self::Context => "invalid signature context",
            Self::MessageTooLarge => "signature message exceeds limit",
            Self::Provider => "signature provider operation failed",
            Self::InvalidSignature => "invalid signature",
        })
    }
}

impl std::error::Error for Error {}

/// Caller-owned application domain and nonzero protocol version.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Context {
    domain: String,
    version: u32,
}

impl Context {
    /// Construct a bounded ASCII application context.
    pub fn new(domain: &str, version: u32) -> Result<Self, Error> {
        if domain.is_empty()
            || domain.len() > MAX_DOMAIN_BYTES
            || version == 0
            || !domain
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'/'))
        {
            return Err(Error::Context);
        }
        Ok(Self {
            domain: domain.to_owned(),
            version,
        })
    }

    fn frame(&self, algorithm: Algorithm, message: &[u8]) -> Result<Vec<u8>, Error> {
        if message.len() > MAX_MESSAGE_BYTES {
            return Err(Error::MessageTooLarge);
        }
        let mut frame = Vec::with_capacity(32 + self.domain.len() + message.len());
        frame.extend_from_slice(b"eggnet-sign\0");
        frame.push(1);
        frame.push(algorithm.tag());
        frame.extend_from_slice(&self.version.to_be_bytes());
        frame.extend_from_slice(&(self.domain.len() as u16).to_be_bytes());
        frame.extend_from_slice(self.domain.as_bytes());
        frame.extend_from_slice(&(message.len() as u64).to_be_bytes());
        frame.extend_from_slice(message);
        Ok(frame)
    }
}

/// Length-checked algorithm-tagged raw verification key.
#[derive(Clone, Eq, PartialEq)]
pub struct PublicKey {
    algorithm: Algorithm,
    raw: Box<[u8]>,
}

impl PublicKey {
    /// Import a raw public key of the specified algorithm.
    pub fn from_bytes(algorithm: Algorithm, raw: &[u8]) -> Result<Self, Error> {
        if raw.len() != algorithm.public_key_bytes() {
            return Err(Error::KeyLength);
        }
        Ok(Self {
            algorithm,
            raw: raw.into(),
        })
    }

    /// Declared key algorithm.
    pub fn algorithm(&self) -> Algorithm {
        self.algorithm
    }

    /// Borrow the exact raw key bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.raw
    }

    /// Verify the framed message under an exact policy, with no fallback.
    pub fn verify(
        &self,
        policy: VerificationPolicy,
        context: &Context,
        message: &[u8],
        signature: &Signature,
    ) -> Result<(), Error> {
        if self.algorithm != policy.algorithm() || signature.algorithm != self.algorithm {
            return Err(Error::AlgorithmPolicy);
        }
        let frame = context.frame(self.algorithm, message)?;
        self.verify_raw(&frame, signature.as_bytes())
    }

    fn verify_raw(&self, message: &[u8], signature: &[u8]) -> Result<(), Error> {
        UnparsedPublicKey::new(self.algorithm.verification(), self.as_bytes())
            .verify(message, signature)
            .map_err(|_| Error::InvalidSignature)
    }
}

impl fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PublicKey")
            .field("algorithm", &self.algorithm)
            .finish_non_exhaustive()
    }
}

/// Length-checked algorithm-tagged signature.
#[derive(Clone, Eq, PartialEq)]
pub struct Signature {
    algorithm: Algorithm,
    raw: Box<[u8]>,
}

impl Signature {
    /// Import a raw signature with the specified algorithm.
    pub fn from_bytes(algorithm: Algorithm, raw: &[u8]) -> Result<Self, Error> {
        if raw.len() != algorithm.signature_bytes() {
            return Err(Error::SignatureLength);
        }
        Ok(Self {
            algorithm,
            raw: raw.into(),
        })
    }

    /// Declared signature algorithm.
    pub fn algorithm(&self) -> Algorithm {
        self.algorithm
    }

    /// Borrow the raw signature bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.raw
    }
}

impl fmt::Debug for Signature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Signature")
            .field("algorithm", &self.algorithm)
            .finish_non_exhaustive()
    }
}

/// Opaque provider-owned ML-DSA signing key; no classical signing API.
pub struct SigningKey {
    algorithm: Algorithm,
    key: PqdsaKeyPair,
}

impl SigningKey {
    /// Generate a fresh ML-DSA key with the provider's randomness.
    pub fn generate(algorithm: Algorithm) -> Result<Self, Error> {
        let key = PqdsaKeyPair::generate(algorithm.signing()?).map_err(|_| Error::Provider)?;
        Ok(Self { algorithm, key })
    }

    /// Import a caller-protected 32-byte ML-DSA seed.
    ///
    /// The caller owns the seed's origin, storage and destruction.
    pub fn from_seed(algorithm: Algorithm, seed: &[u8; 32]) -> Result<Self, Error> {
        let key =
            PqdsaKeyPair::from_seed(algorithm.signing()?, seed).map_err(|_| Error::Provider)?;
        Ok(Self { algorithm, key })
    }

    /// Export the associated raw public key.
    pub fn public_key(&self) -> Result<PublicKey, Error> {
        PublicKey::from_bytes(self.algorithm, self.key.public_key().as_ref())
    }

    /// Sign a domain- and version-bound application message.
    pub fn sign(&self, context: &Context, message: &[u8]) -> Result<Signature, Error> {
        let frame = context.frame(self.algorithm, message)?;
        let mut raw = vec![0; self.algorithm.signature_bytes()];
        let written = self
            .key
            .sign(&frame, &mut raw)
            .map_err(|_| Error::Provider)?;
        if written != raw.len() {
            return Err(Error::Provider);
        }
        Signature::from_bytes(self.algorithm, &raw)
    }
}

impl fmt::Debug for SigningKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SigningKey")
            .field("algorithm", &self.algorithm)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
