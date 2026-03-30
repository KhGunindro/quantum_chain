pub mod wallet;

use oqs::sig::{Sig, Algorithm};

pub fn verify_signature(public_key_bytes: &[u8], data: &[u8], signature_bytes: &[u8]) -> bool {
    // 1. Initialize the algorithm
    let sig_algo = Sig::new(Algorithm::Dilithium2).expect("Failed to initialize Dilithium2");

    // 2. Convert raw bytes into the OQS Reference types
    // public_key_from_bytes returns Option<PublicKeyRef>
    if let Some(pk_ref) = sig_algo.public_key_from_bytes(public_key_bytes) {
        
        // 3. Convert signature bytes into SignatureRef
        // signature_from_bytes returns Option<SignatureRef>
        if let Some(sig_ref) = sig_algo.signature_from_bytes(signature_bytes) {
            // 4. Perform the verification
            return sig_algo.verify(data, sig_ref, pk_ref).is_ok();
        }
    }
    
    false
}