//! Test stand-in for the Python command:
//! `stand_in <exit code> <stdout file or -> <stderr bytes> <sleep seconds> [<grandchild seconds>]`.
//!
//! The optional last argument starts a copy of the stand-in that inherits the
//! pipes and sleeps that many seconds after this process has exited.

use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [code, file, stderr_bytes, sleep, grandchild @ ..] = &args[..] else {
        panic!("usage: stand_in <exit code> <stdout file or -> <stderr bytes> <sleep seconds> [<grandchild seconds>]");
    };

    if let [seconds] = grandchild {
        // The grandchild must outlive this process, so it is never waited for.
        #[allow(clippy::zombie_processes)]
        std::process::Command::new(std::env::current_exe().unwrap())
            .args(["0", "-", "0", seconds])
            .spawn()
            .unwrap();
    }

    let mut stderr = std::io::stderr();
    stderr
        .write_all(&vec![b'x'; stderr_bytes.parse().unwrap()])
        .unwrap();
    stderr.flush().unwrap();

    std::thread::sleep(std::time::Duration::from_secs(sleep.parse().unwrap()));

    if file != "-" {
        std::io::stdout()
            .write_all(&std::fs::read(file).unwrap())
            .unwrap();
    }
    std::process::exit(code.parse().unwrap());
}
