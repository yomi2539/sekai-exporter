//! Strict reads of stored profile fields, without runtime defaults.

use sekai_convert::{ConvertError, PPtr, Value};

pub(super) fn malformed(message: impl Into<String>) -> ConvertError {
    ConvertError::new("malformed", message)
}
pub(super) fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, ConvertError> {
    value
        .get(name)
        .ok_or_else(|| malformed(format!("profile field {name} is absent")))
}
pub(super) fn array<'a>(value: &'a Value, name: &str) -> Result<&'a [Value], ConvertError> {
    field(value, name)?
        .as_array()
        .ok_or_else(|| malformed(format!("{name} is not an array")))
}
pub(super) fn string<'a>(value: &'a Value, name: &str) -> Result<&'a str, ConvertError> {
    field(value, name)?
        .as_str()
        .ok_or_else(|| malformed(format!("{name} is not a string")))
}
pub(super) fn integer(value: &Value, name: &str) -> Result<i64, ConvertError> {
    field(value, name)?
        .as_i64()
        .ok_or_else(|| malformed(format!("{name} is not an integer")))
}
pub(super) fn optional_integer(value: &Value, name: &str) -> Result<Option<i64>, ConvertError> {
    value.get(name).map(|_| integer(value, name)).transpose()
}
pub(super) fn number(value: &Value, name: &str) -> Result<f32, ConvertError> {
    field(value, name)?
        .as_f64()
        .map(|v| v as f32)
        .ok_or_else(|| malformed(format!("{name} is not a number")))
}
pub(super) fn reference(value: &Value, name: &str) -> Result<PPtr, ConvertError> {
    field(value, name)?
        .as_pptr()
        .ok_or_else(|| malformed(format!("{name} is not a pointer")))
}
pub(super) fn flag(value: &Value, name: &str) -> Result<bool, ConvertError> {
    let value = field(value, name)?;
    value
        .as_bool()
        .or_else(|| value.as_i64().map(|v| v != 0))
        .or_else(|| value.as_u64().map(|v| v != 0))
        .ok_or_else(|| malformed(format!("{name} is not an enabled flag")))
}
pub(super) fn vector<const N: usize>(
    value: &Value,
    names: [&str; N],
) -> Result<[f32; N], ConvertError> {
    let mut result = [0.; N];
    for (slot, name) in result.iter_mut().zip(names) {
        *slot = number(value, name)?;
    }
    Ok(result)
}
pub(super) fn strings(value: &Value, name: &str) -> Result<Vec<String>, ConvertError> {
    array(value, name)?
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_owned)
                .ok_or_else(|| malformed(format!("{name} contains a non-string")))
        })
        .collect()
}
pub(super) fn pairs<'a>(
    value: &'a Value,
    name: &str,
) -> Result<&'a [(Value, Value)], ConvertError> {
    field(value, name)?
        .as_map()
        .ok_or_else(|| malformed(format!("{name} is not a property map")))
}
