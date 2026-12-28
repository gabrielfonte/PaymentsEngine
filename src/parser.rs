use crate::account::Account;
use crate::transaction::Transaction;
use csv::ReaderBuilder;
use std::error::Error;
use std::io::{BufRead, Write};

pub trait Parser {
    fn parse<R: BufRead, F: FnMut(Transaction)>(
        &self,
        reader: R,
        process_transaction: F,
    ) -> Result<(), Box<dyn Error>>;
    fn unparse<W: Write>(&self, writer: W, accounts: &[Account]) -> Result<(), Box<dyn Error>>;
}

pub struct CsvParser;

impl Parser for CsvParser {
    fn parse<R: BufRead, F: FnMut(Transaction)>(
        &self,
        reader: R,
        mut process_transaction: F,
    ) -> Result<(), Box<dyn Error>> {
        let mut csv_reader = ReaderBuilder::new()
            .flexible(false)
            .trim(csv::Trim::All)
            .from_reader(reader);

        for result in csv_reader.deserialize() {
            match result {
                Ok(transaction) => process_transaction(transaction),
                Err(error) => {
                    return Err(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("Invalid CSV row: {error}"),
                    )));
                }
            }
        }

        Ok(())
    }

    fn unparse<W: Write>(&self, writer: W, accounts: &[Account]) -> Result<(), Box<dyn Error>> {
        let mut csv_writer = csv::WriterBuilder::new()
            .has_headers(false)
            .from_writer(writer);
        csv_writer.write_record(["client", "available", "held", "total", "locked"])?;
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

    fn parse_transactions(input: &str) -> Result<Vec<Transaction>, Box<dyn Error>> {
        let mut transactions = Vec::new();
        CsvParser.parse(Cursor::new(input), |transaction| {
            transactions.push(transaction)
        })?;
        Ok(transactions)
    }

    #[test]
    fn parse_csv_sample_input_returns_ok() {
        let sample_input = "type, client, tx, amount
        deposit, 1, 1, 1.0
        deposit, 2, 2, 2.0
        deposit, 1, 3, 2.0
        withdrawal, 1, 4, 1.5
        withdrawal, 2, 5, 3.0";
        assert!(parse_transactions(sample_input).is_ok());
    }

    #[test]
    fn parse_invalid_input_returns_error_on_field_missing() {
        let invalid_input = "type, client, tx
        deposit, 1, 1,
        deposit, 2, 2,
        deposit, 1, 3,
        withdrawal, 1, 4,
        withdrawal, 2, 5";
        assert!(parse_transactions(invalid_input).is_err());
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
            parse_transactions(sample_input).unwrap(),
            expected_transactions
        );
    }

    #[test]
    fn parse_mixed_valid_and_invalid_inputs_returns_error() {
        let mixed_input = "type, client, tx, amount
        deposit, 1, 1, 1.0
        deposit, 2, 2, 2.0
        deposit, 1,
        withdrawal, 1, 4,
        withdrawal, 2, 5, 3.0";
        assert!(parse_transactions(mixed_input).is_err());
    }

    #[test]
    fn parse_rejects_negative_and_overprecision_amounts() {
        for amount in ["-1.0", "1.00001"] {
            let input = format!("type,client,tx,amount\ndeposit,1,1,{amount}");
            assert!(parse_transactions(&input).is_err());
        }
    }

    #[test]
    fn parse_accepts_unknown_transaction_for_engine_to_skip() {
        let input = "type,client,tx,amount\nunknown,1,1,1.0";
        let transactions = parse_transactions(input).unwrap();
        assert_eq!(transactions[0].tx_type, TransactionType::Unknown);
    }

    #[test]
    fn parse_processes_rows_incrementally_before_later_invalid_row() {
        let input = "type,client,tx,amount\ndeposit,1,1,1.0\ninvalid,row";
        let mut processed = Vec::new();
        let result = CsvParser.parse(Cursor::new(input), |transaction| {
            processed.push(transaction.tx)
        });

        assert!(result.is_err());
        assert_eq!(processed, vec![1]);
    }

    #[test]
    fn unparse_accounts_to_csv_returns_ok() {
        let accounts = [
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
        assert!(CsvParser.unparse(&mut output, &accounts[..]).is_ok());
    }

    #[test]
    fn unparse_accounts_to_csv_returns_expected_csv() {
        let accounts = [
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
    fn unparse_accounts_with_no_data_still_writes_header() {
        let accounts = Vec::new();
        let mut output = Vec::new();
        CsvParser.unparse(&mut output, &accounts[..]).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "client,available,held,total,locked\n"
        );
    }
}
