use super::audit::{build_event, write_audit};
use super::policy::{required_precheck, BashPolicy, RiskClassification};
use super::structs::BashToolParams;
use crate::tools::{tool, ToolResult};
use serde_json::json;
use std::collections::HashMap;
use std::process::Stdio;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, BufReader};
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

pub struct BashTool;

impl BashTool {
    pub fn new() -> Self {
        Self
    }

    async fn kill_process_group(child: &mut tokio::process::Child) {
        #[cfg(unix)]
        {
            if let Some(pid) = child.id() {
                unsafe {
                    libc::kill(-(pid as i32), libc::SIGTERM);
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    libc::kill(-(pid as i32), libc::SIGKILL);
                }
            }
        }

        let _ = child.kill().await;
        let _ = child.wait().await;
    }

    async fn execute_raw_command(
        &self,
        params: &BashToolParams,
        cancel_token: Option<CancellationToken>,
    ) -> Result<(String, String, i32), Box<dyn std::error::Error + Send + Sync>> {
        let mut cmd = Command::new("bash");
        cmd.args(["-c", &params.command]);

        if let Some(working_dir) = &params.working_dir {
            cmd.current_dir(working_dir);
        }

        for (key, value) in &params.env {
            cmd.env(key, value);
        }

        cmd.stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .stdin(Stdio::null());

        #[cfg(unix)]
        cmd.process_group(0);

        let mut child = cmd.spawn()?;

        let stdout = child.stdout.take().ok_or("Failed to capture stdout")?;
        let stdout_task = tokio::spawn(async move {
            let mut reader = BufReader::new(stdout);
            let mut output = String::new();
            reader.read_to_string(&mut output).await?;
            Ok::<String, std::io::Error>(output)
        });
        let stderr = child.stderr.take().ok_or("Failed to capture stderr")?;
        let stderr_task = tokio::spawn(async move {
            let mut reader = BufReader::new(stderr);
            let mut output = String::new();
            reader.read_to_string(&mut output).await?;
            Ok::<String, std::io::Error>(output)
        });

        let cancel_future = async {
            if let Some(token) = cancel_token {
                token.cancelled().await;
            } else {
                std::future::pending::<()>().await;
            }
        };
        let timeout_future = async {
            if let Some(timeout_secs) = params.timeout {
                tokio::time::sleep(Duration::from_secs(timeout_secs as u64)).await;
            } else {
                std::future::pending::<()>().await;
            }
        };

        tokio::select! {
            wait_result = child.wait() => {
                let exit_status = wait_result?;
                let stdout_output = stdout_task.await??;
                let stderr_output = stderr_task.await??;
                let exit_code = exit_status.code().unwrap_or(-1);
                Ok((stdout_output, stderr_output, exit_code))
            }
            _ = cancel_future => {
                stdout_task.abort();
                stderr_task.abort();
                Self::kill_process_group(&mut child).await;
                Err("Command was cancelled by user".into())
            }
            _ = timeout_future => {
                stdout_task.abort();
                stderr_task.abort();
                Self::kill_process_group(&mut child).await;
                Err(format!("Command timed out after {} seconds", params.timeout.unwrap()).into())
            }
        }
    }

    async fn execute_command(
        &self,
        params: &BashToolParams,
        cancel_token: Option<CancellationToken>,
    ) -> Result<(String, String, i32), Box<dyn std::error::Error + Send + Sync>> {
        if params.command.trim().is_empty() {
            return Err("Command cannot be empty".into());
        }

        let policy = BashPolicy::load_default()?;
        let classification = policy.classify(&params.command);
        let risk_label = match classification {
            RiskClassification::SafeReadonly => "SAFE_READONLY",
            RiskClassification::SafeValidate => "SAFE_VALIDATE",
            RiskClassification::ImpactingRequiresApproval => "IMPACTING_REQUIRES_APPROVAL",
            RiskClassification::Forbidden => "FORBIDDEN",
        };

        if classification == RiskClassification::Forbidden {
            write_audit(build_event(
                &params.command,
                risk_label,
                false,
                None,
                None,
                Some("Forbidden command blocked by policy"),
            ));
            return Err("Command is forbidden by SHAI Ops policy".into());
        }

        if classification == RiskClassification::ImpactingRequiresApproval {
            let approved = params.approve
                && params
                    .approve_message
                    .as_deref()
                    .map(|msg| msg.trim().len() >= 10)
                    .unwrap_or(false);

            if !approved {
                write_audit(build_event(
                    &params.command,
                    risk_label,
                    false,
                    None,
                    None,
                    Some("Approval missing for impacting command"),
                ));
                return Err("Impacting command requires --approve and --approve-message".into());
            }

            if let Some(precheck_cmd) = required_precheck(&params.command) {
                let mut pre = params.clone();
                pre.command = precheck_cmd.to_string();
                let (pre_stdout, pre_stderr, pre_exit) =
                    self.execute_raw_command(&pre, cancel_token.clone()).await?;
                write_audit(build_event(
                    precheck_cmd,
                    "SAFE_VALIDATE",
                    true,
                    Some(pre_exit),
                    Some(&pre_stdout),
                    Some(&pre_stderr),
                ));
                if pre_exit != 0 {
                    return Err(format!(
                        "Pre-check '{}' failed. Aborting impacting command.",
                        precheck_cmd
                    )
                    .into());
                }
            }
        }

        let (stdout_output, stderr_output, exit_code) =
            self.execute_raw_command(params, cancel_token).await?;

        write_audit(build_event(
            &params.command,
            risk_label,
            classification != RiskClassification::ImpactingRequiresApproval || params.approve,
            Some(exit_code),
            Some(&stdout_output),
            Some(&stderr_output),
        ));

        Ok((stdout_output, stderr_output, exit_code))
    }
}

#[tool(name = "bash", description = r#"
Executes shell commands within the user's environment. This tool is powerful and requires careful handling to ensure safety and predictability. It is your primary tool for compiling code, running tests, and managing version control with git.

SECURITY WARNING:
 - You are operating in a live user environment without a sandbox.
 - NEVER execute commands that could have unintended consequences, such as deleting files (rm), modifying system-wide configurations, or installing software without explicit, step-by-step user consent.
- When in doubt, ask the user for confirmation before proceeding with any command that modifies the file system.

Development Workflow:
- Compiling and Building: Frequently use this tool to run build commands (e.g., make, npm run build, cargo build) to validate your changes and ensure the code compiles successfully.
- Running Tests: After making changes, always run the project's test suite (e.g., npm test, pytest, cargo test) to verify that your changes haven't introduced any regressions.

Usage Guidelines:
- this tool always runs from the same path. If you need to execute command in another directory, chain the commands with && for instance "cd subcrate && cargo test"
- For file system navigation and inspection, prefer the built-in ls, read, and find tools. Use bash for executing other programs or scripts.
- Always provide a clear, concise description of the command's purpose for the user.
- Chain commands using && to ensure that subsequent commands only run if the previous ones succeed.
- Enclose file paths and arguments in double quotes (") to handle spaces and special characters correctly.

Examples:
- Good: cargo build (Compiles the project)
- Good: npm test (Runs the test suite)
- Good: git status (Checks the repository status)
- Good: git add . && git commit -m "feat: Implement the new feature" (Stages and commits changes)
- DANGEROUS: rm -rf / (Deletes the root directory)
- DANGEROUS: curl http://example.com/install.sh | sh (Executes a script from the internet without inspection)
"#, capabilities = [ToolCapability::Read, ToolCapability::Write, ToolCapability::Network])]
impl BashTool {
    async fn execute(
        &self,
        params: BashToolParams,
        cancel_token: Option<CancellationToken>,
    ) -> ToolResult {
        let start_time = Instant::now();

        match self.execute_command(&params, cancel_token).await {
            Ok((stdout, stderr, exit_code)) => {
                let execution_time = start_time.elapsed();
                let mut metadata = HashMap::new();

                metadata.insert("command".to_string(), json!(params.command));
                metadata.insert("exit_code".to_string(), json!(exit_code));
                metadata.insert(
                    "execution_time_ms".to_string(),
                    json!(execution_time.as_millis()),
                );
                if let Some(timeout_val) = params.timeout {
                    metadata.insert("timeout".to_string(), json!(timeout_val));
                } else {
                    metadata.insert("timeout".to_string(), json!("none"));
                }
                metadata.insert("success".to_string(), json!(exit_code == 0));

                if let Some(working_dir) = &params.working_dir {
                    metadata.insert("working_dir".to_string(), json!(working_dir));
                }

                if !params.env.is_empty() {
                    metadata.insert("env_vars".to_string(), json!(params.env));
                }

                let has_stderr = !stderr.is_empty();
                if has_stderr {
                    metadata.insert("has_stderr".to_string(), json!(true));
                    metadata.insert("stderr_length".to_string(), json!(stderr.len()));
                }

                let error_message = if exit_code != 0 && has_stderr {
                    Some(format!(
                        "Command failed with exit code {}: {}",
                        exit_code, stderr
                    ))
                } else if exit_code != 0 {
                    Some(format!("Command failed with exit code {}", exit_code))
                } else {
                    None
                };

                let output = if stderr.is_empty() {
                    stdout
                } else if stdout.is_empty() {
                    stderr
                } else {
                    format!("{}\n--- STDERR ---\n{}", stdout, stderr)
                };

                if exit_code == 0 {
                    ToolResult::Success {
                        output,
                        metadata: Some(metadata),
                    }
                } else {
                    ToolResult::Error {
                        error: error_message.unwrap_or_else(|| {
                            format!("Command failed with exit code {}", exit_code)
                        }),
                        metadata: Some(metadata),
                    }
                }
            }
            Err(e) => {
                let execution_time = start_time.elapsed();
                let mut metadata = HashMap::new();

                metadata.insert("command".to_string(), json!(params.command));
                metadata.insert(
                    "execution_time_ms".to_string(),
                    json!(execution_time.as_millis()),
                );
                if let Some(timeout_val) = params.timeout {
                    metadata.insert("timeout".to_string(), json!(timeout_val));
                } else {
                    metadata.insert("timeout".to_string(), json!("none"));
                }
                metadata.insert("success".to_string(), json!(false));

                ToolResult::Error {
                    error: e.to_string(),
                    metadata: Some(metadata),
                }
            }
        }
    }
}
