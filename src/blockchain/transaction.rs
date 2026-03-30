use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Transaction {
    pub sender: String,    // This will be the hex-encoded Public Key
    pub receiver: String,
    pub amount: f64,
    pub signature: Vec<u8>, // The Post-Quantum Signature
}

impl Transaction {
    pub fn new(sender: String, receiver: String, amount: f64, signature: Vec<u8>) -> Self {
        Self { sender, receiver, amount, signature }
    }
}