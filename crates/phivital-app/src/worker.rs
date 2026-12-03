//! Disposable workers are always children of this executable, addressed by owned handles.
use phivital_core::*;
use phivital_engine::policy::Action;
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Witness {
    pub tick: u64,
    pub state: String,
    pub checkpoint: Option<u64>,
    pub reserved_bytes: usize,
    pub quarantined: bool,
    pub command_id: String,
}
#[derive(Serialize, Deserialize)]
struct Control {
    command: String,
    id: String,
}
pub struct OwnedWorker {
    pub scope: String,
    child: Child,
    input: ChildStdin,
    output: Receiver<Witness>,
    pub witness: Witness,
    pub generation: u64,
    pub last_progress: u64,
}
impl OwnedWorker {
    pub fn spawn(scope: String, generation: u64) -> Result<Self> {
        identifier(&scope)?;
        let executable = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut child = Command::new(executable)
            .env_clear()
            .arg("__worker")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let input = child.stdin.take().ok_or("worker stdin missing")?;
        let stdout = child.stdout.take().ok_or("worker stdout missing")?;
        let (tx, output) = mpsc::sync_channel(16);
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if line.len() > 4096 {
                    break;
                }
                let Ok(w) = serde_json::from_str::<Witness>(&line) else {
                    break;
                };
                if tx.send(w).is_err() {
                    break;
                }
            }
        });
        let witness = output.recv_timeout(Duration::from_secs(2)).map_err(|e| {
            let _ = child.kill();
            let _ = child.wait();
            format!("worker startup witness failed: {e}")
        })?;
        Ok(Self {
            scope,
            child,
            input,
            output,
            witness,
            generation,
            last_progress: 0,
        })
    }
    pub fn poll(&mut self) {
        for w in self.output.try_iter() {
            self.witness = w;
        }
    }
    fn command(&mut self, command: &str, id: &str) -> Result<Witness> {
        self.poll();
        let c = serde_json::to_string(&Control {
            command: command.into(),
            id: id.into(),
        })
        .map_err(|e| e.to_string())?;
        writeln!(self.input, "{c}")
            .and_then(|_| self.input.flush())
            .map_err(|e| e.to_string())?;
        let until = Instant::now() + Duration::from_secs(2);
        while Instant::now() < until {
            if let Ok(w) = self.output.recv_timeout(Duration::from_millis(100)) {
                self.witness = w.clone();
                if w.command_id == id {
                    return Ok(w);
                }
            }
        }
        Err("worker command postcondition timed out".into())
    }
    pub fn stall(&mut self, id: &str) -> Result<()> {
        self.command("STALL", id)?;
        Ok(())
    }
    pub fn intervene(&mut self, action: Action, id: &str) -> Result<(u64, u64, bool)> {
        self.poll();
        let before = self.witness.tick;
        if action == Action::Restart {
            if self.child.try_wait().map_err(|e| e.to_string())?.is_none() {
                self.child.kill().map_err(|e| e.to_string())?;
                self.child.wait().map_err(|e| e.to_string())?;
            }
            let next = Self::spawn(self.scope.clone(), self.generation + 1)?;
            *self = next;
            let w = self.command("RESUME", id)?;
            return Ok((before, w.tick, w.state == "RUNNING"));
        }
        if action == Action::HumanReview {
            return Ok((before, before, false));
        }
        if action == Action::Shutdown {
            let _ = self.command("STOP", id);
            let until = Instant::now() + Duration::from_secs(2);
            while Instant::now() < until {
                if self.child.try_wait().map_err(|e| e.to_string())?.is_some() {
                    return Ok((before, self.witness.tick, true));
                }
                thread::sleep(Duration::from_millis(20));
            }
            return Err("owned worker did not exit".into());
        }
        let command = match action {
            Action::BoundedRetry | Action::Reconnect => "RESUME",
            Action::Backoff => "BACKOFF",
            Action::ReduceWorkload => "SLOW",
            Action::CreateCheckpoint => "CHECKPOINT",
            Action::RestoreCheckpoint => "RESTORE",
            Action::QuarantineInput => "QUARANTINE",
            Action::Suspend => "SUSPEND",
            Action::ReleaseResources => "RELEASE",
            _ => return Err("unsupported owned-worker action".into()),
        };
        let w = self.command(command, id)?;
        let verified = match action {
            Action::CreateCheckpoint => w.checkpoint == Some(w.tick),
            Action::RestoreCheckpoint => w.checkpoint == Some(w.tick),
            Action::QuarantineInput => w.quarantined,
            Action::Suspend => w.state == "SUSPENDED",
            Action::ReleaseResources => w.reserved_bytes == 0,
            _ => w.state == "RUNNING",
        };
        Ok((before, w.tick, verified))
    }
    pub fn contain(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.witness.state = "STOPPED".into();
    }
}
impl Drop for OwnedWorker {
    fn drop(&mut self) {
        self.contain();
    }
}

pub fn worker_main() -> Result<()> {
    let (tx, rx) = mpsc::sync_channel(8);
    thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if line.len() > 1024 {
                break;
            }
            let Ok(c) = serde_json::from_str::<Control>(&line) else {
                break;
            };
            if tx.send(c).is_err() {
                return;
            }
        }
        let _ = tx.send(Control {
            command: "STOP".into(),
            id: "stdin-closed".into(),
        });
    });
    let mut buffer = vec![0u8; 8192];
    let mut w = Witness {
        tick: 0,
        state: "RUNNING".into(),
        checkpoint: None,
        reserved_bytes: buffer.len(),
        quarantined: false,
        command_id: "startup".into(),
    };
    let mut period = Duration::from_millis(100);
    let mut last = Instant::now();
    loop {
        let mut stop = false;
        let mut commanded = false;
        for c in rx.try_iter() {
            commanded = true;
            w.command_id = c.id;
            match c.command.as_str() {
                "STOP" => {
                    w.state = "STOPPED".into();
                    stop = true;
                }
                "STALL" => w.state = "STALLED".into(),
                "SUSPEND" => w.state = "SUSPENDED".into(),
                "RESUME" => {
                    w.state = "RUNNING".into();
                    w.tick += 1;
                }
                "BACKOFF" => {
                    period = Duration::from_millis(200);
                    w.state = "RUNNING".into();
                }
                "SLOW" => {
                    period = Duration::from_millis(400);
                    w.state = "RUNNING".into();
                }
                "CHECKPOINT" => w.checkpoint = Some(w.tick),
                "RESTORE" => {
                    if let Some(t) = w.checkpoint {
                        w.tick = t;
                    }
                }
                "QUARANTINE" => w.quarantined = true,
                "RELEASE" => {
                    buffer.clear();
                    buffer.shrink_to_fit();
                    w.reserved_bytes = buffer.len();
                }
                _ => return Err("unknown control opcode".into()),
            }
        }
        if last.elapsed() >= period || commanded {
            if w.state == "RUNNING" && !commanded {
                w.tick += 1;
            }
            let text = serde_json::to_string(&w).map_err(|e| e.to_string())?;
            writeln!(std::io::stdout(), "{text}")
                .and_then(|_| std::io::stdout().flush())
                .map_err(|e| e.to_string())?;
            last = Instant::now();
        }
        if stop {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(10));
    }
}
