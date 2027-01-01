//! External consumers share the documented frame, not private implementation helpers.

use aws_lc_rs::signature::{
    Ed25519KeyPair, KeyPair, PqdsaKeyPair, UnparsedPublicKey, ML_DSA_65, ML_DSA_65_SIGNING,
    ML_DSA_87, ML_DSA_87_SIGNING,
};
use eggnet_sign::{
    Algorithm, Context, Error, PublicKey, Signature, SigningKey, VerificationPolicy,
};

const MESSAGE: &[u8] = b"artifact bytes";
const DOMAIN: &str = "example/artifact";
const FRAME_65: &[u8] =
    b"eggnet-sign\0\x01\x01\0\0\0\x07\0\x10example/artifact\0\0\0\0\0\0\0\x0eartifact bytes";
const FRAME_87: &[u8] =
    b"eggnet-sign\0\x01\x02\0\0\0\x07\0\x10example/artifact\0\0\0\0\0\0\0\x0eartifact bytes";

#[test]
fn documented_frame_interoperates_in_both_provider_directions() {
    let context = Context::new(DOMAIN, 7).unwrap();

    // Independent literal frames are not assembled by the crate under test.
    for (algorithm, policy, signing_algorithm, verification_algorithm, frame) in [
        (
            Algorithm::MlDsa65,
            VerificationPolicy::RequireMlDsa65,
            &ML_DSA_65_SIGNING,
            &ML_DSA_65,
            FRAME_65,
        ),
        (
            Algorithm::MlDsa87,
            VerificationPolicy::RequireMlDsa87,
            &ML_DSA_87_SIGNING,
            &ML_DSA_87,
            FRAME_87,
        ),
    ] {
        let signing = SigningKey::generate(algorithm).unwrap();
        let public = signing.public_key().unwrap();
        let signature = signing.sign(&context, MESSAGE).unwrap();
        let independent = UnparsedPublicKey::new(verification_algorithm, public.as_bytes());
        independent.verify(frame, signature.as_bytes()).unwrap();
        assert!(independent.verify(MESSAGE, signature.as_bytes()).is_err());

        let peer = PqdsaKeyPair::generate(signing_algorithm).unwrap();
        let peer_public = PublicKey::from_bytes(algorithm, peer.public_key().as_ref()).unwrap();
        let mut peer_signature = vec![0; algorithm.signature_bytes()];
        let written = peer.sign(frame, &mut peer_signature).unwrap();
        assert_eq!(written, peer_signature.len());
        let received = Signature::from_bytes(algorithm, &peer_signature).unwrap();
        peer_public
            .verify(policy, &context, MESSAGE, &received)
            .unwrap();

        let wrong_version = Context::new(DOMAIN, 8).unwrap();
        assert_eq!(
            peer_public.verify(policy, &wrong_version, MESSAGE, &received),
            Err(Error::InvalidSignature)
        );
    }
}

#[test]
fn legacy_policy_does_not_enable_protocol_native_raw_verification() {
    let peer = Ed25519KeyPair::from_seed_unchecked(&[42; 32]).unwrap();
    let key = PublicKey::from_bytes(Algorithm::Ed25519, peer.public_key().as_ref()).unwrap();
    let raw = Signature::from_bytes(Algorithm::Ed25519, peer.sign(MESSAGE).as_ref()).unwrap();
    let ctx = Context::new(DOMAIN, 7).unwrap();
    assert_eq!(
        key.verify(
            VerificationPolicy::LegacyEd25519Migration,
            &ctx,
            MESSAGE,
            &raw
        ),
        Err(Error::InvalidSignature)
    );

    // The same provider key's independent historical frame is valid only
    // under the legacy policy.
    let frame =
        b"eggnet-sign\0\x01\x03\0\0\0\x07\0\x10example/artifact\0\0\0\0\0\0\0\x0eartifact bytes";
    let framed = Signature::from_bytes(Algorithm::Ed25519, peer.sign(frame).as_ref()).unwrap();
    key.verify(
        VerificationPolicy::LegacyEd25519Migration,
        &ctx,
        MESSAGE,
        &framed,
    )
    .unwrap();
    assert_eq!(
        key.verify(VerificationPolicy::RequireMlDsa87, &ctx, MESSAGE, &framed),
        Err(Error::AlgorithmPolicy)
    );
}

#[test]
fn bounded_empty_message_and_maximum_domain_through_public_api() {
    let domain = "x".repeat(eggnet_sign::MAX_DOMAIN_BYTES);
    let context = Context::new(&domain, u32::MAX).unwrap();
    let key = SigningKey::generate(Algorithm::MlDsa87).unwrap();
    let public = key.public_key().unwrap();
    let signature = key.sign(&context, b"").unwrap();
    public
        .verify(
            VerificationPolicy::RequireMlDsa87,
            &context,
            b"",
            &signature,
        )
        .unwrap();
    let oversized = vec![0; eggnet_sign::MAX_MESSAGE_BYTES + 1];
    assert_eq!(key.sign(&context, &oversized), Err(Error::MessageTooLarge));
    assert_eq!(
        public.verify(
            VerificationPolicy::RequireMlDsa87,
            &context,
            &oversized,
            &signature
        ),
        Err(Error::MessageTooLarge)
    );
}
