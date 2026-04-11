use crate::utils;
use serde::{Deserialize, Deserializer, Serializer, de};
use std::fmt::{Debug, Display, Formatter};

#[derive(Debug, PartialEq, serde::Deserialize, serde::Serialize)]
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
}

#[derive(Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Transaction {
    #[serde(rename = "type")]
    pub tx_type: TransactionType,
    pub client: u16,
    pub tx: u64,
    #[serde(
        deserialize_with = "utils::deserialize_float_str_to_int",
        serialize_with = "utils::serialize_int_to_float_str"
    )]
    pub amount: i64,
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
            utils::convert_int_to_float_string(&self.amount)
        )
    }
}
