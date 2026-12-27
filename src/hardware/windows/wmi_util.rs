use std::collections::HashMap;

use serde_json::Value;

pub fn connect(namespace: &str) -> Result<wmi::WMIConnection, wmi::WMIError> {
    wmi::WMIConnection::with_namespace_path(namespace)
}

pub fn query(con: &wmi::WMIConnection, wql: &str) -> Result<Vec<Value>, wmi::WMIError> {
    // WMI-rs chỉ deserialize đối tượng gốc thành struct hoặc map, không nhận
    // trực tiếp serde_json::Value. Mỗi dòng được chuyển thành JSON object.
    let rows: Vec<HashMap<String, Value>> = con.raw_query(wql)?;
    Ok(rows
        .into_iter()
        .map(|row| Value::Object(row.into_iter().collect()))
        .collect())
}

fn field<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    if let Some(v) = value.get(key) {
        return Some(v);
    }
    value
        .as_object()?
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v)
}

pub fn text(value: &Value, key: &str) -> Option<String> {
    let value = field(value, key)?;
    match value {
        Value::String(s) => Some(s.trim().trim_matches('\0').to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

pub fn u64_of(value: &Value, key: &str) -> Option<u64> {
    let v = field(value, key)?;
    v.as_u64()
        .or_else(|| v.as_i64().and_then(|n| u64::try_from(n).ok()))
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

pub fn i64_of(value: &Value, key: &str) -> Option<i64> {
    let v = field(value, key)?;
    v.as_i64()
        .or_else(|| v.as_u64().and_then(|n| i64::try_from(n).ok()))
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

pub fn bool_of(value: &Value, key: &str) -> Option<bool> {
    let v = field(value, key)?;
    v.as_bool()
        .or_else(|| v.as_u64().map(|n| n != 0))
        .or_else(|| v.as_str().map(|s| s.eq_ignore_ascii_case("true")))
}
