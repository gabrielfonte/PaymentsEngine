use serde::{Deserialize, Deserializer, Serializer, de};

const MONEY_SCALE: i64 = 10_000;

fn parse_money(value: &str) -> Result<i64, String> {
    let (whole, fractional) = match value.split_once('.') {
        Some((whole, fractional)) if !fractional.contains('.') => (whole, fractional),
        Some(_) => return Err(format!("invalid monetary amount: {value}")),
        None => (value, ""),
    };

    if whole.is_empty()
        || !whole.bytes().all(|byte| byte.is_ascii_digit())
        || !fractional.bytes().all(|byte| byte.is_ascii_digit())
        || fractional.len() > 4
    {
        return Err(format!("invalid monetary amount: {value}"));
    }

    let whole = whole
        .parse::<i64>()
        .map_err(|_| format!("monetary amount is out of range: {value}"))?;
    let fraction = if fractional.is_empty() {
        0
    } else {
        let padded = format!("{fractional:0<4}");
        padded
            .parse::<i64>()
            .map_err(|_| format!("invalid monetary amount: {value}"))?
    };

    whole
        .checked_mul(MONEY_SCALE)
        .and_then(|whole| whole.checked_add(fraction))
        .ok_or_else(|| format!("monetary amount is out of range: {value}"))
}

pub fn deserialize_float_str_to_int<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    let s: &str = Deserialize::deserialize(deserializer)?;
    parse_money(s).map_err(de::Error::custom)
}

pub fn deserialize_float_str_to_optional_int<'de, D>(
    deserializer: D,
) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Option<&str> = Option::deserialize(deserializer)?;
    if let Some(s) = s {
        if s == "None" || s.is_empty() {
            return Ok(None);
        }
        parse_money(s).map(Some).map_err(de::Error::custom)
    } else {
        Ok(None)
    }
}

pub fn convert_int_to_float_string(int: &i64) -> String {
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

pub fn convert_optional_int_to_float_string(int: &Option<i64>) -> String {
    match int {
        Some(value) => convert_int_to_float_string(value),
        None => "None".to_string(),
    }
}

pub fn serialize_int_to_float_str<S>(int: &i64, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let output = convert_int_to_float_string(&int);
    serializer.serialize_str(&output.as_str())
}

pub fn serialize_optional_int_to_float_str<S>(
    int: &Option<i64>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let output = convert_optional_int_to_float_string(&int);
    serializer.serialize_str(&output.as_str())
}
