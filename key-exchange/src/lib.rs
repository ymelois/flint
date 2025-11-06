pub mod error;

use rand::rngs::OsRng;
use rsa::RsaPrivateKey;
use rsa::pkcs1v15::Pkcs1v15Encrypt;
use rsa::pkcs8::EncodePublicKey as _;
use rsa::pkcs8::spki::Document as SpkiDocument;

use crate::error::KeyExchangeError;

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

    /// Decrypts a PKCS#1 v1.5 RSA ciphertext using the private key.
    ///
    /// # Errors
    /// Returns an error if RSA decryption fails.
    pub fn decrypt_pkcs1v15<const N: usize>(
        &self,
        ciphertext: &[u8],
    ) -> Result<[u8; N], KeyExchangeError> {
        let plaintext = self
            .private
            .decrypt(Pkcs1v15Encrypt, ciphertext)
            .map_err(KeyExchangeError::from)?;

        // try converting the plaintext to a fixed-size array
        plaintext
            .try_into()
            .map_err(|_| KeyExchangeError::InvalidLength)
    }
}
