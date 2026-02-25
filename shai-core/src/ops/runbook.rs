use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Runbook {
    pub incident: String,
    pub steps: Vec<String>,
}

pub fn generate_runbook(incident: &str) -> Runbook {
    Runbook {
        incident: incident.to_string(),
        steps: vec![
            "1) Confirm scope/impact (users, regions, services) and timestamp the incident".to_string(),
            "2) Run read-only diagnostics first: health endpoints, process status, CPU/MEM/Disk, error logs".to_string(),
            "3) Correlate signals with recent changes (deployments, config changes, infra events)".to_string(),
            "4) Validate config with dry-run/configtest tools where applicable".to_string(),
            "5) Propose remediation with risk and rollback clearly documented".to_string(),
            "6) Execute impacting action only with explicit approval phrase and post-check metrics".to_string(),
            format!("7) For '{}' add service-specific deep checks (upstream/dependencies/queue/db locks)", incident),
        ],
    }
}
