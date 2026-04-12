use crate::account::Account;
use crate::parser::Parser;
use crate::transaction::Transaction;
use log::{debug, error};
use std::collections::{HashMap, HashSet};
use std::io::BufRead;

pub trait Transactional {
    fn process_transactions(&mut self);
    fn output_accounts(&self);
}

pub struct Engine<P: Parser, R: BufRead> {
    parser: P,
    reader: R,
    accounts: HashMap<u16, Account>,
    transactions: HashMap<u64, Transaction>,
    transactions_in_dispute: HashSet<u64>,
}

impl<P: Parser, R: BufRead> Engine<P, R> {
    pub fn new(
        parser: P,
        reader: R,
        accounts: HashMap<u16, Account>,
        transactions: HashMap<u64, Transaction>,
    ) -> Self {
        Engine {
            parser,
            reader,
            accounts,
            transactions,
            transactions_in_dispute: HashSet::new(),
        }
    }
}

impl<P: Parser, R: BufRead> Transactional for Engine<P, R> {
    fn process_transactions(&mut self) {
        match self.parser.parse(Box::new(&mut self.reader)) {
            Ok(transactions) => {
                transactions.iter().for_each(|transaction| {
                    let account = self.accounts.entry(transaction.client).or_insert(Account::new(transaction.client));
                    let has_transaction = self.transactions.contains_key(&transaction.tx);
                    let transaction_is_in_dispute = self.transactions_in_dispute.contains(&transaction.tx);

                    debug!("Processing transaction ID {} with type {}.", transaction.tx, transaction.tx_type.to_string());

                    match transaction.tx_type {
                        // Values are given on input amount field
                        crate::transaction::TransactionType::Deposit => {
                            if has_transaction {
                                error!("Error processing deposit: Transaction ID {} already exists.", transaction.tx);
                                return;
                            }
                            let amount = if let Some(amount) = transaction.amount {
                                amount
                            } else {
                                error!("Error processing deposit: Amount is required for deposit transactions.");
                                return;
                            };
                            if let Err(err) = account.deposit(amount) {
                                error!("Error processing deposit: {}", err);
                                return;
                            }
                            self.transactions.entry(transaction.tx).or_insert(transaction.clone());
                        }
                        crate::transaction::TransactionType::Withdrawal => {
                            if has_transaction {
                                error!("Error processing withdrawal: Transaction ID {} already exists.", transaction.tx);
                                return;
                            }
                            let amount = match transaction.amount {
                                Some(amount) => amount,
                                None => {
                                    error!("Error processing withdrawal: Amount is required for withdrawal transactions.");
                                    return;
                                }
                            };
                            if let Err(err) = account.withdrawal(amount) {
                                error!("Error processing withdrawal: {}", err);
                                return;
                            }
                            self.transactions.entry(transaction.tx).or_insert(transaction.clone());
                        }

                        // Values are not given on input amount field -> need to restore from transaction history
                        crate::transaction::TransactionType::Dispute => {
                            if !has_transaction {
                                error!("Error processing dispute: Transaction ID {} does not exist.", transaction.tx);
                                return;
                            }

                            if transaction_is_in_dispute {
                                error!("Error processing dispute: Transaction ID {} is already under dispute.", transaction.tx);
                                return;
                            }

                            let amount = self.transactions.get(&transaction.tx).unwrap().amount.expect("Error processing dispute: Amount is required for dispute transactions, but it is missing in the transaction history.");
                            if let Err(err) = account.dispute(amount) {
                                error!("Error processing dispute: {}", err);
                                return;
                            }
                            self.transactions_in_dispute.insert(transaction.tx);
                        }
                        crate::transaction::TransactionType::Resolve => {
                            if !has_transaction {
                                error!("Error processing resolve: Transaction ID {} does not exist.", transaction.tx);
                                return;
                            }

                            if !transaction_is_in_dispute {
                                error!("Error processing resolve: Transaction ID {} is not under dispute.", transaction.tx);
                                return;
                            }

                            let amount = self.transactions.get(&transaction.tx).unwrap().amount.expect("Error processing dispute: Amount is required for dispute transactions, but it is missing in the transaction history.");
                            if let Err(err) = account.resolve(amount) {
                                error!("Error processing resolve: {}", err);
                                return;
                            }
                            self.transactions_in_dispute.remove(&transaction.tx);
                        }
                        crate::transaction::TransactionType::Chargeback => {
                            if !has_transaction {
                                error!("Error processing chargeback: Transaction ID {} does not exist.", transaction.tx);
                                return;
                            }

                            if !transaction_is_in_dispute {
                                error!("Error processing chargeback: Transaction ID {} is not under dispute.", transaction.tx);
                                return;
                            }

                            let transaction = self.transactions.get(&transaction.tx).expect("Error processing chargeback: Transaction ID exists in transactions_in_dispute but not in transactions history.");
                            if transaction.tx_type != crate::transaction::TransactionType::Deposit {
                                error!("Error processing chargeback: Transaction type {} is not deposit.", transaction.tx);
                                return;
                            }

                            let amount = transaction.amount.expect("Error processing chargeback: Amount is required for dispute transactions, but it is missing in the transaction history.");
                            if let Err(err) = account.chargeback(amount) {
                                error!("Error processing chargeback: {}", err);
                                return;
                            }
                            self.transactions_in_dispute.remove(&transaction.tx);
                        }
                    }
                });
            }
            Err(err) => {
                error!("Error parsing CSV: {}", err);
                std::process::exit(1);
            }
        };
    }

    fn output_accounts(&self) {
        let io_lock = std::io::stdout().lock();
        let accounts = self.accounts.values().cloned().collect::<Vec<Account>>();
        self.parser
            .unparse(io_lock, &accounts[..])
            .expect("Error writing output to stdout.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::CsvParser;

    // NOTE: Each 1.0 in our model is equivalent to 10_000 units (to keep 4 decimal places precision)

    // BASIC TRANSACTION TESTS
    #[test]
    fn deposit_transaction_updates_account() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 1.0",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 10_000); // Expected to increase available
        assert_eq!(account.held, 0);
        assert_eq!(account.total, 10_000); // Expected to increase total
    }

    #[test]
    fn withdrawal_transaction_updates_account() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 2.0
                withdrawal, 1, 2, 1.5",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 5_000); // Expected to decrease available
        assert_eq!(account.held, 0);
        assert_eq!(account.total, 5_000); // Expected to decrease total
    }

    #[test]
    fn dispute_transaction_updates_account() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 2.0
                dispute, 1, 1,",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 0); // Expected to decrease available
        assert_eq!(account.held, 20_000); // Expected to increase held
        assert_eq!(account.total, 20_000); // Expected to remain the same
    }

    #[test]
    fn resolve_transaction_updates_account() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 2.0
                dispute, 1, 1,
                resolve, 1, 1,",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 20_000); // Expected to increase available
        assert_eq!(account.held, 0); // Expected to decrease held
        assert_eq!(account.total, 20_000); // Expected to remain the same
    }

    #[test]
    fn chargeback_transaction_updates_account() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 2.0
                dispute, 1, 1,
                chargeback, 1, 1,",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 0); // Expected to remain the same
        assert_eq!(account.held, 0); // Expected to decrease held
        assert_eq!(account.total, 0); // Expected to decrease total
        assert_eq!(account.locked, true); // Expected to lock the account
    }

    #[test]
    fn spend_more_than_available_does_not_update_account() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 1.0
                withdrawal, 1, 2, 2.0",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 10_000); // Expected to remain the same
        assert_eq!(account.held, 0);
        assert_eq!(account.total, 10_000); // Expected to remain the same
    }

    // CORNER CASES
    #[test]
    fn duplicated_deposit_transaction_does_not_double_increase() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 2.0
                deposit, 1, 1, 2.0",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 20_000); // Expected to process only the first transaction
        assert_eq!(account.held, 0);
        assert_eq!(account.total, 20_000); // Expected to process only the first transaction
    }

    #[test]
    fn duplicated_withdrawal_transaction_does_not_double_spend() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 5.0
                withdrawal, 1, 2, 3.0
                withdrawal, 1, 2, 3.0",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 20_000); // Expected to process only the first withdrawal
        assert_eq!(account.held, 0);
        assert_eq!(account.total, 20_000); // Expected to process only the first withdrawal
    }

    #[test]
    fn dispute_on_non_existent_transaction_does_not_change_account() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 5.0
                dispute, 1, 2,",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 50_000); // Expected to keep the same
        assert_eq!(account.held, 0); // Expected to keep the same
        assert_eq!(account.total, 50_000); // Expected to keep the same
    }

    #[test]
    fn duplicated_dispute_does_not_double_hold() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 5.0
                dispute, 1, 1,
                dispute, 1, 1,",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 0); // Expected to decrease available only once
        assert_eq!(account.held, 50_000); // Expected to increase held only once
        assert_eq!(account.total, 50_000); // Expected to keep total the same
    }

    #[test]
    fn resolve_on_non_existent_transaction_does_not_change_account() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 5.0
                resolve, 1, 2,",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 50_000); // Expected to keep the same
        assert_eq!(account.held, 0); // Expected to keep the same
        assert_eq!(account.total, 50_000); // Expected to keep the same
    }

    #[test]
    fn chargeback_on_non_existent_transaction_does_not_change_account() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 5.0
                chargeback, 1, 2,",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 50_000); // Expected to keep the same
        assert_eq!(account.held, 0); // Expected to keep the same
        assert_eq!(account.total, 50_000); // Expected to keep the same
    }

    #[test]
    fn resolve_does_not_change_account_if_transaction_not_under_dispute() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 5.0
                resolve, 1, 1,",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 50_000); // Expected to keep the same
        assert_eq!(account.held, 0); // Expected to keep the same
        assert_eq!(account.total, 50_000); // Expected to keep the same
    }

    #[test]
    fn chargeback_does_not_change_account_if_transaction_not_under_dispute() {
        let mut engine = Engine::new(
            crate::parser::CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 5.0
                chargeback, 1, 1,",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let account = engine.accounts.get(&1).unwrap();
        assert_eq!(account.available, 50_000); // Expected to keep the same
        assert_eq!(account.held, 0); // Expected to keep the same
        assert_eq!(account.total, 50_000); // Expected to keep the same
    }

    // OUTPUT
    #[test]
    fn accounts_outputs_expected_csv() {
        let mut engine = Engine::new(
            CsvParser,
            std::io::Cursor::new(
                "type, client, tx, amount
                deposit, 1, 1, 1.0
                deposit, 2, 2, 2.0
                withdrawal, 1, 3, 0.5",
            ),
            HashMap::new(),
            HashMap::new(),
        );
        engine.process_transactions();
        let expected =
            "client,available,held,total,locked\n1,0.5,0.0,0.5,false\n2,2.0,0.0,2.0,false";
        let mut output = Vec::new();
        let mut accounts = engine.accounts.values().cloned().collect::<Vec<Account>>();
        accounts.sort_by_key(|a| a.client);
        CsvParser.unparse(&mut output, &accounts).unwrap();
        let result = String::from_utf8(output).unwrap();
        assert_eq!(result.trim(), expected.trim());
    }
}
