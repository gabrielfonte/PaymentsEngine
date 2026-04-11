use serde::{Deserialize, Deserializer, Serializer, de};

pub fn deserialize_float_str_to_int<'de, D>(deserializer: D) -> Result<i64, D::Error>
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
        let parts: Vec<&str> = s.split('.').collect();
        let integer: i64 = parts[0].parse().map_err(de::Error::custom)?;
        let decimal_str = parts.get(1).unwrap_or(&"0");
        let decimal_raw = format!("{:0<4}", decimal_str);
        let decimal_part: i64 = decimal_raw[..4].parse().map_err(de::Error::custom)?;
        Ok(Some(integer * 10_000 + decimal_part))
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
