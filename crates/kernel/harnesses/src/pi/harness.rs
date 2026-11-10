//! Starting pi through the process runner and translating its stream.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread::{sleep, spawn};
use std::time::Duration;

use osq_core::event::Event;
use osq_kernel_config::{Config, Timeouts};
use osq_kernel_runners::{Harness, HarnessExit, StartError, StartRequest};

use super::preflight::{PiReady, resolve_pi_binary};
use super::{PiSettings, PiStreamState, pi_args, pi_line_events};
use crate::process::{
    FollowLimits, ProcessError, ProcessFiles, ProcessOutcome, ProcessRecord, ProcessSpec,
    ProcessWatch, follow_process, process_record_alive, read_process_record, run_process_detached,
    run_process_watched,
};

/// A counter that keeps each internal process record apart.
static NEXT_RECORD: AtomicU64 = AtomicU64::new(0);

/// The names pi reads for its model and credentials, in TypeScript's order.
const AGENT_ENV: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_OAUTH_TOKEN",
    "OPENAI_API_KEY",
    "AZURE_OPENAI_API_KEY",
    "AZURE_OPENAI_BASE_URL",
    "AZURE_OPENAI_RESOURCE_NAME",
    "AZURE_OPENAI_API_VERSION",
    "AZURE_OPENAI_DEPLOYMENT_NAME_MAP",
    "DEEPSEEK_API_KEY",
    "GEMINI_API_KEY",
    "GROQ_API_KEY",
    "CEREBRAS_API_KEY",
    "XAI_API_KEY",
    "FIREWORKS_API_KEY",
    "TOGETHER_API_KEY",
    "OPENROUTER_API_KEY",
    "AI_GATEWAY_API_KEY",
    "ZAI_API_KEY",
    "MISTRAL_API_KEY",
    "MINIMAX_API_KEY",
    "MOONSHOT_API_KEY",
    "OPENCODE_API_KEY",
    "KIMI_API_KEY",
    "PI_CODING_AGENT_DIR",
];

/// The stderr text that marks a missing pi credential.
const MISSING_KEY_MARKER: &str = "No API key found";

/// The provider named when the settings name none.
const DEFAULT_PROVIDER: &str = "default";

/// The error text used when a task run times out.
const TIMEOUT_ERROR: &str = "Task execution timed out";

/// The error text used when an adopted start names no files or record.
const ADOPT_ERROR: &str = "cannot adopt without output files and a process record";

/// The folder the kernel reads its process table from.
const PROC_ROOT: &str = "/proc";

/// Names the internal record used when the request names none.
fn internal_record() -> PathBuf {
    let number = NEXT_RECORD.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!(
        "osq-pi-{}-{number}.process.json",
        std::process::id()
    ))
}

/// Reads the process a settled start may stop, keeping an ended one for adoption.
fn settled_process(record: &Path, adopt: bool) -> Option<ProcessRecord> {
    let process = read_process_record(record)?;
    if adopt && !process_record_alive(Path::new(PROC_ROOT), &process) {
        return None;
    }
    Some(process)
}

/// Stops a pi group `kill_grace` after it settles, then kills it a grace later.
fn stop_settled_group(receiver: &Receiver<ProcessRecord>, kill_grace: Duration) {
    let Ok(record) = receiver.recv() else {
        return;
    };
    sleep(kill_grace);
    signal_group(record.pgid, "TERM");
    sleep(kill_grace);
    signal_group(record.pgid, "KILL");
}

/// Asks one whole process group to stop or die through `kill`.
fn signal_group(pgid: u32, name: &str) {
    let _ = Command::new("kill")
        .arg(format!("-{name}"))
        .arg("--")
        .arg(format!("-{pgid}"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// The pi adapter for the runners kernel's harness port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PiHarness {
    /// The pi program to start.
    bin: String,
    /// The provider, model and thinking pi runs with.
    settings: PiSettings,
    /// How long the runner waits after pi settles or exits.
    kill_grace: Duration,
    /// The version preflight read for this program, when it read one.
    version: Option<String>,
    /// How often a detached start reads the output files.
    output_poll: Duration,
}

impl PiHarness {
    /// Creates a harness that starts `bin` with `settings` and `kill_grace`.
    ///
    /// Implements: rust-harnesses/pi-harness
    #[must_use]
    pub fn new(bin: String, settings: PiSettings, kill_grace: Duration) -> Self {
        Self {
            bin,
            settings,
            kill_grace,
            version: None,
            output_poll: Timeouts::default().output_poll,
        }
    }

    /// Builds a harness from the loaded config and the caller's variables.
    ///
    /// Implements: rust-harnesses/pi-harness-from-config
    #[must_use]
    pub fn from_config(config: &Config, env: &BTreeMap<String, String>) -> Self {
        Self {
            bin: resolve_pi_binary(config.pi.bin.as_deref(), env),
            settings: PiSettings::from_config(&config.pi),
            kill_grace: config.timeouts.harness_kill_grace,
            version: None,
            output_poll: config.timeouts.output_poll,
        }
    }

    /// Returns this harness carrying the version `ready` read, when it read one.
    ///
    /// Implements: rust-harnesses/pi-harness
    #[must_use]
    pub fn with_preflight(mut self, ready: &PiReady) -> Self {
        self.version = if ready.version.trim().is_empty() {
            None
        } else {
            Some(ready.version.clone())
        };
        self
    }

    /// Builds the settings for one start, preferring the request's model.
    ///
    /// Implements: rust-harnesses/pi-harness
    fn start_settings(&self, request: &StartRequest) -> PiSettings {
        PiSettings {
            provider: self.settings.provider.clone(),
            model: request
                .model
                .clone()
                .or_else(|| self.settings.model.clone()),
            thinking: self.settings.thinking.clone(),
        }
    }

    /// Names the error a stalled start gives, with the stall in whole seconds.
    fn stall_error(stall: Duration) -> String {
        format!("stalled: no output for {} seconds", stall.as_secs())
    }

    /// Builds the process request for one pi start.
    ///
    /// Implements: rust-harnesses/pi-harness
    fn process_spec(&self, request: &StartRequest) -> ProcessSpec {
        ProcessSpec {
            program: self.bin.clone(),
            args: pi_args(&self.start_settings(request), &request.prompt),
            cwd: request.cwd.clone(),
            env: request.env.clone(),
            timeout: request.timeout,
            kill_grace: self.kill_grace,
        }
    }

    /// Describes why a start that did not settle failed, in TypeScript's order.
    ///
    /// Implements: rust-harnesses/pi-harness
    fn failure(&self, outcome: &ProcessOutcome, settled: bool) -> Option<String> {
        if settled || outcome.exit_code == 0 {
            return None;
        }
        if outcome.stderr.contains(MISSING_KEY_MARKER) {
            let provider = self
                .settings
                .provider
                .as_deref()
                .map(str::trim)
                .filter(|provider| !provider.is_empty())
                .unwrap_or(DEFAULT_PROVIDER);
            return Some(format!(
                "{}\nPi credentials are missing. Run: pi auth check --provider {provider}",
                outcome.stderr.trim()
            ));
        }
        if outcome.timed_out {
            return Some(TIMEOUT_ERROR.to_owned());
        }
        if outcome.stderr.trim().is_empty() {
            None
        } else {
            Some(outcome.stderr.clone())
        }
    }

    /// Runs one pi start through the path the request's output and adopt pick.
    fn run_pi(
        &self,
        request: &StartRequest,
        record: &Path,
        adopt: bool,
        on_line: &mut dyn FnMut(&str),
    ) -> Result<ProcessOutcome, ProcessError> {
        let spec = self.process_spec(request);
        let watch = ProcessWatch {
            stall: request.stall,
            record: Some(record.to_path_buf()),
        };
        if adopt {
            let output = request
                .output
                .as_deref()
                .expect("adopt was checked to name output files");
            let files = ProcessFiles::at(output);
            let limits = FollowLimits {
                timeout: request.timeout,
                stall: request.stall,
                kill_grace: self.kill_grace,
                poll: self.output_poll,
            };
            Ok(follow_process(&files, record, &limits, on_line))
        } else if let Some(output) = &request.output {
            let files = ProcessFiles::at(output);
            run_process_detached(&spec, &files, &watch, self.output_poll, on_line)
        } else {
            run_process_watched(&spec, &watch, on_line)
        }
    }
}

impl Harness for PiHarness {
    /// Returns the names pi reads for its model and credentials.
    ///
    /// Implements: rust-harnesses/pi-harness
    fn agent_env(&self) -> Vec<String> {
        AGENT_ENV.iter().map(|name| (*name).to_owned()).collect()
    }

    /// Returns the version preflight read for the program, when it read one.
    ///
    /// Implements: rust-harnesses/pi-harness
    fn harness_version(&self) -> Option<String> {
        self.version.clone()
    }

    /// Starts one pi task and gives each translated stdout line to `on_event`.
    ///
    /// Implements: rust-harnesses/pi-harness
    /// Implements: rust-harnesses/pi-stall
    /// Implements: rust-harnesses/pi-output-files
    fn start(
        &mut self,
        request: &StartRequest,
        on_event: &mut dyn FnMut(Event),
    ) -> Result<HarnessExit, StartError> {
        let adopt = request.adopt;
        if adopt && (request.output.is_none() || request.record.is_none()) {
            return Err(StartError {
                message: ADOPT_ERROR.to_owned(),
            });
        }
        let mut state = PiStreamState::default();
        let project_root = request.cwd.to_string_lossy().into_owned();
        let record = request.record.clone().unwrap_or_else(internal_record);
        let (settle_sender, settle_receiver) = channel();
        let kill_grace = self.kill_grace;
        let settle_stop = spawn(move || stop_settled_group(&settle_receiver, kill_grace));
        let mut settle_sender = Some(settle_sender);
        let mut on_line = |line: &str| {
            for event in pi_line_events(line, &project_root, &mut state) {
                on_event(event);
            }
            if state.settled()
                && let Some(sender) = settle_sender.take()
                && let Some(process) = settled_process(&record, adopt)
            {
                let _ = sender.send(process);
            }
        };
        let outcome = self.run_pi(request, &record, adopt, &mut on_line);
        drop(on_line);
        drop(settle_sender);
        let _ = settle_stop.join();
        match outcome {
            Err(error) => Err(StartError {
                message: error.to_string(),
            }),
            Ok(outcome) => {
                let settled = state.settled();
                let stalled = outcome.stalled;
                let error = if stalled {
                    Some(Self::stall_error(request.stall.unwrap_or_default()))
                } else {
                    self.failure(&outcome, settled)
                };
                if settled {
                    Ok(HarnessExit {
                        exit_code: 0,
                        timed_out: false,
                        stalled: false,
                        error,
                    })
                } else {
                    Ok(HarnessExit {
                        exit_code: outcome.exit_code,
                        timed_out: outcome.timed_out || stalled,
                        stalled,
                        error,
                    })
                }
            }
        }
    }
}
