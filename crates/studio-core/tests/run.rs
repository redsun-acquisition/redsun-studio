use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use studio_core::{read_plugins, run_report, Failure};
use tempfile::TempDir;

const LIMIT: Duration = Duration::from_secs(5);

fn stand_in() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_stand_in"))
}

fn report_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../redsun-reports/tests/data/plugins.json")
}

fn run(args: &[&str], limit: Duration) -> Result<redsun_reports::plugins::PluginsReport, Failure> {
    let folder = TempDir::new().unwrap();
    run_report(stand_in(), args, folder.path(), limit)
}

/// Return the report when the command exits with 0.
#[test]
fn returns_a_report_on_exit_0() {
    let report = report_file();
    let report = run(&["0", report.to_str().unwrap(), "0", "0"], LIMIT).unwrap();
    assert!(!report.plugins.is_empty());
}

/// Return the report with its refusal when the command exits with 1.
#[test]
fn returns_a_report_with_refusals_on_exit_1() {
    let folder = TempDir::new().unwrap();
    let mut report: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(report_file()).unwrap()).unwrap();
    report["refusals"] = serde_json::json!([
        {"kind": "manifest", "where": "example-plugin", "message": "skipped"}
    ]);
    let file = folder.path().join("report.json");
    fs::write(&file, report.to_string()).unwrap();
    let report = run_report(
        stand_in(),
        &["1", file.to_str().unwrap(), "0", "0"],
        folder.path(),
        LIMIT,
    )
    .unwrap();
    assert_eq!(report.refusals.len(), 1);
    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(json["refusals"][0]["where"], "example-plugin");
}

/// Name exit code 2 as a failed command and keep its standard error.
#[test]
fn reports_a_wrong_argument() {
    assert_eq!(
        run(&["2", "-", "20", "0"], LIMIT).err(),
        Some(Failure::CommandFailed {
            code: Some(2),
            detail: "x".repeat(20)
        })
    );
}

/// Name exit code 1 with empty standard output as redsun not installed.
#[test]
fn reports_redsun_not_installed() {
    assert!(matches!(
        run(&["1", "-", "20", "0"], LIMIT),
        Err(Failure::RedsunNotInstalled { .. })
    ));
}

/// Refuse empty standard output on exit code 0.
#[test]
fn reports_no_output_on_exit_0() {
    assert!(matches!(
        run(&["0", "-", "0", "0"], LIMIT),
        Err(Failure::OutputNotReadable { .. })
    ));
}

/// Refuse standard output that is not JSON.
#[test]
fn reports_output_that_is_not_json() {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("out.txt");
    fs::write(&file, "hello").unwrap();
    assert!(matches!(
        run_report(
            stand_in(),
            &["0", file.to_str().unwrap(), "0", "0"],
            folder.path(),
            LIMIT
        ),
        Err(Failure::OutputNotReadable { .. })
    ));
}

/// Refuse standard output that is not UTF-8.
#[test]
fn reports_output_that_is_not_utf8() {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("out.bin");
    fs::write(&file, [0xFF, 0xFE, 0xFD]).unwrap();
    assert!(matches!(
        run_report(
            stand_in(),
            &["0", file.to_str().unwrap(), "0", "0"],
            folder.path(),
            LIMIT
        ),
        Err(Failure::OutputNotReadable { .. })
    ));
}

/// Kill a process that outlives the limit and return without waiting for it.
#[test]
fn ends_a_process_that_outlives_the_limit() {
    let start = Instant::now();
    let result = run(&["0", "-", "0", "30"], Duration::from_secs(1));
    assert_eq!(result.err(), Some(Failure::TimedOut { seconds: 1 }));
    assert!(start.elapsed() < Duration::from_secs(5));
}

/// Read the report although standard error fills its pipe first.
#[test]
fn reads_a_report_after_large_standard_error() {
    let report = report_file();
    assert!(run(&["0", report.to_str().unwrap(), "200000", "0"], LIMIT).is_ok());
}

/// Name a program that cannot start as a failed command without an exit code.
#[test]
fn reports_a_python_that_cannot_start() {
    let folder = TempDir::new().unwrap();
    let python = folder.path().join("python.exe");
    fs::write(&python, "").unwrap();
    assert!(matches!(
        run_report(&python, &["-m", "redsun", "plugins"], folder.path(), LIMIT),
        Err(Failure::CommandFailed { code: None, .. })
    ));
}

/// Run in a folder with spaces and accents, which is the working directory.
#[test]
fn runs_in_a_folder_with_spaces_and_accents() {
    let root = TempDir::new().unwrap();
    let folder = root.path().join("my séssion folder");
    fs::create_dir(&folder).unwrap();
    fs::copy(report_file(), folder.join("report.json")).unwrap();
    assert!(run_report(stand_in(), &["0", "report.json", "0", "0"], &folder, LIMIT).is_ok());
}

/// Name a folder without a virtual environment and the Python it should hold.
#[test]
fn finds_no_environment() {
    let folder = TempDir::new().unwrap();
    let Err(Failure::NoEnvironment { expected }) = read_plugins(folder.path()) else {
        panic!("expected NoEnvironment");
    };
    assert!(expected.ends_with(r".venv\Scripts\python.exe"));
}

/// Return at the limit when a grandchild keeps the pipes open after the process exits.
#[test]
fn returns_within_the_limit_when_a_grandchild_holds_the_pipes() {
    let start = Instant::now();
    let result = run(&["0", "-", "0", "0", "10"], Duration::from_secs(2));
    assert_eq!(result.err(), Some(Failure::TimedOut { seconds: 2 }));
    assert!(start.elapsed() < Duration::from_secs(3));
}
