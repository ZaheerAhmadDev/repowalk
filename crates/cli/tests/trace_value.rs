use std::{fs, process::Command};

#[test]
fn trace_value_selects_syntax_and_disambiguates_unicode_columns() {
    let root = std::env::temp_dir().join(format!("repowalk-trace-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let path = root.join("checkout.py");
    let src = "def pay(x):\n    cost = x + 1\n    text = 'cost'\n    return ('π', cost, cost)";
    fs::write(&path, src).unwrap();
    let run = |at: &str, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_repowalk"))
            .current_dir(&root)
            .args(["trace-value", "cost", "--at", at, "--json"])
            .args(args)
            .output()
            .unwrap()
    };
    let ambiguous = run("checkout.py:4", &[]);
    assert!(!ambiguous.status.success());
    assert!(String::from_utf8_lossy(&ambiguous.stderr).contains("--column"));
    let ok = run(
        "checkout.py:4",
        &["--column", "18", "--direction", "inputs"],
    );
    assert!(ok.status.success(), "{:?}", ok.stderr);
    let json: serde_json::Value = serde_json::from_slice(&ok.stdout).unwrap();
    assert_eq!(json["lines"], serde_json::json!([1, 2, 4]));
    assert_eq!(json["column"], 18);
    assert_eq!(json["partial"], false);
    assert!(!run("checkout.py:3", &[]).status.success());
    assert!(!run("checkout.py:0", &[]).status.success());
    assert!(!run(&format!("{}:2", path.display()), &[]).status.success());
    assert_eq!(fs::read_to_string(path).unwrap(), src);
    fs::remove_dir_all(root).unwrap();
}
