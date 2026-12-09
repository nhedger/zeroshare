use std::fmt;
use std::str::FromStr;

use serde_json::Value;

/// A claim that a provider's profile must have for its user to sign in, such as
/// `groups=file-sharing,admins`: the `groups` claim must be one of the values, or a list holding one
/// of them. A dotted name reads a nested claim, such as Keycloak's `realm_access.roles`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequiredClaim {
    path: Vec<String>,
    values: Vec<String>,
}

impl RequiredClaim {
    /// Whether a profile's claims, as the provider sent them, satisfy the rule.
    pub fn allows(&self, claims: &Value) -> bool {
        let claim = self.path.iter().try_fold(claims, |value, key| value.get(key));
        let matches = |value: &Value| {
            value
                .as_str()
                .is_some_and(|value| self.values.iter().any(|wanted| wanted == value))
        };

        match claim {
            Some(Value::Array(items)) => items.iter().any(matches),
            Some(value) => matches(value),
            None => false,
        }
    }
}

#[derive(Debug)]
pub struct ParseRequiredClaimError;

impl fmt::Display for ParseRequiredClaimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected a claim and its allowed values, such as `groups=file-sharing,admins`")
    }
}

impl std::error::Error for ParseRequiredClaimError {}

impl FromStr for RequiredClaim {
    type Err = ParseRequiredClaimError;

    fn from_str(rule: &str) -> Result<Self, Self::Err> {
        let (name, values) = rule.split_once('=').ok_or(ParseRequiredClaimError)?;
        let path: Vec<String> = name.trim().split('.').map(str::to_owned).collect();
        let values: Vec<String> = values
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .collect();
        if path.iter().any(String::is_empty) || values.is_empty() {
            return Err(ParseRequiredClaimError);
        }

        Ok(Self { path, values })
    }
}

/// Extra scopes to ask a provider for, separated by spaces or commas, such as `groups`.
pub fn scopes(list: Option<&str>) -> Vec<String> {
    list.unwrap_or_default()
        .split([' ', ','])
        .filter(|scope| !scope.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn rule(text: &str) -> RequiredClaim {
        text.parse().unwrap()
    }

    #[test]
    fn a_list_claim_must_hold_one_of_the_values() {
        let rule = rule("groups = file-sharing, admins");

        assert!(rule.allows(&json!({ "groups": ["staff", "admins"] })));
        assert!(!rule.allows(&json!({ "groups": ["staff"] })));
        assert!(!rule.allows(&json!({ "groups": [] })));
        assert!(!rule.allows(&json!({})));
    }

    #[test]
    fn a_single_claim_must_be_one_of_the_values() {
        assert!(rule("role=admin").allows(&json!({ "role": "admin" })));
        assert!(!rule("role=admin").allows(&json!({ "role": "Admin" })));
        assert!(!rule("role=admin").allows(&json!({ "role": ["administrator"] })));
    }

    #[test]
    fn dotted_names_read_nested_claims() {
        let rule = rule("realm_access.roles=zeroshare");

        assert!(rule.allows(&json!({ "realm_access": { "roles": ["zeroshare"] } })));
        assert!(!rule.allows(&json!({ "realm_access": { "roles": ["other"] } })));
    }

    #[test]
    fn rules_need_a_claim_and_a_value() {
        for invalid in ["groups", "groups=", "=admins", "groups.=admins", " = , "] {
            assert!(invalid.parse::<RequiredClaim>().is_err(), "{invalid}");
        }
    }

    #[test]
    fn scopes_split_on_spaces_or_commas() {
        assert_eq!(
            scopes(Some("groups, offline_access  roles")),
            ["groups", "offline_access", "roles"]
        );
        assert!(scopes(None).is_empty());
    }
}
