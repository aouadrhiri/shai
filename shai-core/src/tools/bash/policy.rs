use regex::Regex;
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskClassification {
    SafeReadonly,
    SafeValidate,
    ImpactingRequiresApproval,
    Forbidden,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct OpsPolicyFile {
    #[serde(default)]
    pub deny: Vec<PolicyRule>,
    #[serde(default)]
    pub allow_readonly: AllowReadonly,
    #[serde(default)]
    pub allow_validate: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct AllowReadonly {
    #[serde(default)]
    pub linux: Vec<String>,
    #[serde(default)]
    pub windows_powershell: Vec<String>,
    #[serde(default)]
    pub kubernetes: Vec<String>,
    #[serde(default)]
    pub docker: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PolicyRule {
    pub r#match: RuleMatch,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct RuleMatch {
    pub cmd: String,
    #[serde(default)]
    pub flags_any: Vec<String>,
    #[serde(default)]
    pub targets_any: Vec<String>,
    #[serde(default)]
    pub args_any_contains: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct BashPolicy {
    pub file: OpsPolicyFile,
}

impl BashPolicy {
    pub fn load_default() -> Result<Self, Box<dyn std::error::Error>> {
        let policy_path = std::env::var("SHAI_OPS_POLICY_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("ops_policy.yaml"));

        if policy_path.exists() {
            let content = fs::read_to_string(policy_path)?;
            let file: OpsPolicyFile = serde_yaml::from_str(&content)?;
            Ok(Self { file })
        } else {
            Ok(Self {
                file: OpsPolicyFile::default(),
            })
        }
    }

    pub fn classify(&self, command: &str) -> RiskClassification {
        if self.matches_deny(command) || hard_forbidden(command) {
            return RiskClassification::Forbidden;
        }

        if self.matches_allow_readonly(command) {
            return RiskClassification::SafeReadonly;
        }

        if self
            .file
            .allow_validate
            .iter()
            .any(|rule| command.trim_start().starts_with(rule))
        {
            return RiskClassification::SafeValidate;
        }

        RiskClassification::ImpactingRequiresApproval
    }

    fn matches_deny(&self, command: &str) -> bool {
        let (cmd, args) = split_cmd(command);
        self.file.deny.iter().any(|rule| {
            let matcher = &rule.r#match;
            let cmd_match = Regex::new(&format!("^{}$", matcher.cmd))
                .ok()
                .map(|re| re.is_match(&cmd))
                .unwrap_or_else(|| matcher.cmd == cmd);

            if !cmd_match {
                return false;
            }

            let has_flag = matcher
                .flags_any
                .iter()
                .any(|f| args.iter().any(|a| a == f));
            let has_target = matcher
                .targets_any
                .iter()
                .any(|target| args.iter().any(|a| a == target));
            let has_contains = matcher
                .args_any_contains
                .iter()
                .any(|needle| args.iter().any(|a| a.contains(needle)));

            matcher.flags_any.is_empty()
                && matcher.targets_any.is_empty()
                && matcher.args_any_contains.is_empty()
                || has_flag
                || has_target
                || has_contains
        })
    }

    fn matches_allow_readonly(&self, command: &str) -> bool {
        let sets = [
            &self.file.allow_readonly.linux,
            &self.file.allow_readonly.windows_powershell,
            &self.file.allow_readonly.kubernetes,
            &self.file.allow_readonly.docker,
        ];

        sets.into_iter()
            .flatten()
            .any(|rule| command.trim_start().starts_with(rule))
    }
}

fn split_cmd(command: &str) -> (String, Vec<String>) {
    let parts: Vec<String> = command
        .split_whitespace()
        .map(|part| part.trim().to_string())
        .collect();

    if parts.is_empty() {
        return (String::new(), vec![]);
    }

    (parts[0].clone(), parts[1..].to_vec())
}

fn hard_forbidden(command: &str) -> bool {
    let forbidden = [
        "rm -rf /",
        "mkfs",
        "wipefs",
        "blkdiscard",
        "shutdown",
        "reboot",
        "poweroff",
    ];

    let normalized = command.to_ascii_lowercase();
    forbidden.iter().any(|item| normalized.contains(item))
}

pub fn required_precheck(command: &str) -> Option<&'static str> {
    let normalized = command.to_ascii_lowercase();
    if normalized.contains("nginx")
        && (normalized.contains("reload") || normalized.contains("restart"))
    {
        Some("nginx -t")
    } else if normalized.contains("apache") || normalized.contains("httpd") {
        if normalized.contains("reload") || normalized.contains("restart") {
            Some("apachectl configtest")
        } else {
            None
        }
    } else if normalized.contains("haproxy")
        && (normalized.contains("reload") || normalized.contains("restart"))
    {
        Some("haproxy -c")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_forbidden() {
        let policy = BashPolicy {
            file: OpsPolicyFile::default(),
        };
        assert_eq!(policy.classify("rm -rf /"), RiskClassification::Forbidden);
    }

    #[test]
    fn classify_impacting_default() {
        let policy = BashPolicy {
            file: OpsPolicyFile::default(),
        };
        assert_eq!(
            policy.classify("systemctl restart nginx"),
            RiskClassification::ImpactingRequiresApproval
        );
    }
}
