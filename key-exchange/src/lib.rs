use rand::rngs::OsRng;
use rsa::RsaPrivateKey;
use rsa::pkcs8::EncodePublicKey as _;
use rsa::pkcs8::spki::{
    self,
    Document as SpkiDocument,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum KeyExchangeError {
    #[error("rsa error: {0}")]
    Rsa(#[from] rsa::errors::Error),
    #[error("spki error: {0}")]
    Spki(#[from] spki::Error),
    #[error("verify token mismatch")]
    TokenMismatch,
    #[error("invalid shared secret length: {0}")]
    InvalidSecretLength(usize),
}

#[derive(Debug)]
pub struct KeyExchange {
    private: RsaPrivateKey,
    public_der: Vec<u8>,
}

impl KeyExchange {
    /// Generates a 1024-bit RSA key pair and caches the DER-encoded public key.
    ///
    /// # Errors
    /// Returns an error if RSA key generation or SPKI encoding fails.
    pub fn generate() -> Result<Self, KeyExchangeError> {
        let mut rng = OsRng;
        // Java Edition login uses 1024-bit RSA key exchange
        let private = RsaPrivateKey::new(&mut rng, 1024)?;
        let public = private.to_public_key();
        let spki: SpkiDocument = public.to_public_key_der()?;
        Ok(Self {
            private,
            public_der: spki.as_ref().to_vec(),
        })
    }

    #[must_use]
    pub fn public_key_der(&self) -> &[u8] { &self.public_der }

    #[must_use]
    pub fn generate_verify_token(&self) -> [u8; 4] {
        let mut token = [0_u8; 4];
        fastrand::fill(&mut token);
        token
    }

    /// Decrypts a PKCS#1 v1.5 RSA ciphertext using the private key.
    ///
    /// # Errors
    /// Returns an error if RSA decryption fails.
    pub fn decrypt_pkcs1v15(
        &self,
        ciphertext: &[u8],
    ) -> Result<Vec<u8>, KeyExchangeError> {
        use rsa::pkcs1v15::Pkcs1v15Encrypt;
        self.private
            .decrypt(Pkcs1v15Encrypt, ciphertext)
            .map_err(KeyExchangeError::from)
    }
}
