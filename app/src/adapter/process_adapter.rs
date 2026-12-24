// Copyright 2026 Alexandre Mahdhaoui
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::process::{Command, Stdio};

use anyhow::{anyhow, Context};
use wdc_core::port::{CommandRunner, PortError};

pub struct ProcessAdapter;

impl CommandRunner for ProcessAdapter {
    fn run(&self, argv: &[String]) -> Result<(), PortError> {
        let (bin, args) = argv.split_first().context("running an empty command")?;
        let out = Command::new(bin)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .with_context(|| format!("starting {bin}"))?;
        if !out.status.success() {
            return Err(anyhow!(
                "{bin} exited with {}: {}",
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            )
            .into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_successful_command_returns_ok() {
        assert!(ProcessAdapter.run(&argv(&["true"])).is_ok());
    }

    #[test]
    fn a_failing_command_reports_its_exit_status_and_stderr() {
        let err = ProcessAdapter
            .run(&argv(&["sh", "-c", "echo boom >&2; exit 3"]))
            .unwrap_err();
        assert_eq!(err.to_string(), "sh exited with exit status: 3: boom");
    }

    #[test]
    fn an_empty_command_is_refused() {
        assert!(ProcessAdapter.run(&[]).is_err());
    }
}
