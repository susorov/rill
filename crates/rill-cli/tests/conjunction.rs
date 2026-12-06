use std::{fs, process::Command};

#[test]
fn conjunction_bytecode_can_be_inspected_without_evaluating_the_right_operand() {
    let path = std::env::temp_dir().join(format!("rill-conjunction-{}.rill", std::process::id()));
    fs::write(&path, "print(true && (1 / 0 == 0))").unwrap();

    let listing = Command::new(env!("CARGO_BIN_EXE_rill"))
        .arg("--bytecode")
        .arg(&path)
        .output()
        .unwrap();
    let execution = Command::new(env!("CARGO_BIN_EXE_rill"))
        .arg(&path)
        .output()
        .unwrap();
    fs::remove_file(&path).unwrap();

    assert!(listing.status.success());
    assert!(listing.stderr.is_empty());
    let instructions = String::from_utf8(listing.stdout).unwrap();
    assert!(instructions.contains("JUMP_IF_FALSE "));
    assert!(instructions.lines().any(|line| line == "DIVIDE"));
    assert_eq!(execution.status.code(), Some(1));
    assert!(execution.stdout.is_empty());
    assert_eq!(
        String::from_utf8(execution.stderr).unwrap(),
        format!("rill: {}:1:16: division by zero\n", path.display())
    );
}
