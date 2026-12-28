use crate::utils;
use std::fmt::{Debug, Display, Formatter};

#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub enum TransactionType {
    #[serde(alias = "deposit")]
    Deposit,
    #[serde(alias = "withdrawal")]
    Withdrawal,
    #[serde(alias = "dispute")]
    Dispute,
    #[serde(alias = "resolve")]
    Resolve,
    #[serde(alias = "chargeback")]
    Chargeback,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Transaction {
    #[serde(rename = "type")]
    pub tx_type: TransactionType,
    pub client: u16,
    pub tx: u64,
    #[serde(
        deserialize_with = "utils::deserialize_float_str_to_optional_int",
        serialize_with = "utils::serialize_optional_int_to_float_str"
    )]
    pub amount: Option<i64>,
}

impl Display for TransactionType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                TransactionType::Deposit => {
                    "deposit"
                }
                TransactionType::Withdrawal => {
                    "withdrawal"
                }
                TransactionType::Dispute => {
                    "dispute"
                }
                TransactionType::Resolve => {
                    "resolve"
                }
                TransactionType::Chargeback => {
                    "chargeback"
                }
                TransactionType::Unknown => "unknown",
            }
        )
    }
}

impl Display for Transaction {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Transaction {{ tx_type: {}, client: {}, tx: {}, amount: {} }}",
            self.tx_type,
            self.client,
            self.tx,
            match self.amount {
                Some(amount) => utils::convert_int_to_float_string(&amount),
                None => "None".to_string(),
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transaction::TransactionType;

    #[test]
    fn transaction_display_returns_expected_string() {
        let transaction = Transaction {
            tx_type: TransactionType::Deposit,
            client: 1,
            tx: 1,
            amount: Some(10_000),
        };

        let expected_output = "Transaction { tx_type: deposit, client: 1, tx: 1, amount: 1.0 }";
        assert_eq!(transaction.to_string(), expected_output);
    }

    #[test]
    fn transaction_type_display_returns_expected_string() {
        assert_eq!(TransactionType::Deposit.to_string(), "deposit");
        assert_eq!(TransactionType::Withdrawal.to_string(), "withdrawal");
        assert_eq!(TransactionType::Dispute.to_string(), "dispute");
        assert_eq!(TransactionType::Resolve.to_string(), "resolve");
        assert_eq!(TransactionType::Chargeback.to_string(), "chargeback");
    }
}
