//! Config profile test: runs the application as a subprocess and asserts its
//! output for the `show-config` command

use std::{io::Read, sync::LazyLock};

use abscissa_core::testing::prelude::*;
use insta::assert_snapshot;
use rustic_testing::TestResult;

// Storing this value as a [`Lazy`] static ensures that all instances of
// the runner acquire a mutex when executing commands and inspecting
// exit statuses, serializing what would otherwise be multithreaded
// invocations as `cargo test` executes tests in parallel by default.
pub static LAZY_RUNNER: LazyLock<CmdRunner> = LazyLock::new(|| {
    let mut runner = CmdRunner::new(env!("CARGO_BIN_EXE_rustic"));
    runner.exclusive().capture_stdout();
    runner
});

fn cmd_runner() -> CmdRunner {
    LAZY_RUNNER.clone()
}

#[test]
fn test_show_config_passes() -> TestResult<()> {
    {
        let mut runner = cmd_runner();

        let mut cmd = runner.args(["show-config"]).run();

        let mut output = String::new();

        cmd.stdout().read_to_string(&mut output)?;

        assert_snapshot!(output);

        cmd.wait()?.expect_success();
    }

    Ok(())
}

#[test]
fn test_profile_substitute_env_keeps_backslashes_passes() -> TestResult<()> {
    let dir = tempfile::tempdir()?;
    let profile = dir.path().join("profile.toml");
    std::fs::write(
        &profile,
        r#"[repository]
repository = "${RUSTIC_TEST_REPO_ROOT}/repo"

[[backup.snapshots]]
sources = ['C:\Data\', "D:\\Other"]
"#,
    )?;

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_rustic"))
        .env("RUSTIC_TEST_REPO_ROOT", "/backups")
        .args([
            "--profile-substitute-env",
            "-P",
            profile.to_str().unwrap(),
            "show-config",
        ])
        .output()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    let output = String::from_utf8(output.stdout)?;

    assert!(
        output.contains(r#"repository = "/backups/repo""#),
        "{output}"
    );
    assert!(output.contains(r"'C:\Data\'"), "{output}");
    assert!(output.contains(r"'D:\Other'"), "{output}");

    Ok(())
}
