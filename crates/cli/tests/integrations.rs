//! Run cross-process checks on Linux CI without adding a Python dependency to the CLI.
#[cfg(target_os = "linux")]
#[test]
fn local_integrations() {
    use std::{path::Path, process::Command};

    if std::env::var_os("GITHUB_ACTIONS").is_none() {
        return;
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../integrations/smoke.py");
    let status = Command::new("python3")
        .args(["-I", "-B"])
        .arg(script)
        .arg(env!("CARGO_BIN_EXE_repowalk"))
        .status()
        .expect("Python 3 is required on the Linux Actions runner");
    assert!(status.success());
}
