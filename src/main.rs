use crate::account::Account;
use crate::engine::{Engine, Transactional};
use crate::parser::CsvParser;
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::BufReader;
use std::process::exit;

mod account;
mod engine;
mod parser;
mod transaction;
mod utils;

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let input_path = args.next().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Usage: PaymentsEngine <input.csv>",
        )
    })?;
    if args.next().is_some() {
        return Err(Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Usage: PaymentsEngine <input.csv>",
        )));
    }
    let parser = CsvParser;
    let file = File::open(input_path)?;
    let reader = BufReader::new(file);
    let accounts: HashMap<u16, Account> = HashMap::new();
    let transactions: HashMap<u64, transaction::Transaction> = HashMap::new();
    let mut engine = Engine::new(parser, reader, accounts, transactions);

    engine.process_transactions()?;
    engine.output_accounts()?;
    Ok(())
}
