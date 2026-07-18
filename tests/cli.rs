// Integration test for the `cli` binary: with no log-file argument it must fail
// gracefully (non-zero exit, a usage message) instead of panicking on `args[1]`.

use std::process::Command;

#[test]
fn cli_without_args_fails_gracefully() {
    let output = Command::new(env!("CARGO_BIN_EXE_cli"))
        .output()
        .expect("failed to spawn the cli binary");

    assert!(
        !output.status.success(),
        "cli should exit with an error when no log file is given"
    );

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("panicked"),
        "cli panicked instead of failing gracefully:\n{stderr}"
    );
    assert!(
        stderr.contains("usage"),
        "expected a usage message on stderr, got:\n{stderr}"
    );
}
