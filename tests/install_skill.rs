use std::process::Command;

#[test]
fn installs_and_updates_skill_without_authentication() {
    let codex_home = tempfile::tempdir().unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_monzo"))
            .arg("--install-skill")
            .env("CODEX_HOME", codex_home.path())
            .output()
            .unwrap()
    };

    let output = run();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let skill = codex_home.path().join("skills/monzo-cli/SKILL.md");
    assert_eq!(
        std::fs::read_to_string(&skill).unwrap(),
        include_str!("../SKILLS.md")
    );

    std::fs::write(&skill, "old version").unwrap();
    assert!(run().status.success());
    assert_eq!(
        std::fs::read_to_string(&skill).unwrap(),
        include_str!("../SKILLS.md")
    );
}

#[test]
fn install_failure_is_reported() {
    let codex_home = tempfile::tempdir().unwrap();
    std::fs::write(codex_home.path().join("skills"), "not a directory").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_monzo"))
        .arg("--install-skill")
        .env("CODEX_HOME", codex_home.path())
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("create skill directory"));
}

#[test]
fn install_does_not_run_an_account_command() {
    let codex_home = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_monzo"))
        .args(["--install-skill", "balance"])
        .env("CODEX_HOME", codex_home.path())
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!codex_home.path().join("skills").exists());
}
