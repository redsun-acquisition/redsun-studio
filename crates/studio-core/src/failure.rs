/// Why reading the plugins of a session failed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, ts_rs::TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Failure {
    NoEnvironment {
        expected: String,
    },
    /// Python ended with exit code 1 before printing anything.
    RedsunNotInstalled {
        detail: String,
    },
    CommandFailed {
        code: Option<i32>,
        detail: String,
    },
    TimedOut {
        #[ts(type = "number")]
        seconds: u64,
    },
    OutputNotReadable {
        error: String,
        detail: String,
    },
}
