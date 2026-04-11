// This is a generator created with help of chatGPT to produce a large dataset of transactions for testing.

use std::collections::HashMap;
use std::io::{self, BufRead};

#[derive(Debug, Default, Clone)]
struct Account {
    available: f64,
    held: f64,
    total: f64,
    locked: bool,
}

fn generate_expected(num_clients: u16) -> HashMap<u16, Account> {
    let mut accounts = HashMap::new();

    for client in 1..=num_clients {
        let mut acc = Account::default();

        let d1 = client as f64 * 100.0;
        let d2 = client as f64 * 50.0;
        let w = client as f64 * 30.0;

        // deposits
        acc.available += d1 + d2;
        acc.total += d1 + d2;

        // withdrawal
        acc.available -= w;
        acc.total -= w;

        // dispute
        acc.available -= d1;
        acc.held += d1;

        if client % 2 == 0 {
            // chargeback
            acc.held -= d1;
            acc.total -= d1;
            acc.locked = true;
        } else {
            // resolve
            acc.held -= d1;
            acc.available += d1;
        }

        accounts.insert(client, acc);
    }

    accounts
}

fn parse_input() -> HashMap<u16, Account> {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    let mut accounts = HashMap::new();

    // skip header
    lines.next();

    for line in lines {
        let line = line.expect("Failed to read line");
        let parts: Vec<&str> = line.split(',').collect();

        if parts.len() != 5 {
            eprintln!("Invalid row: {}", line);
            continue;
        }

        let client: u16 = parts[0].parse().unwrap();
        let available: f64 = parts[1].parse().unwrap();
        let held: f64 = parts[2].parse().unwrap();
        let total: f64 = parts[3].parse().unwrap();
        let locked: bool = parts[4].parse().unwrap();

        accounts.insert(
            client,
            Account {
                available,
                held,
                total,
                locked,
            },
        );
    }

    accounts
}

fn compare(actual: HashMap<u16, Account>, expected: HashMap<u16, Account>) {
    let mut ok = true;

    for (client, exp) in expected.iter() {
        match actual.get(client) {
            Some(act) => {
                if !approx_eq(act.available, exp.available)
                    || !approx_eq(act.held, exp.held)
                    || !approx_eq(act.total, exp.total)
                    || act.locked != exp.locked
                {
                    println!("Mismatch for client {}:", client);
                    println!("  expected: {:?}", exp);
                    println!("  actual:   {:?}", act);
                    ok = false;
                }
            }
            None => {
                println!("Missing client {}", client);
                ok = false;
            }
        }
    }

    if ok {
        println!("✅ All accounts match expected values!");
    } else {
        println!("❌ Differences found.");
    }
}

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn main() {
    let actual = parse_input();

    let num_clients = actual.len() as u16;
    let expected = generate_expected(num_clients);

    compare(actual, expected);
}
