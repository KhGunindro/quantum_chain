use sha3::{Sha3_512, Digest};
use serde::{Serialize, Deserialize};
use chrono::Utc;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Block {
    pub index: u32,
    pub timestamp: i64,
    pub prev_hash: String,
    pub hash: String,
    pub data: String,
    pub nonce: u64,
}

impl Block {
    pub fn new(index: u32, prev_hash: String, data: String) -> Self {
        let timestamp = Utc::now().timestamp();
        let mut block = Block {
            index,
            timestamp,
            prev_hash,
            hash: String::new(),
            data,
            nonce: 0,
        };
        block.hash = block.calculate_hash();
        block
    }

    pub fn calculate_hash(&self) -> String {
        let mut hasher = Sha3_512::new();
        let input = format!("{}{}{}{}{}", self.index, self.timestamp, self.prev_hash, self.data, self.nonce);
        hasher.update(input.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    pub fn mine(&mut self, difficulty: usize) {
    let target = "0".repeat(difficulty);
    while &self.hash[..difficulty] != target {
        self.nonce += 1;
        self.hash = self.calculate_hash();
    }
    println!("Block Mined: {}", self.hash);
    }
}