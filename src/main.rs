mod session;
mod ssh;

use std::{
    env,
    process::{Command, ExitCode},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<ExitCode> {
    if env::args_os().nth(1).is_some() {
        return session::askpass();
    }

    deploy()
}

fn deploy() -> Result<ExitCode> {
    let switches = input("SWITCHES")?;
    let options = shlex::split(&switches).ok_or("invalid quoting in switches")?;

    let source = format!("{}/{}", env::var("GITHUB_WORKSPACE")?, input("PATH")?);
    let target = ssh::Target::from_inputs()?;

    let mut session = session::Session::new()?;
    let ssh = target.transport(session.directory())?;
    session.load_key()?;

    let status = command("rsync")
        .env("SSH_AUTH_SOCK", session.socket())
        .args(options)
        .args(["-e", &ssh, "--", &source, &target.destination])
        .status()?;

    Ok(ExitCode::from(status.code().unwrap_or(1) as u8))
}

fn input(name: &str) -> Result<String> {
    match env::var(format!("INPUT_{name}")) {
        Ok(value) => Ok(value),
        Err(env::VarError::NotPresent) => Ok(String::new()),
        Err(_) => Err(format!("invalid UTF-8 in {name}").into()),
    }
}

// Isolated fresh environment.
fn command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    cmd.env_clear().env("PATH", "/usr/bin:/bin");

    cmd
}
