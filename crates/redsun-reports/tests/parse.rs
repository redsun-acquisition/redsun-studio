use redsun_reports::{check::CheckReport, describe::DescribeReport, plugins::PluginsReport};

fn data(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Parse the plugins report redsun printed at the pinned commit.
#[test]
fn parses_a_real_plugins_report() {
    let report: PluginsReport = serde_json::from_str(&data("plugins.json")).unwrap();
    assert!(!report.plugins.is_empty());
}

/// Parse the describe report redsun printed at the pinned commit.
#[test]
fn parses_a_real_describe_report() {
    serde_json::from_str::<DescribeReport>(&data("describe.json")).unwrap();
}

/// Parse the check report redsun printed at the pinned commit.
#[test]
fn parses_a_real_check_report() {
    serde_json::from_str::<CheckReport>(&data("check.json")).unwrap();
}

/// Refuse a plugins report that lacks its version key.
#[test]
fn refuses_a_report_without_its_version() {
    let mut value: serde_json::Value = serde_json::from_str(&data("plugins.json")).unwrap();
    value.as_object_mut().unwrap().remove("redsun_version");
    assert!(serde_json::from_value::<PluginsReport>(value).is_err());
}
