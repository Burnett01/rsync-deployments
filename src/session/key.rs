use crate::{Result, command, input};
use std::{
    env, fs,
    io::Write,
    process::{ExitCode, Stdio},
};

pub(super) fn private_key() -> Result<String> {
    let key = input("REMOTE_KEY")?.replace('\r', "");

    if key.trim().is_empty() {
        return Err("remote_key is required".into());
    }

    Ok(key)
}

// ssh-add retries a bad passphrase indefinitely. Answer only its first prompt.
pub(crate) fn askpass() -> Result<ExitCode> {
    let pass = env::var("DEPLOY_ASKPASS").map_err(|_| "unexpected argument")?;

    if fs::File::create_new("asked").is_err() {
        return Ok(ExitCode::FAILURE);
    }

    println!("{pass}");
    Ok(ExitCode::SUCCESS)
}

pub(super) fn add_key(dir: &str, socket: &str, key: &str) -> Result<()> {
    let mut child = command("ssh-add")
        .args(["-q", "-"])
        .current_dir(dir)
        .env("SSH_AUTH_SOCK", socket)
        .env("SSH_ASKPASS", env::current_exe()?)
        .env("SSH_ASKPASS_REQUIRE", "force")
        .env("DEPLOY_ASKPASS", input("REMOTE_KEY_PASS")?)
        .stdin(Stdio::piped())
        .spawn()?;

    let written = writeln!(
        child
            .stdin
            .take()
            .expect("ssh-add was spawned with piped stdin"),
        "{key}"
    );

    let status = child.wait()?;
    written?;

    if !status.success() {
        return Err("ssh-add failed".into());
    }

    Ok(())
}
