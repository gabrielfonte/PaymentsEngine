use crate::parser::{CsvParser, Parser};
use std::{io, process};

mod account;
mod parser;
mod transaction;
mod engine;

fn main() {
    match CsvParser.parse(io::stdin().lock()) {
        Ok(transactions) => {
            for transaction in transactions {
                println!("{}", transaction);
            };
        }
        Err(e) => {
            eprintln!("Error parsing CSV: {}", e);
            process::exit(1);
        }
    }
}
