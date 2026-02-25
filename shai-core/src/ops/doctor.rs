use crate::ops::providers::linux::doctor_linux;
use crate::ops::types::{OpsReport, ServiceTarget};
use crate::tools::bash::policy::BashPolicy;

pub async fn run_doctor(
    service: Option<ServiceTarget>,
) -> Result<OpsReport, Box<dyn std::error::Error>> {
    let policy = BashPolicy::load_default()?;
    let target = match service {
        Some(target) => target,
        None => detect_environment(),
    };

    Ok(doctor_linux(target, &policy).await)
}

fn detect_environment() -> ServiceTarget {
    if cfg!(target_os = "windows") {
        ServiceTarget::Windows
    } else if cfg!(target_os = "macos") {
        ServiceTarget::Macos
    } else {
        ServiceTarget::Linux
    }
}
