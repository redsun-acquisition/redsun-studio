use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use redsun_reports::plugins::PluginsReport;

use crate::Failure;

/// The Python of the environment in `folder`, whether or not it exists.
pub fn python_path(folder: &Path) -> PathBuf {
    let venv = folder.join(".venv");
    if cfg!(windows) {
        venv.join("Scripts").join("python.exe")
    } else {
        venv.join("bin").join("python")
    }
}

/// What `redsun plugins` reports for the session in `folder`.
pub fn read_plugins(folder: &Path) -> Result<PluginsReport, Failure> {
    let python = python_path(folder);
    if !python.is_file() {
        return Err(Failure::NoEnvironment {
            expected: python.display().to_string(),
        });
    }
    run_report(
        &python,
        &["-m", "redsun", "plugins"],
        folder,
        Duration::from_secs(60),
    )
}

/// Run `program` with `args` in `folder` and read a plugins report from its standard output.
pub fn run_report(
    program: &Path,
    args: &[&str],
    folder: &Path,
    limit: Duration,
) -> Result<PluginsReport, Failure> {
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(folder)
        .env("PYTHONIOENCODING", "utf-8")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_window(&mut command);

    let deadline = Instant::now() + limit;
    let mut child = command.spawn().map_err(|error| Failure::CommandFailed {
        code: None,
        detail: error.to_string(),
    })?;
    let stdout = drain(child.stdout.take().expect("stdout is piped"));
    let stderr = drain(child.stderr.take().expect("stderr is piped"));

    let timed_out = Failure::TimedOut {
        seconds: limit.as_secs(),
    };
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(timed_out);
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Failure::CommandFailed {
                    code: None,
                    detail: error.to_string(),
                });
            }
        }
    };

    // A grandchild may keep a pipe open after the process exits; stop waiting at the deadline.
    let Ok(stdout) = stdout.recv_timeout(deadline.saturating_duration_since(Instant::now())) else {
        return Err(timed_out);
    };
    let Ok(stderr) = stderr.recv_timeout(deadline.saturating_duration_since(Instant::now())) else {
        return Err(timed_out);
    };
    let detail = String::from_utf8_lossy(&stderr).into_owned();

    let error = match serde_json::from_slice(&stdout) {
        Ok(report) => return Ok(report),
        Err(error) => error.to_string(),
    };
    match (status.code(), stdout.is_empty()) {
        (Some(1), true) => Err(Failure::RedsunNotInstalled { detail }),
        (Some(0), _) | (_, false) => Err(Failure::OutputNotReadable { error, detail }),
        (code, true) => Err(Failure::CommandFailed { code, detail }),
    }
}

/// Read `pipe` to its end on its own thread and send the bytes.
fn drain(mut pipe: impl Read + Send + 'static) -> mpsc::Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        let _ = sender.send(bytes);
    });
    receiver
}

/// Keep a console window from flashing up on Windows.
fn hide_window(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    let _ = command;
}
