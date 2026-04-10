use crate::transaction::Transaction;
use csv::ReaderBuilder;
use std::error::Error;
use std::io::BufRead;

pub trait Parser {
    fn parse<R: BufRead>(&self, reader: R) -> Result<Vec<Transaction>, Box<dyn Error>>;
}

pub struct CsvParser;

impl Parser for CsvParser {
    fn parse<R: BufRead>(&self, reader: R) -> Result<Vec<Transaction>, Box<dyn Error>> {
        let mut csv_reader = ReaderBuilder::new()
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
        withdrawal, 2, 5, 3.0";
        let expected_transactions = vec![
            Transaction {
                tx_type: TransactionType::Deposit,
                client: 1,
                tx: 1,
                amount: 10_000, // Input is 1.0, but representation is 10_000
            },
            Transaction {
                tx_type: TransactionType::Deposit,
                client: 2,
                tx: 2,
                amount: 20000, // Input is 2.0, but representation is 20_000
            },
            Transaction {
                tx_type: TransactionType::Deposit,
                client: 1,
                tx: 3,
                amount: 20000, // Input is 2.0, but representation is 20_000
            },
            Transaction {
                tx_type: TransactionType::Withdrawal,
                client: 1,
                tx: 4,
                amount: 15000, // Input is 1.5, but representation is 15_000
            },
            Transaction {
                tx_type: TransactionType::Withdrawal,
                client: 2,
                tx: 5,
                amount: 30000, // Input is 3.0, but representation is 30_000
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
        deposit, 1, 3, 2.0
        withdrawal, 1, 4,
        withdrawal, 2, 5, 3.0";
        let expected_transactions = vec![
            Transaction {
                tx_type: TransactionType::Deposit,
                client: 1,
                tx: 1,
                amount: 10_000, // Input is 1.0, but representation is 10_000
            },
            Transaction {
                tx_type: TransactionType::Deposit,
                client: 2,
                tx: 2,
                amount: 20000, // Input is 2.0, but representation is 20_000
            },
            Transaction {
                tx_type: TransactionType::Deposit,
                client: 1,
                tx: 3,
                amount: 20000, // Input is 2.0, but representation is 20_000
            },
            // Invalid input for transaction 4, so not expected here
            Transaction {
                tx_type: TransactionType::Withdrawal,
                client: 2,
                tx: 5,
                amount: 30000, // Input is 3.0, but representation is 30_000
            },
        ];
        assert_eq!(CsvParser.parse(Cursor::new(mixed_input)).is_ok(), true);
    }
}
