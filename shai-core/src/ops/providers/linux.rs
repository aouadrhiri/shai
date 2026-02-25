use crate::ops::types::{OpsReport, ServiceTarget, Signal};
use crate::tools::bash::policy::{BashPolicy, RiskClassification};
use tokio::process::Command;

async fn run_safe_check(policy: &BashPolicy, command: &str) -> Option<Signal> {
    if !matches!(policy.classify(command), RiskClassification::SafeReadonly) {
        return None;
    }

    let output = Command::new("bash")
        .arg("-lc")
        .arg(command)
        .output()
        .await
        .ok()?;
    let content = String::from_utf8_lossy(&output.stdout).trim().to_string();

    Some(Signal {
        check: command.to_string(),
        output: if content.is_empty() {
            String::from_utf8_lossy(&output.stderr).trim().to_string()
        } else {
            content
        },
    })
}

pub async fn doctor_linux(service: ServiceTarget, policy: &BashPolicy) -> OpsReport {
    let checks = match service {
        ServiceTarget::Linux => vec!["uname -a", "uptime", "free -m", "df -h", "ps aux"],
        ServiceTarget::Docker => vec!["docker ps", "docker info"],
        ServiceTarget::K8s => vec!["kubectl get nodes", "kubectl get pods -A"],
        ServiceTarget::Nginx => vec!["ps aux", "ss -lntp", "tail -n 50 /var/log/nginx/error.log"],
        ServiceTarget::Apache => vec![
            "ps aux",
            "ss -lntp",
            "tail -n 50 /var/log/apache2/error.log",
        ],
        ServiceTarget::Redis => vec!["ps aux", "ss -lntp"],
        ServiceTarget::Postgres => vec!["ps aux", "ss -lntp"],
        ServiceTarget::Mysql => vec!["ps aux", "ss -lntp"],
        _ => vec!["uname -a", "uptime", "df -h"],
    };

    let mut signals = Vec::new();
    let mut safe_checks = Vec::new();

    for check in checks {
        if let Some(signal) = run_safe_check(policy, check).await {
            safe_checks.push(check.to_string());
            signals.push(signal);
        }
    }

    OpsReport {
        summary: format!("Read-only diagnostics executed for {}", service.as_str()),
        service: service.as_str().to_string(),
        signals,
        likely_causes: vec![
            "Resource pressure (CPU/MEM/Disk)".to_string(),
            "Service process not healthy or not listening".to_string(),
            "Recent configuration drift".to_string(),
        ],
        safe_checks_executed: safe_checks,
        recommended_next_checks: vec![
            "Collect last 200 lines of service logs".to_string(),
            "Check dependency connectivity (DB/cache/upstream)".to_string(),
            "Validate service config syntax".to_string(),
        ],
        recommended_fixes: vec![
            "Prepare a change with dry-run or configtest before apply".to_string(),
            "If restart needed, schedule maintenance window and notify stakeholders".to_string(),
        ],
        risks: vec![
            "Applying restart/reload in production may cause short downtime".to_string(),
            "Config change without validation may worsen outage".to_string(),
        ],
        rollback_plan: vec![
            "Keep previous known-good configuration backup".to_string(),
            "Use service-specific rollback command/procedure".to_string(),
            "Monitor key SLOs after rollback".to_string(),
        ],
    }
}
