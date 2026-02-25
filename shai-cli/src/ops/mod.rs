use clap::Subcommand;
use shai_core::ops::doctor::run_doctor;
use shai_core::ops::runbook::generate_runbook;
use shai_core::ops::types::ServiceTarget;

#[derive(Subcommand)]
pub enum OpsCommand {
    /// Run read-only diagnostics
    Doctor {
        /// Optional service scope (linux, docker, k8s, nginx, redis...)
        #[arg(long)]
        service: Option<String>,
        /// Print output as JSON
        #[arg(long)]
        json: bool,
    },
    /// Generate a troubleshooting runbook
    Runbook {
        /// Incident summary
        #[arg(long)]
        incident: String,
        /// Print output as JSON
        #[arg(long)]
        json: bool,
    },
}

pub async fn handle_ops_command(command: OpsCommand) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        OpsCommand::Doctor { service, json } => {
            let parsed_service = service
                .as_deref()
                .map(str::parse::<ServiceTarget>)
                .transpose()?;

            let report = run_doctor(parsed_service).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("Summary: {}", report.summary);
                println!("Service: {}", report.service);
                println!("\nSignals:");
                for signal in &report.signals {
                    println!("- {}\n  {}", signal.check, signal.output);
                }
                println!("\nLikely causes:");
                for item in &report.likely_causes {
                    println!("- {}", item);
                }
                println!("\nSafe checks executed:");
                for item in &report.safe_checks_executed {
                    println!("- {}", item);
                }
                println!("\nRecommended next checks:");
                for item in &report.recommended_next_checks {
                    println!("- {}", item);
                }
                println!("\nRecommended fixes (not executed):");
                for item in &report.recommended_fixes {
                    println!("- {}", item);
                }
                println!("\nRisks:");
                for item in &report.risks {
                    println!("- {}", item);
                }
                println!("\nRollback plan:");
                for item in &report.rollback_plan {
                    println!("- {}", item);
                }
            }
        }
        OpsCommand::Runbook { incident, json } => {
            let runbook = generate_runbook(&incident);
            if json {
                println!("{}", serde_json::to_string_pretty(&runbook)?);
            } else {
                println!("Runbook for incident: {}\n", runbook.incident);
                for step in runbook.steps {
                    println!("{}", step);
                }
            }
        }
    }

    Ok(())
}
