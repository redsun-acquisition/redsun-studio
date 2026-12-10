/// Read the plugins of a real session folder named by STUDIO_SESSION_FOLDER.
#[test]
#[ignore = "needs a session folder with redsun installed"]
fn reads_the_plugins_of_a_real_session() {
    let folder = std::env::var("STUDIO_SESSION_FOLDER").expect("set STUDIO_SESSION_FOLDER");
    let report = studio_core::read_plugins(std::path::Path::new(&folder)).unwrap();
    assert!(!report.plugins.is_empty());
}
