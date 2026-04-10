use serde::{Deserialize, Deserializer, Serializer, de};
use std::fmt::{Debug, Display, Formatter};

fn deserialize_float_str_to_int<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    let s: &str = Deserialize::deserialize(deserializer)?;
    let parts: Vec<&str> = s.split('.').collect();
    let integer: i64 = parts[0].parse().map_err(de::Error::custom)?;
    let decimal_str = parts.get(1).unwrap_or(&"0");
    let decimal_raw = format!("{:0<4}", decimal_str);
    let decimal_part: i64 = decimal_raw[..4].parse().map_err(de::Error::custom)?;
    Ok(integer * 10_000 + decimal_part)
}

fn convert_int_to_float_string(int: &i64) -> String {
    let integer = int / 10_000;
    let decimal = (int % 10_000).abs();
    let formatted = format!("{}.{}", integer, format!("{:.4}", decimal));
    let trimmed = formatted
        .as_str()
        .trim_end_matches('0')
        .trim_end_matches('.');
    match trimmed.contains('.') {
        true => trimmed.to_string(),
        false => {
            format!("{}.0", trimmed)
        }
    }
}

fn serialize_int_to_float_str<S>(int: &i64, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let output = convert_int_to_float_string(&int);
    serializer.serialize_str(&output.as_str())
}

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
        deserialize_with = "deserialize_float_str_to_int",
        serialize_with = "serialize_int_to_float_str"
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
            convert_int_to_float_string(&self.amount)
        )
    }
}
