use super::*;
use aws_lc_rs::signature::Ed25519KeyPair;

fn hex(line: &str) -> Vec<u8> {
    assert_eq!(line.len() % 2, 0);
    (0..line.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
        .collect()
}

fn keygen(algorithm: Algorithm, fixture: &str) {
    let mut lines = fixture.lines();
    let seed: [u8; 32] = hex(lines.next().unwrap()).try_into().unwrap();
    let expected = hex(lines.next().unwrap());
    assert!(lines.next().is_none());
    let key = SigningKey::from_seed(algorithm, &seed).unwrap();
    assert_eq!(key.public_key().unwrap().as_bytes(), expected);
}

fn raw_signature(algorithm: Algorithm, fixture: &str, expected: bool) {
    let mut lines = fixture.lines();
    let key = PublicKey::from_bytes(algorithm, &hex(lines.next().unwrap())).unwrap();
    let message = hex(lines.next().unwrap());
    let signature = Signature::from_bytes(algorithm, &hex(lines.next().unwrap())).unwrap();
    assert!(lines.next().is_none());
    assert_eq!(
        key.verify_raw(&message, signature.as_bytes()).is_ok(),
        expected
    );
}

#[test]
fn nist_keygen_public_keys() {
    keygen(Algorithm::MlDsa65, include_str!("../vectors/keygen-65.hex"));
    keygen(Algorithm::MlDsa87, include_str!("../vectors/keygen-87.hex"));
}

#[test]
fn nist_external_pure_signature_verification() {
    for (algorithm, positive, negative) in [
        (
            Algorithm::MlDsa65,
            include_str!("../vectors/accept-65.hex"),
            include_str!("../vectors/reject-65.hex"),
        ),
        (
            Algorithm::MlDsa87,
            include_str!("../vectors/accept-87.hex"),
            include_str!("../vectors/reject-87.hex"),
        ),
    ] {
        raw_signature(algorithm, positive, true);
        raw_signature(algorithm, negative, false);
    }
}

#[test]
fn domain_version_and_algorithm_policy_are_bound() {
    let context = Context::new("example/artifact", 1).unwrap();
    let other_domain = Context::new("example/review", 1).unwrap();
    let other_version = Context::new("example/artifact", 2).unwrap();
    for (algorithm, policy, other_policy) in [
        (
            Algorithm::MlDsa65,
            VerificationPolicy::RequireMlDsa65,
            VerificationPolicy::RequireMlDsa87,
        ),
        (
            Algorithm::MlDsa87,
            VerificationPolicy::RequireMlDsa87,
            VerificationPolicy::RequireMlDsa65,
        ),
    ] {
        let signing = SigningKey::generate(algorithm).unwrap();
        let public = signing.public_key().unwrap();
        let signature = signing.sign(&context, b"payload").unwrap();
        assert_eq!(public.algorithm(), algorithm);
        assert_eq!(signature.algorithm(), algorithm);
        assert_eq!(public.as_bytes().len(), algorithm.public_key_bytes());
        assert_eq!(signature.as_bytes().len(), algorithm.signature_bytes());
        assert!(public
            .verify(policy, &context, b"payload", &signature)
            .is_ok());
        for bad in [&other_domain, &other_version] {
            assert_eq!(
                public.verify(policy, bad, b"payload", &signature),
                Err(Error::InvalidSignature)
            );
        }
        assert_eq!(
            public.verify(other_policy, &context, b"payload", &signature),
            Err(Error::AlgorithmPolicy)
        );
        assert_eq!(
            public.verify(policy, &context, b"tampered", &signature),
            Err(Error::InvalidSignature)
        );
        let mut changed = signature.as_bytes().to_vec();
        changed[0] ^= 1;
        let altered = Signature::from_bytes(algorithm, &changed).unwrap();
        assert_eq!(
            public.verify(policy, &context, b"payload", &altered),
            Err(Error::InvalidSignature)
        );
        let other_key = SigningKey::generate(algorithm)
            .unwrap()
            .public_key()
            .unwrap();
        assert_eq!(
            other_key.verify(policy, &context, b"payload", &signature),
            Err(Error::InvalidSignature)
        );
        assert!(!format!("{signing:?}").contains("raw"));
    }
}

#[test]
fn preflight_bounds_and_no_classical_signing() {
    for algorithm in [Algorithm::MlDsa65, Algorithm::MlDsa87, Algorithm::Ed25519] {
        for len in [
            algorithm.public_key_bytes() - 1,
            algorithm.public_key_bytes() + 1,
        ] {
            assert_eq!(
                PublicKey::from_bytes(algorithm, &vec![0; len]).unwrap_err(),
                Error::KeyLength
            );
        }
        for len in [
            algorithm.signature_bytes() - 1,
            algorithm.signature_bytes() + 1,
        ] {
            assert_eq!(
                Signature::from_bytes(algorithm, &vec![0; len]).unwrap_err(),
                Error::SignatureLength
            );
        }
    }
    assert_eq!(
        SigningKey::generate(Algorithm::Ed25519).unwrap_err(),
        Error::AlgorithmPolicy
    );
    assert_eq!(
        SigningKey::from_seed(Algorithm::Ed25519, &[1; 32]).unwrap_err(),
        Error::AlgorithmPolicy
    );
    for domain in ["", "bad domain", "x\0y", "nonascii-\u{00e9}"] {
        assert_eq!(Context::new(domain, 1).unwrap_err(), Error::Context);
    }
    assert_eq!(Context::new("domain", 0).unwrap_err(), Error::Context);
    assert_eq!(
        Context::new(&"x".repeat(MAX_DOMAIN_BYTES + 1), 1).unwrap_err(),
        Error::Context
    );
    let context = Context::new("domain", 1).unwrap();
    let key = SigningKey::generate(Algorithm::MlDsa65).unwrap();
    assert_eq!(
        key.sign(&context, &vec![0; MAX_MESSAGE_BYTES + 1])
            .unwrap_err(),
        Error::MessageTooLarge
    );
    let maximum = vec![0; MAX_MESSAGE_BYTES];
    let signature = key.sign(&context, &maximum).unwrap();
    assert!(key
        .public_key()
        .unwrap()
        .verify(
            VerificationPolicy::RequireMlDsa65,
            &context,
            &maximum,
            &signature,
        )
        .is_ok());
}

#[test]
fn legacy_requires_explicit_migration_policy() {
    let context = Context::new("example/historical", 1).unwrap();
    let legacy = Ed25519KeyPair::from_seed_unchecked(&[42; 32]).unwrap();
    let key = PublicKey::from_bytes(Algorithm::Ed25519, legacy.public_key().as_ref()).unwrap();
    let frame = context.frame(Algorithm::Ed25519, b"historical").unwrap();
    let signature =
        Signature::from_bytes(Algorithm::Ed25519, legacy.sign(&frame).as_ref()).unwrap();
    assert!(key
        .verify(
            VerificationPolicy::LegacyEd25519Migration,
            &context,
            b"historical",
            &signature
        )
        .is_ok());
    for policy in [
        VerificationPolicy::RequireMlDsa65,
        VerificationPolicy::RequireMlDsa87,
    ] {
        assert_eq!(
            key.verify(policy, &context, b"historical", &signature),
            Err(Error::AlgorithmPolicy)
        );
    }
    let modern = SigningKey::generate(Algorithm::MlDsa65)
        .unwrap()
        .public_key()
        .unwrap();
    assert_eq!(
        modern.verify(
            VerificationPolicy::LegacyEd25519Migration,
            &context,
            b"historical",
            &signature
        ),
        Err(Error::AlgorithmPolicy)
    );
}

#[test]
fn frame_format_is_fixed_and_injective_for_boundaries() {
    let ctx = Context::new("a/b", 7).unwrap();
    let frame = ctx.frame(Algorithm::MlDsa65, b"xy").unwrap();
    assert_eq!(
        frame,
        b"eggnet-sign\0\x01\x01\0\0\0\x07\0\x03a/b\0\0\0\0\0\0\0\x02xy"
    );
    assert_ne!(
        frame,
        Context::new("a", 7)
            .unwrap()
            .frame(Algorithm::MlDsa65, b"/bxy")
            .unwrap()
    );
    assert_ne!(frame, ctx.frame(Algorithm::MlDsa87, b"xy").unwrap());
}
