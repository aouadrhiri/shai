use super::runbook::generate_runbook;
use super::types::ServiceTarget;

#[test]
fn parse_service_target() {
    assert!(matches!(
        "linux".parse::<ServiceTarget>(),
        Ok(ServiceTarget::Linux)
    ));
    assert!("unknown".parse::<ServiceTarget>().is_err());
}

#[test]
fn generate_incident_runbook() {
    let rb = generate_runbook("502 bad gateway");
    assert!(rb.steps.len() >= 5);
    assert_eq!(rb.incident, "502 bad gateway");
}
