use chrono::Utc;
use serde::Serialize;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, Serialize)]
pub struct AuditEvent<'a> {
    pub timestamp: String,
    pub user: String,
    pub command: &'a str,
    pub risk: &'a str,
    pub approved: bool,
    pub exit_code: Option<i32>,
    pub stdout: Option<&'a str>,
    pub stderr: Option<&'a str>,
}

pub fn write_audit(event: AuditEvent<'_>) {
    let path = audit_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        if let Ok(line) = serde_json::to_string(&event) {
            let _ = writeln!(file, "{}", line);
        }
    }
}

fn audit_path() -> PathBuf {
    if let Ok(custom) = std::env::var("SHAI_OPS_AUDIT_LOG") {
        return PathBuf::from(custom);
    }

    let base = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join(".config/shai/audit/ops_audit.log")
}

pub fn build_event<'a>(
    command: &'a str,
    risk: &'a str,
    approved: bool,
    exit_code: Option<i32>,
    stdout: Option<&'a str>,
    stderr: Option<&'a str>,
) -> AuditEvent<'a> {
    AuditEvent {
        timestamp: Utc::now().to_rfc3339(),
        user: std::env::var("USER").unwrap_or_else(|_| "unknown".to_string()),
        command,
        risk,
        approved,
        exit_code,
        stdout,
        stderr,
    }
}
