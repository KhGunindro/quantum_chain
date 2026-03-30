mod crypto;
mod blockchain;

use crate::blockchain::Blockchain;
use crate::blockchain::transaction::Transaction;
use crate::crypto::wallet::QuantumWallet;
use crate::crypto::verify_signature;
use std::env;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    let ledger_file = "quantum_ledger.json";
    let difficulty = 3;

    // 1. Load or Create Chain
    let mut q_chain = if Path::new(ledger_file).exists() {
        Blockchain::load_from_file(ledger_file).expect("Failed to load ledger")
    } else {
        println!(" Creating Genesis Block...");
        Blockchain::new(difficulty)
    };

    // 2. Command Line Interface (CLI) Logic
    if args.len() > 1 {
        match args[1].as_str() {
            "stats" => {
                println!("--- Blockchain Stats ---");
                println!("Total Blocks: {}", q_chain.chain.len());
                println!("Difficulty:   {}", q_chain.difficulty);
                println!("Valid:        {}", q_chain.is_chain_valid());
            },
            "list" => {
                println!("--- Transaction History ---");
                for block in &q_chain.chain {
                    println!("Block #{} | Hash: {}...", block.index, &block.hash[..15]);
                    println!("  Data: {}", block.data);
                    println!("----------------------------------");
                }
            },
            _ => println!("Unknown command. Use 'stats' or 'list'."),
        }
        return; // Exit after showing stats/list
    }

    // 3. Default behavior: Mine a new block if no args provided
    println!("--- QuantumChain: Mining Mode ---");
    let alice = QuantumWallet::new();
    let alice_pub = alice.get_public_key_hex();
    
    let msg = format!("Transaction at height {}", q_chain.chain.len());
    let sig = alice.sign(msg.as_bytes());

    if verify_signature(&hex::decode(&alice_pub).unwrap(), msg.as_bytes(), &sig) {
        let tx = Transaction::new(alice_pub, "Recipient_Address".into(), 10.0, sig);
        q_chain.add_transaction(tx);
        q_chain.mine_pending_transactions();
        q_chain.save_to_file(ledger_file).expect("Save failed");
        println!(" Block Mined and Saved!");
    }
}