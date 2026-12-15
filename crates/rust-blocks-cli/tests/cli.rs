use std::{env, fs, path::Path, process::Command};
fn cli(dir: &Path, args: &[&str]) -> bool {
    Command::new(env!("CARGO_BIN_EXE_rust-blocks"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
        .status
        .success()
}
#[test]
fn offline_workflows() {
    let dir = env::temp_dir().join(format!("rust-blocks-cli-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    assert!(!cli(
        &dir,
        &["skills", "install", "codex", "grid", "../bad"]
    ));
    assert!(!dir.join(".agents").exists());
    for (client, root) in [
        ("codex", ".agents"),
        ("claude", ".claude"),
        ("gemini", ".gemini"),
    ] {
        let args = ["skills", "install", client, "topcoat-grid", "pdf"];
        assert!(cli(&dir, &args));
        assert!(cli(&dir, &args));
        let path = dir.join(root).join("skills/topcoat-grid/SKILL.md");
        fs::write(&path, "custom").unwrap();
        assert!(!cli(&dir, &args));
        assert_eq!(fs::read_to_string(path).unwrap(), "custom");
    }
    assert!(cli(&dir, &["template", "dashboard"]));
    assert!(dir.join("dashboard/Cargo.toml").exists());
    assert!(!cli(&dir, &["template", "dashboard"]));
    assert!(cli(&dir, &["template", "document-review", "review"]));
    assert!(
        fs::read(dir.join("review/site/src/brief.pdf"))
            .unwrap()
            .starts_with(b"%PDF")
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn extension_uses_the_same_catalog_and_its_own_help() {
    let extension = env!("CARGO_BIN_EXE_topcoat-blocks");
    let list = |binary| Command::new(binary).arg("list").output().unwrap();
    let output = list(extension);
    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        list(env!("CARGO_BIN_EXE_rust-blocks")).stdout
    );
    let help = Command::new(extension).arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("topcoat blocks add"));
}
