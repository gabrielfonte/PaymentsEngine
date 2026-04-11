use crate::account::Account;
use crate::engine::{Engine, Transactional};
use crate::parser::CsvParser;
use std::collections::HashMap;

mod account;
mod engine;
mod parser;
mod transaction;
mod utils;

fn main() {
    let parser = CsvParser;
    let accounts: HashMap<u16, Account> = HashMap::new();
    let transactions: HashMap<u64, transaction::Transaction> = HashMap::new();
    let mut engine = Engine::new(parser, accounts, transactions);

    engine.process_transactions();
    engine.output_accounts();
}
