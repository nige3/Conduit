use regex::Regex;
use serde_json::Value;
use crate::models::{DecisionEvaluateRequest, UserContext, DeviceContext, ResourceContext};

pub fn evaluate_policy(dsl: &str, context: &DecisionEvaluateRequest) -> Result<bool, String> {
    // Simple regex-based parser for expressions like:
    // allow(user.email == "user@example.com" && device.health_status == "healthy" && resource.name == "private-api")

    let allow_re = Regex::new(r"^allow\((.+)\)$").unwrap();
    let deny_re = Regex::new(r"^deny\((.+)\)$").unwrap();

    let expr = if let Some(caps) = allow_re.captures(dsl) {
        caps.get(1).unwrap().as_str()
    } else if let Some(caps) = deny_re.captures(dsl) {
        return Ok(false); // deny always false
    } else {
        return Err("Invalid DSL format".to_string());
    };

    // Split by && and evaluate each condition
    let conditions: Vec<&str> = expr.split("&&").map(|s| s.trim()).collect();
    for cond in conditions {
        if !evaluate_condition(cond, context)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn evaluate_condition(cond: &str, context: &DecisionEvaluateRequest) -> Result<bool, String> {
    // Simple equality checks like user.email == "value"
    let eq_re = Regex::new(r"^(\w+)\.(\w+)\s*==\s*["']([^"']+)["']$").unwrap();
    if let Some(caps) = eq_re.captures(cond) {
        let obj = caps.get(1).unwrap().as_str();
        let field = caps.get(2).unwrap().as_str();
        let value = caps.get(3).unwrap().as_str();

        match obj {
            "user" => match field {
                "email" => Ok(context.user.email == value),
                _ => Err(format!("Unknown user field: {}", field)),
            },
            "device" => match field {
                "health_status" => Ok(context.device.health_status == value),
                _ => Err(format!("Unknown device field: {}", field)),
            },
            "resource" => match field {
                "name" => Ok(context.resource.name == value),
                _ => Err(format!("Unknown resource field: {}", field)),
            },
            _ => Err(format!("Unknown object: {}", obj)),
        }
    } else {
        Err(format!("Unsupported condition: {}", cond))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_allow_policy() {
        let context = DecisionEvaluateRequest {
            user: UserContext { email: "user@example.com".to_string() },
            device: DeviceContext { id: "dev1".to_string(), health_status: "healthy".to_string() },
            resource: ResourceContext { name: "private-api".to_string(), address: "192.168.1.100".to_string(), port: 443 },
        };
        assert!(evaluate_policy("allow(user.email == \"user@example.com\" && device.health_status == \"healthy\" && resource.name == \"private-api\")", &context).unwrap());
    }

    #[test]
    fn test_deny_policy() {
        let context = DecisionEvaluateRequest {
            user: UserContext { email: "user@example.com".to_string() },
            device: DeviceContext { id: "dev1".to_string(), health_status: "healthy".to_string() },
            resource: ResourceContext { name: "private-api".to_string(), address: "192.168.1.100".to_string(), port: 443 },
        };
        assert!(!evaluate_policy("deny(true)", &context).unwrap());
    }
}