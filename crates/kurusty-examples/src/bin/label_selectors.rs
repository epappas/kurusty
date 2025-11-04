use kurusty_core::selectors::LabelSelector;
use kurusty_core::Result;
use std::collections::BTreeMap;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let mut labels = BTreeMap::new();
    labels.insert("app".to_string(), "myapp".to_string());
    labels.insert("env".to_string(), "prod".to_string());
    labels.insert("tier".to_string(), "frontend".to_string());

    tracing::info!("Testing label selectors");

    let test_selectors = vec![
        "app=myapp",
        "app=other",
        "env=prod,tier=frontend",
        "app=myapp,env=dev",
        "env in (prod,staging)",
        "env notin (dev,test)",
        "!missing",
        "app",
    ];

    for selector_str in test_selectors {
        let selector = LabelSelector::parse(selector_str)
            .map_err(kurusty_core::KurustyError::Config)?;

        let matches = selector.matches(&labels);
        tracing::info!(
            "Selector '{}' matches: {}",
            selector_str,
            matches
        );
    }

    Ok(())
}
