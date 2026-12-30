mod log_level;

#[cfg(test)]
mod tests;

use crate::{Result, input};
use log_level::LogLevel;
use std::{fs, net::Ipv6Addr};

pub struct Target {
    pub destination: String,
    host: String,
    port: u16,
}

impl Target {
    pub fn from_inputs() -> Result<Self> {
        let user = input("REMOTE_USER")?;
        let host = input("REMOTE_HOST")?;
        let path = input("REMOTE_PATH")?;
        let port = input("REMOTE_PORT")?
            .parse::<std::num::NonZeroU16>()
            .map_err(|_| "invalid remote_port")?
            .get();

        validate_path(&path)?;
        validate_user(&user)?;

        Ok(Self {
            destination: format!("{user}@{host}:{path}"),
            host: hostname(&host)?.to_owned(),
            port,
        })
    }

    pub fn transport(&self, dir: &str) -> Result<String> {
        let level = LogLevel::from_inputs()?;
        let verification = self.host_verification(dir)?;

        let port = self.port;
        let mut ssh = format!(
            "ssh -F /dev/null -o BatchMode=yes -o LogLevel={level} -p {port} \
             -o GlobalKnownHostsFile=/dev/null {verification}"
        );

        if input("LEGACY_ALLOW_RSA_HOSTKEYS")? == "true" {
            ssh.push_str(" -o HostKeyAlgorithms=+ssh-rsa -o PubkeyAcceptedAlgorithms=+ssh-rsa");
        }

        ssh.push(' ');
        ssh.push_str(&input("RSH")?);

        Ok(ssh)
    }

    fn host_verification(&self, dir: &str) -> Result<String> {
        let keys = input("KNOWN_HOSTS")?;

        // A supplied pin always takes precedence over the opt-out.
        if keys.is_empty() && input("ALLOW_INSECURE_HOST_KEY")? == "true" {
            eprintln!("::warning::SSH host verification explicitly disabled");
            return Ok("-o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null".into());
        }

        let file = format!("{dir}/known_hosts");
        fs::write(&file, host_keys(&keys, &self.host, self.port)?)?;

        Ok(format!(
            "-o StrictHostKeyChecking=yes -o UserKnownHostsFile={file}"
        ))
    }
}

fn validate_path(path: &str) -> Result<()> {
    if path.trim().is_empty() || path.starts_with(':') || path.contains(['\n', '\r']) {
        return Err("invalid remote_path".into());
    }

    Ok(())
}

fn validate_user(user: &str) -> Result<()> {
    let invalid = |c: char| c.is_whitespace() || c.is_control() || matches!(c, '/' | ':');

    if user.is_empty() || user.starts_with('-') || user.contains(invalid) {
        return Err("invalid remote_user".into());
    }

    Ok(())
}

fn hostname(host: &str) -> Result<&str> {
    // Keep brackets in the rsync destination, but strip them for known_hosts.
    if let Some(ip) = host.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        ip.parse::<Ipv6Addr>().map_err(|_| "invalid IPv6 address")?;
        return Ok(ip);
    }

    let valid = |c: u8| c.is_ascii_alphanumeric() || b"._-".contains(&c);

    if host.is_empty() || host.starts_with('-') || !host.bytes().all(valid) {
        return Err("invalid remote_host".into());
    }

    Ok(host)
}

fn host_keys(keys: &str, host: &str, port: u16) -> Result<String> {
    let pattern = match port {
        22 => host.to_owned(),
        _ => format!("[{host}]:{port}"),
    };

    let mut pins = String::new();

    for line in keys.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // Only bare keys need a host prefix. Preserve complete known_hosts entries.
        if line.starts_with("ssh-") || line.starts_with("ecdsa-") || line.starts_with("sk-") {
            pins.push_str(&pattern);
            pins.push(' ');
        }

        pins.push_str(line);
        pins.push('\n');
    }

    if pins.is_empty() {
        return Err("known_hosts is required. Supply a trusted SSH host key".into());
    }

    Ok(pins)
}
