mod deployment;
mod runtime;
mod security;

use std::{
    env, fs,
    os::unix::fs::DirBuilderExt,
    path::PathBuf,
    process::{self, Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::Duration,
};

const DEST: &str = "/tmp/remote folder/";
const PASSPHRASE: &str = "temporary test passphrase";

struct Fixture {
    dir: PathBuf,
    client: String,
    network: Option<String>,
    server: Option<String>,
}

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);

        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let client = format!(
            "rsync-test-{}-{id}-{}",
            process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock must be after the Unix epoch")
                .as_nanos()
        );

        let dir = env::temp_dir().join(&client);
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&dir)
            .expect("create private test directory");
        fs::create_dir_all(dir.join("workspace/release folder")).expect("create workspace");

        Self {
            dir,
            client,
            network: None,
            server: None,
        }
    }

    fn with_keys(passphrase: &str) -> Self {
        let fixture = Self::new();
        fixture.keypair("key", passphrase);
        fixture.keypair("host", "");

        fixture
    }

    fn with_server(passphrase: &str) -> Self {
        let mut fixture = Self::with_keys(passphrase);
        fixture.start_receiver();

        fixture
    }

    fn keypair(&self, name: &str, passphrase: &str) {
        checked(
            Command::new("ssh-keygen")
                .current_dir(&self.dir)
                .args(["-q", "-t", "ed25519", "-N", passphrase, "-f", name]),
        );
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.dir.join(name)).expect("read test fixture")
    }

    fn start_receiver(&mut self) {
        let image = env::var("SERVER_IMAGE").unwrap_or_else(|_| "rsync-test-server".into());
        let network = format!("{}-net", self.client);
        let id = docker(&["network", "create", "--internal", &network]);
        self.network = Some(id.trim().to_owned());

        let mut receiver = Command::new("docker");
        receiver
            .args([
                "create",
                "--network",
                &network,
                "--network-alias",
                "receiver",
            ])
            .args(["--entrypoint", "/usr/sbin/sshd", &image])
            .args(["-D", "-e", "-p", "2222", "-h", "/host_key"])
            .args(["-o", "PasswordAuthentication=no"])
            .args(["-o", "AuthorizedKeysFile=/authorized_keys"])
            .args(["-o", "PidFile=/tmp/sshd.pid"]);

        let id = String::from_utf8(checked(&mut receiver).stdout).expect("receiver ID");
        let server = id.trim();
        self.server = Some(server.to_owned());

        for (src, dst) in [("host", "host_key"), ("key.pub", "authorized_keys")] {
            checked(
                Command::new("docker")
                    .arg("cp")
                    .arg(self.dir.join(src))
                    .arg(format!("{server}:/{dst}")),
            );
        }

        docker(&["start", server]);

        // Docker can preserve the host user's ownership on copied key files.
        docker(&["exec", server, "chown", "0:0", "/authorized_keys"]);
        docker(&["exec", server, "chmod", "600", "/authorized_keys"]);

        for _ in 0..50 {
            if Command::new("docker")
                .args(["exec", server, "test", "-s", "/tmp/sshd.pid"])
                .output()
                .expect("check receiver readiness")
                .status
                .success()
            {
                return;
            }

            thread::sleep(Duration::from_millis(100));
        }

        panic!(
            "SSH receiver failed to start: {}",
            docker(&["logs", server])
        );
    }

    fn action(&self) -> Command {
        let mut cmd = Command::new("timeout");
        let workspace = self.dir.join("workspace");

        cmd.args(["-k", "5", "30", "docker", "run", "--rm"])
            .args(["--name", &self.client])
            .args(["--network", self.network.as_deref().unwrap_or("none")])
            .args(["-v", &format!("{}:/workspace:ro", workspace.display())])
            .args(["-e", "GITHUB_WORKSPACE=/workspace"])
            .args(["-e", "INPUT_REMOTE_HOST=receiver"])
            .args(["-e", "INPUT_REMOTE_USER=root"])
            .args(["-e", "INPUT_REMOTE_PORT=2222"])
            .args(["-e", "INPUT_PATH=release folder/"])
            .args(["-e", &format!("INPUT_REMOTE_PATH={DEST}")])
            .args(["-e", "INPUT_SWITCHES=-az --delete --exclude='skip me.txt'"]);

        if self.dir.join("key").exists() {
            // Exercise CRLF input with no trailing newline. Keep private values out of argv.
            let key = self.read("key").trim_end().replace('\n', "\r\n");

            cmd.env("INPUT_REMOTE_KEY", key)
                .env("INPUT_REMOTE_KEY_PASS", PASSPHRASE)
                .env("INPUT_KNOWN_HOSTS", self.read("host.pub"))
                .args(["-e", "INPUT_REMOTE_KEY", "-e", "INPUT_REMOTE_KEY_PASS"])
                .args(["-e", "INPUT_KNOWN_HOSTS"]);
        }

        cmd
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // A timed-out Docker client can leave its container running.
        let _ = Command::new("docker")
            .args(["rm", "-f", &self.client])
            .output();

        if let Some(server) = &self.server {
            if thread::panicking() {
                let _ = Command::new("docker").args(["logs", server]).status();
            }

            let _ = Command::new("docker").args(["rm", "-f", server]).output();
        }

        if let Some(network) = &self.network {
            let _ = Command::new("docker")
                .args(["network", "rm", network])
                .output();
        }

        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn client_image() -> String {
    env::var("CLIENT_IMAGE").unwrap_or_else(|_| "rsync-deployments".into())
}

fn deploy(cmd: &mut Command, expected: i32) -> String {
    let (status, log) = run_action(cmd);
    assert_eq!(status, expected, "{log}");
    log
}

fn run_action(cmd: &mut Command) -> (i32, String) {
    let output = cmd.arg(client_image()).output().expect("run Docker client");
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(!log.contains("BEGIN OPENSSH") && !log.contains(PASSPHRASE));

    (
        output.status.code().expect("action terminated by signal"),
        log,
    )
}

fn docker(args: &[&str]) -> String {
    let output = checked(Command::new("docker").args(args));
    String::from_utf8(output.stdout).expect("read Docker output")
}

fn checked(cmd: &mut Command) -> Output {
    let output = cmd.output().expect("run test command");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    output
}
