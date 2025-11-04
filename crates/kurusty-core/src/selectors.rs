use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub enum SelectorOperator {
    Equals,
    NotEquals,
    In,
    NotIn,
    Exists,
    DoesNotExist,
}

#[derive(Debug, Clone)]
pub struct Requirement {
    pub key: String,
    pub operator: SelectorOperator,
    pub values: Vec<String>,
}

impl Requirement {
    pub fn new(key: String, operator: SelectorOperator, values: Vec<String>) -> Self {
        Self {
            key,
            operator,
            values,
        }
    }

    pub fn matches(&self, labels: &BTreeMap<String, String>) -> bool {
        match self.operator {
            SelectorOperator::Equals => {
                if self.values.is_empty() {
                    return false;
                }
                labels.get(&self.key).is_some_and(|v| v == &self.values[0])
            }
            SelectorOperator::NotEquals => {
                if self.values.is_empty() {
                    return false;
                }
                labels.get(&self.key).is_none_or(|v| v != &self.values[0])
            }
            SelectorOperator::In => labels
                .get(&self.key)
                .is_some_and(|v| self.values.contains(v)),
            SelectorOperator::NotIn => labels
                .get(&self.key)
                .is_none_or(|v| !self.values.contains(v)),
            SelectorOperator::Exists => labels.contains_key(&self.key),
            SelectorOperator::DoesNotExist => !labels.contains_key(&self.key),
        }
    }
}

#[derive(Debug, Clone)]
pub struct LabelSelector {
    requirements: Vec<Requirement>,
}

impl LabelSelector {
    pub fn new() -> Self {
        Self {
            requirements: Vec::new(),
        }
    }

    pub fn add_requirement(&mut self, requirement: Requirement) {
        self.requirements.push(requirement);
    }

    pub fn matches(&self, labels: &BTreeMap<String, String>) -> bool {
        self.requirements.iter().all(|req| req.matches(labels))
    }

    pub fn parse(selector: &str) -> Result<Self, String> {
        let mut label_selector = Self::new();

        if selector.is_empty() {
            return Ok(label_selector);
        }

        let mut parts = Vec::new();
        let mut current = String::new();
        let mut in_parens = false;

        for ch in selector.chars() {
            match ch {
                '(' => {
                    in_parens = true;
                    current.push(ch);
                }
                ')' => {
                    in_parens = false;
                    current.push(ch);
                }
                ',' if !in_parens => {
                    parts.push(current.trim().to_string());
                    current.clear();
                }
                _ => current.push(ch),
            }
        }
        if !current.is_empty() {
            parts.push(current.trim().to_string());
        }

        for part in parts {
            let part = part.trim();

            if part.contains('=') && !part.contains("==") && !part.contains("!=") && !part.contains(" in ") && !part.contains(" notin ") {
                let parts: Vec<&str> = part.splitn(2, '=').collect();
                if parts.len() == 2 {
                    label_selector.add_requirement(Requirement::new(
                        parts[0].to_string(),
                        SelectorOperator::Equals,
                        vec![parts[1].to_string()],
                    ));
                }
            } else if part.contains("!=") {
                let parts: Vec<&str> = part.splitn(2, "!=").collect();
                if parts.len() == 2 {
                    label_selector.add_requirement(Requirement::new(
                        parts[0].to_string(),
                        SelectorOperator::NotEquals,
                        vec![parts[1].to_string()],
                    ));
                }
            } else if part.contains(" in ") {
                let parts: Vec<&str> = part.splitn(2, " in ").collect();
                if parts.len() == 2 {
                    let values: Vec<String> = parts[1]
                        .trim_start_matches('(')
                        .trim_end_matches(')')
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .collect();
                    label_selector.add_requirement(Requirement::new(
                        parts[0].to_string(),
                        SelectorOperator::In,
                        values,
                    ));
                }
            } else if part.contains(" notin ") {
                let parts: Vec<&str> = part.splitn(2, " notin ").collect();
                if parts.len() == 2 {
                    let values: Vec<String> = parts[1]
                        .trim_start_matches('(')
                        .trim_end_matches(')')
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .collect();
                    label_selector.add_requirement(Requirement::new(
                        parts[0].to_string(),
                        SelectorOperator::NotIn,
                        values,
                    ));
                }
            } else if part.starts_with('!') {
                label_selector.add_requirement(Requirement::new(
                    part[1..].to_string(),
                    SelectorOperator::DoesNotExist,
                    vec![],
                ));
            } else {
                label_selector.add_requirement(Requirement::new(
                    part.to_string(),
                    SelectorOperator::Exists,
                    vec![],
                ));
            }
        }

        Ok(label_selector)
    }
}

impl Default for LabelSelector {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct FieldSelector {
    pub field: String,
    pub value: String,
    pub operator: FieldOperator,
}

#[derive(Debug, Clone)]
pub enum FieldOperator {
    Equals,
    NotEquals,
}

impl FieldSelector {
    pub fn new(field: String, operator: FieldOperator, value: String) -> Self {
        Self {
            field,
            value,
            operator,
        }
    }

    pub fn parse(selector: &str) -> Result<Vec<Self>, String> {
        let mut selectors = Vec::new();

        for part in selector.split(',') {
            let part = part.trim();

            if part.contains("!=") {
                let parts: Vec<&str> = part.splitn(2, "!=").collect();
                if parts.len() == 2 {
                    selectors.push(FieldSelector::new(
                        parts[0].to_string(),
                        FieldOperator::NotEquals,
                        parts[1].to_string(),
                    ));
                }
            } else if part.contains('=') {
                let parts: Vec<&str> = part.splitn(2, '=').collect();
                if parts.len() == 2 {
                    selectors.push(FieldSelector::new(
                        parts[0].to_string(),
                        FieldOperator::Equals,
                        parts[1].to_string(),
                    ));
                }
            }
        }

        Ok(selectors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_label_selector_equals() {
        let mut labels = BTreeMap::new();
        labels.insert("app".to_string(), "myapp".to_string());

        let selector = LabelSelector::parse("app=myapp").unwrap();
        assert!(selector.matches(&labels));

        let selector = LabelSelector::parse("app=other").unwrap();
        assert!(!selector.matches(&labels));
    }

    #[test]
    fn test_label_selector_exists() {
        let mut labels = BTreeMap::new();
        labels.insert("app".to_string(), "myapp".to_string());

        let selector = LabelSelector::parse("app").unwrap();
        assert!(selector.matches(&labels));

        let selector = LabelSelector::parse("!missing").unwrap();
        assert!(selector.matches(&labels));
    }

    #[test]
    fn test_label_selector_in() {
        let mut labels = BTreeMap::new();
        labels.insert("env".to_string(), "prod".to_string());

        let selector = LabelSelector::parse("env in (prod,staging)").unwrap();
        assert!(selector.matches(&labels));

        let selector = LabelSelector::parse("env notin (dev,test)").unwrap();
        assert!(selector.matches(&labels));
    }
}
