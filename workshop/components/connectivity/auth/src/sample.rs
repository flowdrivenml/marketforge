use super::*;
use aws_lc_rs::{
    encoding::{AsDer, Pkcs8V1Der},
    rsa::{KeyPair, KeySize},
    signature::KeyPair as _,
};
use base64::prelude::*;

pub const TIME: u64 = 1_700_000_000_123;

pub fn scope(environment: Environment) -> Scope<'static> {
    Scope {
        environment,
        id: "alice",
    }
}

pub fn hmac(env: Environment) -> Credentials<'static> {
    Credentials::hmac(
        scope(env),
        "marker-key",
        b"marker-secret",
        (env == Environment::OkxDemo).then_some("marker-pass"),
    )
    .unwrap()
}

pub fn clock(env: Environment) -> Clock {
    let now = Instant::now();
    Clock::from_sample(env, now, now, TIME).unwrap()
}

pub fn rsa() -> (Credentials<'static>, Vec<u8>) {
    let key = KeyPair::generate(KeySize::Rsa2048).unwrap();
    let der: Pkcs8V1Der<'static> = key.as_der().unwrap();
    (
        Credentials::bybit_rsa(scope(Environment::BybitTestnet), "marker-key", der.as_ref())
            .unwrap(),
        key.public_key().as_ref().to_vec(),
    )
}

pub fn verify_rsa(public: &[u8], preimage: &[u8], signature: &str) {
    use ring::signature::{RSA_PKCS1_2048_8192_SHA256, UnparsedPublicKey};
    let verifier = UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, public);
    let bytes = BASE64_STANDARD.decode(signature).unwrap();
    assert!(verifier.verify(preimage, &bytes).is_ok());
    assert!(verifier.verify(b"wrong", &bytes).is_err());
}
