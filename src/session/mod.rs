mod key;

#[cfg(test)]
mod tests;

use crate::{Result, command};
pub(crate) use key::askpass;
use std::{
    fs,
    os::unix::{fs::DirBuilderExt, net::UnixStream},
    process::{self, Child, Stdio},
    thread,
    time::{Duration, Instant},
};

pub struct Session {
    dir: String,
    agent: Option<Child>,
}

impl Session {
    pub fn new() -> Result<Self> {
        let dir = format!("/tmp/rsync-deploy-{}", process::id());

        // Exclusive creation prevents reuse of another session's files.
        fs::DirBuilder::new().mode(0o700).create(&dir)?;

        Ok(Self { dir, agent: None })
    }

    pub fn load_key(&mut self) -> Result<()> {
        let key = key::private_key()?;
        let socket = self.socket();

        self.start_agent(&socket)?;
        key::add_key(&self.dir, &socket, &key)
    }

    pub fn directory(&self) -> &str {
        &self.dir
    }

    pub fn socket(&self) -> String {
        format!("{}/agent", self.dir)
    }

    fn start_agent(&mut self, socket: &str) -> Result<()> {
        if self.agent.is_some() {
            return Err("ssh-agent already started".into());
        }

        // Own the foreground child before waiting, so startup failures also clean up.
        let child = command("ssh-agent")
            .args(["-D", "-a", socket])
            .stdout(Stdio::null())
            .spawn()?;

        wait_for_agent(self.agent.insert(child), socket)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(agent) = &mut self.agent {
            let _ = agent.kill();
            let _ = agent.wait();
        }

        if let Err(err) = fs::remove_dir_all(&self.dir) {
            eprintln!("::warning::Failed to remove SSH session directory: {err}");
        }
    }
}

fn wait_for_agent(agent: &mut Child, socket: &str) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(2);

    while Instant::now() < deadline {
        if agent.try_wait()?.is_some() {
            return Err("ssh-agent exited during startup".into());
        }

        // The socket can exist before the agent starts accepting connections.
        if UnixStream::connect(socket).is_ok() {
            return Ok(());
        }

        thread::sleep(Duration::from_millis(10));
    }

    Err("ssh-agent startup timed out".into())
}
