# eggnet-sign

A transport-neutral Rust signature foundation for application artifacts,
records and messages. Uses AWS-LC through the pinned stable
`aws-lc-rs 1.19.0` interface; it does not implement cryptographic primitives or
change TLS, QUIC, SSH or any existing EggServe product graph. The initial package candidate is version 0.1.0. It is not a certificate, PKI,
FIPS 140 or CNSA release.

## Usage

After the initial package is published to crates.io:

```toml
[dependencies]
eggnet-sign = "0.1.0"
```

For development with the source workspace available:

```toml
[dependencies]
eggnet-sign = { path = "../eggserve/crates/eggnet-sign" }
```

```rust
use eggnet_sign::{Algorithm, Context, SigningKey, VerificationPolicy};

fn sign_and_check() -> Result<(), eggnet_sign::Error> {
    let key = SigningKey::generate(Algorithm::MlDsa65)?;
    let context = Context::new("example/artifact", 1)?;
    let signature = key.sign(&context, b"artifact bytes")?;
    key.public_key()?.verify(
        VerificationPolicy::RequireMlDsa65,
        &context,
        b"artifact bytes",
        &signature,
    )
}
```

Choose ML-DSA-65 (category 3) or ML-DSA-87 (category 5) according to the
application's external security requirements. The verification policy is
explicit; it never infers a weaker algorithm from the presented signature.
Ed25519 verification is available only for existing **framed** records under
the explicit `LegacyEd25519Migration` policy; no Ed25519 signing or arbitrary
legacy raw verification is exposed. Existing protocol-native Ed25519 formats
require their own migration adapter.

The raw public keys and signatures are length checked before allocation.
For ML-DSA-65 the raw key/signature sizes are 1952/3309 bytes; ML-DSA-87 uses
2592/4627 bytes. The expanded FIPS 204 private keys are 4032/4896 bytes;
this API uses opaque provider-owned signing keys and supports importing a
32-byte seed only. The caller owns secure seed generation (when importing),
storage and destruction; there is no secret export or storage layer.
Never reuse a test seed in production.

## Signature format

The message is signed using pure FIPS 204 ML-DSA with empty provider context.
Application domain separation is an explicit byte frame, not a claim to
support the FIPS 204 nonempty context parameter:

| Field | Encoding |
| --- | --- |
| Magic | ASCII `eggnet-sign` and NUL |
| Frame schema | one byte, 1 |
| Algorithm tag | one byte: 1 ML-DSA-65; 2 ML-DSA-87; 3 legacy Ed25519 |
| Application version | nonzero unsigned 32-bit big-endian |
| Domain length | unsigned 16-bit big-endian |
| Domain | 1–128 ASCII characters (alphanumeric, period, hyphen, underscore, slash) |
| Message length | unsigned 64-bit big-endian |
| Message | 0–1 MiB of exact bytes |

The application must assign a unique domain and version, canonicalize the
record itself, and obtain the verification key from a trusted source.
This framing is not an interchangeable standard external protocol.
TLS certificates, code signing formats, key discovery, revocation, trust
chains, hybrid/dual signatures and hardware-backed keys are separate work.

## Qualification

`cargo +1.89 test --locked -p eggnet-sign` uses independent NIST ACVP
vectors plus domain, version, algorithm, size, tamper and legacy-policy
tests. The same checks run on Linux, macOS and Windows. Independent public-API tests
verify the documented frame in both provider directions and reject unframed
legacy signatures. The package includes their sources and all six public
NIST fixtures.
See [vector provenance](vectors/README.md) and [NIST FIPS 204](https://csrc.nist.gov/pubs/fips/204/final).
The provider's non-FIPS build and these sample-vector checks do not establish
a validation certificate or complete ACVP conformance. The AWS-LC C build
requires the provider’s platform build prerequisites; the Rust MSRV is 1.89.
