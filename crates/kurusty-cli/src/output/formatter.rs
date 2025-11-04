use anyhow;
use kube::api::DynamicObject;
use serde::Serialize;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq)]
pub enum OutputFormat {
    Yaml,
    Json,
    Table,
    Name,
    Wide,
}

impl FromStr for OutputFormat {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "yaml" | "yml" => Ok(OutputFormat::Yaml),
            "json" => Ok(OutputFormat::Json),
            "table" => Ok(OutputFormat::Table),
            "name" => Ok(OutputFormat::Name),
            "wide" => Ok(OutputFormat::Wide),
            _ => Err(anyhow::anyhow!("Unknown output format: {}", s)),
        }
    }
}

pub fn format_output<T: Serialize>(
    resource: &T,
    format: &OutputFormat,
    show_labels: bool,
) -> Result<String, anyhow::Error> {
    match format {
        OutputFormat::Json => {
            let json = serde_json::to_string_pretty(resource)?;
            Ok(json)
        }
        OutputFormat::Yaml => {
            let yaml = serde_yaml::to_string(resource)?;
            Ok(yaml)
        }
        OutputFormat::Table | OutputFormat::Name | OutputFormat::Wide => {
            let json_value = serde_json::to_value(resource)?;
            format_table(&json_value, format, show_labels)
        }
    }
}

pub fn format_list<T: Serialize>(
    items: &[T],
    format: &OutputFormat,
    show_labels: bool,
) -> Result<String, anyhow::Error> {
    match format {
        OutputFormat::Json => {
            let json = serde_json::to_string_pretty(items)?;
            Ok(json)
        }
        OutputFormat::Yaml => {
            let yaml = serde_yaml::to_string(items)?;
            Ok(yaml)
        }
        OutputFormat::Name => {
            let mut output = String::new();
            for item in items {
                let json_value = serde_json::to_value(item)?;
                if let Some(name) = extract_name(&json_value) {
                    output.push_str(&name);
                    output.push('\n');
                }
            }
            Ok(output)
        }
        OutputFormat::Table | OutputFormat::Wide => {
            let mut output = String::new();

            if items.is_empty() {
                return Ok("No resources found.\n".to_string());
            }

            let headers = if *format == OutputFormat::Wide {
                vec!["NAME", "AGE", "LABELS"]
            } else {
                vec!["NAME", "AGE"]
            };

            output.push_str(&format!("{:<30} {:<10}", headers[0], headers[1]));
            if show_labels || *format == OutputFormat::Wide {
                output.push_str(&format!(" {:<30}", "LABELS"));
            }
            output.push('\n');

            for item in items {
                let json_value = serde_json::to_value(item)?;
                let name = extract_name(&json_value).unwrap_or_else(|| "unknown".to_string());
                let age = extract_age(&json_value).unwrap_or_else(|| "unknown".to_string());

                output.push_str(&format!("{:<30} {:<10}", name, age));

                if show_labels || *format == OutputFormat::Wide {
                    let labels = extract_labels(&json_value);
                    output.push_str(&format!(" {:<30}", labels));
                }
                output.push('\n');
            }

            Ok(output)
        }
    }
}

fn format_table(
    json_value: &serde_json::Value,
    format: &OutputFormat,
    show_labels: bool,
) -> Result<String, anyhow::Error> {
    match format {
        OutputFormat::Name => {
            let name = extract_name(json_value).unwrap_or_else(|| "unknown".to_string());
            Ok(format!("{}\n", name))
        }
        OutputFormat::Table | OutputFormat::Wide => {
            let mut output = String::new();

            let headers = if *format == OutputFormat::Wide {
                vec!["NAME", "AGE", "LABELS"]
            } else {
                vec!["NAME", "AGE"]
            };

            output.push_str(&format!("{:<30} {:<10}", headers[0], headers[1]));
            if show_labels || *format == OutputFormat::Wide {
                output.push_str(&format!(" {:<30}", "LABELS"));
            }
            output.push('\n');

            let name = extract_name(json_value).unwrap_or_else(|| "unknown".to_string());
            let age = extract_age(json_value).unwrap_or_else(|| "unknown".to_string());

            output.push_str(&format!("{:<30} {:<10}", name, age));

            if show_labels || *format == OutputFormat::Wide {
                let labels = extract_labels(json_value);
                output.push_str(&format!(" {:<30}", labels));
            }
            output.push('\n');

            Ok(output)
        }
        _ => Ok(String::new()),
    }
}

fn extract_name(json_value: &serde_json::Value) -> Option<String> {
    json_value
        .get("metadata")
        .and_then(|m| m.get("name"))
        .and_then(|n| n.as_str())
        .map(|s| s.to_string())
}

fn extract_age(json_value: &serde_json::Value) -> Option<String> {
    json_value
        .get("metadata")
        .and_then(|m| m.get("creationTimestamp"))
        .and_then(|t| t.as_str())
        .and_then(|timestamp| {
            chrono::DateTime::parse_from_rfc3339(timestamp).ok()
        })
        .map(|created| {
            let now = chrono::Utc::now();
            let duration = now.signed_duration_since(created);

            let days = duration.num_days();
            if days > 0 {
                format!("{}d", days)
            } else {
                let hours = duration.num_hours();
                if hours > 0 {
                    format!("{}h", hours)
                } else {
                    let minutes = duration.num_minutes();
                    if minutes > 0 {
                        format!("{}m", minutes)
                    } else {
                        format!("{}s", duration.num_seconds())
                    }
                }
            }
        })
}

fn extract_labels(json_value: &serde_json::Value) -> String {
    json_value
        .get("metadata")
        .and_then(|m| m.get("labels"))
        .and_then(|l| l.as_object())
        .map(|labels| {
            labels
                .iter()
                .map(|(k, v)| format!("{}={}", k, v.as_str().unwrap_or("")))
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_else(|| "<none>".to_string())
}

pub fn format_dynamic_output(
    resource: &DynamicObject,
    format: &OutputFormat,
    show_labels: bool,
) -> Result<String, anyhow::Error> {
    format_output(resource, format, show_labels)
}

pub fn format_dynamic_list(
    items: &[DynamicObject],
    format: &OutputFormat,
    show_labels: bool,
) -> Result<String, anyhow::Error> {
    format_list(items, format, show_labels)
}
