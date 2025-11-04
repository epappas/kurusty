use crate::error::Result;
use serde::{Deserialize, Serialize};

pub fn to_json<T: Serialize>(value: &T) -> Result<String> {
    Ok(serde_json::to_string_pretty(value)?)
}

pub fn from_json<'a, T: Deserialize<'a>>(json: &'a str) -> Result<T> {
    Ok(serde_json::from_str(json)?)
}

pub fn to_yaml<T: Serialize>(value: &T) -> Result<String> {
    Ok(serde_yaml::to_string(value)?)
}

pub fn from_yaml<'a, T: Deserialize<'a>>(yaml: &'a str) -> Result<T> {
    Ok(serde_yaml::from_str(yaml)?)
}

pub fn convert_json_to_yaml(json: &str) -> Result<String> {
    let value: serde_json::Value = serde_json::from_str(json)?;
    Ok(serde_yaml::to_string(&value)?)
}

pub fn convert_yaml_to_json(yaml: &str) -> Result<String> {
    let value: serde_yaml::Value = serde_yaml::from_str(yaml)?;
    Ok(serde_json::to_string_pretty(&value)?)
}
