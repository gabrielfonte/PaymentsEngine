use crate::account::Account;
use crate::engine::{Engine, Transactional};
use crate::parser::CsvParser;
use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::BufReader;
use std::process::exit;
use log::error;

mod account;
mod engine;
mod parser;
mod transaction;
mod utils;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        error!("Error: No input file provided. Please provide a CSV file as an argument.");
        exit(1)
    }

    let parser = CsvParser;
    let file = File::open(&args[1]).expect("Error opening file, check if path is correct.");
    let reader = BufReader::new(file);
    let accounts: HashMap<u16, Account> = HashMap::new();
    let transactions: HashMap<u64, transaction::Transaction> = HashMap::new();
    let mut engine = Engine::new(parser, reader, accounts, transactions);

    engine.process_transactions();
    engine.output_accounts();
}
