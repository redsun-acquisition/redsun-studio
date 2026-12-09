//! Test stand-in for the Python command:
//! `stand_in <exit code> <stdout file or -> <stderr bytes> <sleep seconds>`.

use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [code, file, stderr_bytes, sleep] = &args[..] else {
        panic!("usage: stand_in <exit code> <stdout file or -> <stderr bytes> <sleep seconds>");
    };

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
