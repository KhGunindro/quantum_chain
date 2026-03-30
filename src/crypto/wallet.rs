use oqs::sig::{Sig, Algorithm, PublicKey, SecretKey};
use hex;

pub struct QuantumWallet {
    pub public_key: PublicKey,
    secret_key: SecretKey,
}

impl QuantumWallet {
    pub fn new() -> Self {
        // Use Dilithium2 for a good balance of security and speed
        let sig_algo = Sig::new(Algorithm::Dilithium2).expect("Failed to init Dilithium");
        let (pk, sk) = sig_algo.keypair().expect("Failed to generate PQ keypair");

        Self {
            public_key: pk,
            secret_key: sk,
        }
    }

    pub fn sign(&self, data: &[u8]) -> Vec<u8> {
        let sig_algo = Sig::new(Algorithm::Dilithium2).unwrap();
        let signature = sig_algo.sign(data, &self.secret_key).expect("Signing failed");
        signature.into_vec()
    }

    pub fn get_public_key_hex(&self) -> String {
        hex::encode(self.public_key.as_ref())
    }
}