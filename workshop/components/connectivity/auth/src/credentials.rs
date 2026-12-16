use super::{Environment, Error, Scope};
use aws_lc_rs::{
    hmac,
    rand::SystemRandom,
    signature::{RSA_PKCS1_SHA256, RsaKeyPair},
};
use base64::prelude::*;
use std::fmt;

enum Key {
    Hmac(hmac::Key),
    Rsa(RsaKeyPair),
}

/// Borrow externally supplied credential fields. No serialization or access
/// to key material, signature strings or signed requests through public APIs.
pub struct Credentials<'a> {
    scope: Scope<'a>,
    pub(super) key_id: &'a str,
    key: Key,
    pub(super) passphrase: Option<&'a str>,
}

impl fmt::Debug for Credentials<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Credentials([redacted])")
    }
}

fn valid(value: &str) -> bool {
    (1..=256).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_graphic())
}

impl<'a> Credentials<'a> {
    pub fn hmac(
        scope: Scope<'a>,
        key_id: &'a str,
        secret: &[u8],
        passphrase: Option<&'a str>,
    ) -> Result<Self, Error> {
        let requires_passphrase = match scope.environment {
            Environment::BybitDemo | Environment::BybitTestnet => false,
            Environment::OkxDemo => true,
        };
        if !valid(key_id)
            || !valid(scope.id)
            || !(1..=1024).contains(&secret.len())
            || requires_passphrase != passphrase.is_some()
            || passphrase.is_some_and(|p| !valid(p))
        {
            return Err(Error::Credential);
        }
        Ok(Self {
            scope,
            key_id,
            key: Key::Hmac(hmac::Key::new(hmac::HMAC_SHA256, secret)),
            passphrase,
        })
    }

    /// Bybit self-generated keys, PKCS#8 DER.
    pub fn bybit_rsa(scope: Scope<'a>, key_id: &'a str, pkcs8: &[u8]) -> Result<Self, Error> {
        let supports_rsa = match scope.environment {
            Environment::BybitDemo | Environment::BybitTestnet => true,
            Environment::OkxDemo => false,
        };
        if !supports_rsa || !valid(scope.id) || !valid(key_id) {
            return Err(Error::Credential);
        }
        let key = RsaKeyPair::from_pkcs8(pkcs8).map_err(|_| Error::Credential)?;
        Ok(Self {
            scope,
            key_id,
            key: Key::Rsa(key),
            passphrase: None,
        })
    }

    pub(super) fn check(&self, scope: Scope<'_>) -> Result<(), Error> {
        if self.scope != scope {
            return Err(Error::Credential);
        }
        Ok(())
    }

    pub(super) fn sign(&self, preimage: &[u8]) -> Result<String, Error> {
        match &self.key {
            Key::Hmac(key) => {
                let tag = hmac::sign(key, preimage);
                match self.scope.environment {
                    Environment::OkxDemo => Ok(BASE64_STANDARD.encode(tag.as_ref())),
                    Environment::BybitDemo | Environment::BybitTestnet => {
                        use fmt::Write;
                        let mut hex = String::with_capacity(64);
                        for byte in tag.as_ref() {
                            write!(hex, "{byte:02x}").map_err(|_| Error::Signature)?;
                        }
                        Ok(hex)
                    }
                }
            }
            Key::Rsa(key) => {
                let mut sig = vec![0; key.public_modulus_len()];
                key.sign(&RSA_PKCS1_SHA256, &SystemRandom::new(), preimage, &mut sig)
                    .map_err(|_| Error::Signature)?;
                Ok(BASE64_STANDARD.encode(sig))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn secrets_do_not_escape_or_cross_scopes() {
        let scope = Scope {
            environment: Environment::OkxDemo,
            id: "alice",
        };
        let credentials =
            Credentials::hmac(scope, "marker-key", b"marker-secret", Some("marker-pass")).unwrap();
        assert_eq!(format!("{credentials:?}"), "Credentials([redacted])");
        assert_eq!(
            credentials.check(Scope { id: "bob", ..scope }),
            Err(Error::Credential)
        );
        assert_eq!(
            credentials.check(Scope {
                environment: Environment::BybitDemo,
                ..scope
            }),
            Err(Error::Credential)
        );
        assert!(Credentials::hmac(scope, "key", b"secret", None).is_err());
        assert!(Credentials::hmac(scope, "key\r\n", b"secret", Some("pass")).is_err());
        assert!(Credentials::bybit_rsa(scope, "key", b"wrong").is_err());
        assert!(
            Credentials::bybit_rsa(
                Scope {
                    environment: Environment::BybitTestnet,
                    ..scope
                },
                "key",
                b"wrong"
            )
            .is_err()
        );
    }
}
