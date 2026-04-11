use crate::account::Account;
use crate::transaction::Transaction;
use csv::ReaderBuilder;
use log::error;
use std::error::Error;
use std::io::{BufRead, Write};

pub trait Parser {
    fn parse<R: BufRead>(&self, reader: R) -> Result<Vec<Transaction>, Box<dyn Error>>;
    fn unparse<W: Write>(&self, writer: W, accounts: &[Account]) -> Result<(), Box<dyn Error>>;
}

pub struct CsvParser;

impl Parser for CsvParser {
    fn parse<R: BufRead>(&self, reader: R) -> Result<Vec<Transaction>, Box<dyn Error>> {
        let mut csv_reader = ReaderBuilder::new()
            .flexible(true)
            .trim(csv::Trim::All)
            .from_reader(reader);

        let mut transactions = Vec::new();
        let mut errors = Vec::new();

        for result in csv_reader.deserialize() {
            match result {
                Ok(transaction) => {
                    transactions.push(transaction);
                }
                Err(e) => {
                    error!("Error parsing transaction: {}", e);
                    errors.push(e.to_string());
                }
            }
        }

        if transactions.is_empty() && !errors.is_empty() {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "No valid transactions on input file.",
            )));
        }

        Ok(transactions)
    }

    fn unparse<W: Write>(&self, writer: W, accounts: &[Account]) -> Result<(), Box<dyn Error>> {
        let mut csv_writer = csv::Writer::from_writer(writer);
        for account in accounts {
            csv_writer.serialize(account)?;
        }
        csv_writer.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transaction::TransactionType;
    use std::io::Cursor;

    #[test]
    fn parse_csv_sample_input_returns_ok() {
        let sample_input = "type, client, tx, amount
        deposit, 1, 1, 1.0
        deposit, 2, 2, 2.0
        deposit, 1, 3, 2.0
        withdrawal, 1, 4, 1.5
        withdrawal, 2, 5, 3.0";
        assert_eq!(CsvParser.parse(Cursor::new(sample_input)).is_ok(), true);
    }

    #[test]
    fn parse_invalid_input_returns_error_on_field_missing() {
        let invalid_input = "type, client, tx
        deposit, 1, 1,
        deposit, 2, 2,
        deposit, 1, 3,
        withdrawal, 1, 4,
        withdrawal, 2, 5";
        assert_eq!(CsvParser.parse(Cursor::new(invalid_input)).is_err(), true);
    }

    #[test]
    fn parse_valid_csv_sample_input_returns_expected_transactions() {
        let sample_input = "type, client, tx, amount
        deposit, 1, 1, 1.0
        deposit, 2, 2, 2.0
        deposit, 1, 3, 2.0
        withdrawal, 1, 4, 1.5
        withdrawal, 2, 5, 3.0
        dispute, 2, 4,
        chargeback, 2, 4,";
        let expected_transactions = vec![
            Transaction {
                tx_type: TransactionType::Deposit,
                client: 1,
                tx: 1,
                amount: Some(10_000), // Input is 1.0, but representation is 10_000
            },
            Transaction {
                tx_type: TransactionType::Deposit,
                client: 2,
                tx: 2,
                amount: Some(20_000), // Input is 2.0, but representation is 20_000
            },
            Transaction {
                tx_type: TransactionType::Deposit,
                client: 1,
                tx: 3,
                amount: Some(20_000), // Input is 2.0, but representation is 20_000
            },
            Transaction {
                tx_type: TransactionType::Withdrawal,
                client: 1,
                tx: 4,
                amount: Some(15_000), // Input is 1.5, but representation is 15_000
            },
            Transaction {
                tx_type: TransactionType::Withdrawal,
                client: 2,
                tx: 5,
                amount: Some(30000), // Input is 3.0, but representation is 30_000
            },
            Transaction {
                tx_type: TransactionType::Dispute,
                client: 2,
                tx: 4,
                amount: None, // Input is empty, so amount is None
            },
            Transaction {
                tx_type: TransactionType::Chargeback,
                client: 2,
                tx: 4,
                amount: None, // Input is empty, so amount is None
            },
        ];
        assert_eq!(
            CsvParser.parse(Cursor::new(sample_input)).unwrap(),
            expected_transactions
        );
    }

    #[test]
    fn parse_mixed_valid_and_invalid_inputs_returns_expected_transactions() {
        let mixed_input = "type, client, tx, amount
        deposit, 1, 1, 1.0
        deposit, 2, 2, 2.0
        deposit, 1,
        withdrawal, 1, 4,
        withdrawal, 2, 5, 3.0";
        let expected_transactions = vec![
            Transaction {
                tx_type: TransactionType::Deposit,
                client: 1,
                tx: 1,
                amount: Some(10_000), // Input is 1.0, but representation is 10_000
            },
            Transaction {
                tx_type: TransactionType::Deposit,
                client: 2,
                tx: 2,
                amount: Some(20_000), // Input is 2.0, but representation is 20_000
            },
            Transaction {
                tx_type: TransactionType::Withdrawal,
                client: 1,
                tx: 4,
                amount: None, // Input is empty, so amount is None, we need to handle this case in engine when processing the transaction
            },
            Transaction {
                tx_type: TransactionType::Withdrawal,
                client: 2,
                tx: 5,
                amount: Some(30_000), // Input is 3.0, but representation is 30_000
            },
        ];
        assert_eq!(
            CsvParser.parse(Cursor::new(mixed_input)).unwrap(),
            expected_transactions
        );
    }

    #[test]
    fn unparse_accounts_to_csv_returns_ok() {
        let accounts = vec![
            Account {
                client: 1,
                available: 15_000,
                held: 0,
                total: 15_000,
                locked: false,
            },
            Account {
                client: 2,
                available: 100_000,
                held: 0,
                total: 100_000,
                locked: false,
            },
        ];
        let mut output = Vec::new();
        assert_eq!(CsvParser.unparse(&mut output, &accounts[..]).is_ok(), true);
    }

    #[test]
    fn unparse_accounts_to_csv_returns_expected_csv() {
        let accounts = vec![
            Account {
                client: 1,
                available: 15_000, // value is 15_000 but representation is 1.5 in float
                held: 0,
                total: 15_000, // value is 15_000 but representation is 1.5 in float
                locked: false,
            },
            Account {
                client: 2,
                available: 100_000, // value is 100_000 but representation is 10.0 in float
                held: 0,
                total: 100_000, // value is 100_000 but representation is 10.0 in float
                locked: true,
            },
        ];
        let expected_csv = "client,available,held,total,locked\n\
        1,1.5,0.0,1.5,false\n\
        2,10.0,0.0,10.0,true\n";
        let mut output = Vec::new();
        CsvParser.unparse(&mut output, &accounts[..]).unwrap();
        assert_eq!(String::from_utf8(output).unwrap(), expected_csv);
    }

    #[test]
    fn unparse_accounts_with_no_data_returns_empty() {
        let accounts = Vec::new();
        let mut output = Vec::new();
        CsvParser.unparse(&mut output, &accounts[..]).unwrap();
        assert_eq!(String::from_utf8(output).unwrap(), "");
    }
}
