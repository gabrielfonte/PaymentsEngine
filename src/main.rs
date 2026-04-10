use crate::parser::parse_csv;
use std::{io, process};

mod account;
mod parser;
mod transaction;

fn main() {
    match parse_csv(io::stdin().lock()) {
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
