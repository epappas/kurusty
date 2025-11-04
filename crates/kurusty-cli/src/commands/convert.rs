use anyhow::Result;
use std::fs;
use std::path::PathBuf;

pub async fn json_to_yaml(input: Option<PathBuf>) -> Result<()> {
    let json_str = if let Some(path) = input {
        fs::read_to_string(path)?
    } else {
        use std::io::Read;
        let mut buffer = String::new();
        std::io::stdin().read_to_string(&mut buffer)?;
        buffer
    };

    let value: serde_json::Value = serde_json::from_str(&json_str)?;
    let yaml = serde_yaml::to_string(&value)?;

    println!("{}", yaml);

    Ok(())
}

pub async fn yaml_to_json(input: Option<PathBuf>) -> Result<()> {
    let yaml_str = if let Some(path) = input {
        fs::read_to_string(path)?
    } else {
        use std::io::Read;
        let mut buffer = String::new();
        std::io::stdin().read_to_string(&mut buffer)?;
        buffer
    };

    let value: serde_yaml::Value = serde_yaml::from_str(&yaml_str)?;
    let json = serde_json::to_string_pretty(&value)?;

    println!("{}", json);

    Ok(())
}
