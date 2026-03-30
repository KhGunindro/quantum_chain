pub mod block;
pub mod transaction;

use block::Block;
use transaction::Transaction;
use std::fs::File;
use std::io::{Read, Write};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Blockchain {
    pub chain: Vec<Block>,
    pub pending_transactions: Vec<Transaction>,
    pub difficulty: usize,
}

impl Blockchain {
    pub fn new(difficulty: usize) -> Self {
        let mut genesis_block = Block::new(0, "0".to_string(), "Genesis".to_string());
        genesis_block.mine(difficulty);
        
        Self {
            chain: vec![genesis_block],
            pending_transactions: Vec::new(),
            difficulty,
        }
    }

    pub fn add_transaction(&mut self, tx: Transaction) {
        // In a real app, we would verify the signature here before adding
        self.pending_transactions.push(tx);
    }

    pub fn mine_pending_transactions(&mut self) {
        // 1. Get the hash of the very last block in the chain
        let prev_hash = self.chain.last().unwrap().hash.clone();
        
        // 2. Stringify the transactions
        let data = serde_json::to_string(&self.pending_transactions).unwrap();
        
        // 3. Create the new block (Index should be current length)
        let mut new_block = Block::new(self.chain.len() as u32, prev_hash, data);
        
        // 4. Mine it
        new_block.mine(self.difficulty);
        
        // 5. Push to chain and clear mempool
        println!("New Block Hash: {}", new_block.hash); // Add this line to see progress
        self.chain.push(new_block);
        self.pending_transactions.clear();
    }
    
    pub fn is_chain_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            // 1. Validate current block's hash against its own data
            if current.hash != current.calculate_hash() {
                println!("Error: Block {} has been tampered with!", i);
                return false;
            }

            // 2. Validate the link to the previous block
            if current.prev_hash != previous.hash {
                println!("Error: Block {} link is broken!", i);
                return false;
            }
        }
        true
    }
    pub fn save_to_file(&self, filename: &str) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(&self).expect("Failed to serialize chain");
        let mut file = File::create(filename)?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }

    pub fn load_from_file(filename: &str) -> Option<Self> {
        let mut file = match File::open(filename) {
            Ok(f) => f,
            Err(_) => return None, // Return None if file doesn't exist
        };

        let mut json = String::new();
        file.read_to_string(&mut json).ok()?;
        let chain: Blockchain = serde_json::from_str(&json).ok()?;
        Some(chain)
    }
}