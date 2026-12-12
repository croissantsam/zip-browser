use std::process::Command;

fn zip() -> Command {
    Command::new(env!("CARGO_BIN_EXE_zip"))
}

#[test]
fn version_flag_prints_the_version() {
    let output = zip().arg("--version").output().expect("run zip");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf-8");
    assert_eq!(stdout.trim(), concat!("zip ", env!("CARGO_PKG_VERSION")));
}

#[test]
fn help_lists_the_webdriver_command() {
    let output = zip().arg("--help").output().expect("run zip");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf-8");
    assert!(stdout.contains("webdriver"));
}

#[test]
fn unknown_command_exits_with_code_2() {
    let output = zip().arg("nope").output().expect("run zip");

    assert_eq!(output.status.code(), Some(2));
}
