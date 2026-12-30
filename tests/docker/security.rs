use super::*;

#[test]
#[ignore = "requires Docker"]
fn missing_pins_fail_before_authentication() {
    let fixture = Fixture::new();
    let log = deploy(&mut fixture.action(), 1);
    assert!(log.contains("known_hosts is required"), "{log}");
}

#[test]
#[ignore = "requires Docker"]
fn explicit_opt_out_warns_and_permits_deployment() {
    let fixture = Fixture::with_server(PASSPHRASE);

    let log = deploy(
        fixture
            .action()
            .env("INPUT_KNOWN_HOSTS", "")
            .args(["-e", "INPUT_ALLOW_INSECURE_HOST_KEY=true"]),
        0,
    );

    assert!(log.contains("verification explicitly disabled"), "{log}");
}

#[test]
#[ignore = "requires Docker"]
fn wrong_pin_blocks_deployment_even_with_opt_out() {
    let fixture = Fixture::with_server(PASSPHRASE);

    let (status, log) = run_action(
        fixture
            .action()
            .env("INPUT_KNOWN_HOSTS", fixture.read("key.pub"))
            .args(["-e", "INPUT_ALLOW_INSECURE_HOST_KEY=true"]),
    );

    // rsync reports either a closed transport or the SSH exit status.
    assert!(matches!(status, 12 | 255), "{log}");
    assert!(log.contains("Host key verification failed"), "{log}");
}

#[test]
#[ignore = "requires Docker"]
fn bad_passphrase_fails_without_logging_credentials() {
    let fixture = Fixture::with_keys(PASSPHRASE);

    let log = deploy(
        fixture
            .action()
            .env("INPUT_REMOTE_KEY_PASS", "wrong password")
            .args(["-e", "INPUT_DEBUG=true"]),
        1,
    );

    assert!(!log.contains("wrong password"));
    assert!(log.contains("ssh-add failed"));
}

#[test]
#[ignore = "requires Docker"]
fn invalid_inputs_fail_before_authentication() {
    let fixture = Fixture::new();

    for invalid in [
        "REMOTE_PORT=0",
        "REMOTE_PORT=65536",
        "REMOTE_USER=-bad",
        "REMOTE_HOST=bad host",
        "REMOTE_PATH=  ",
        "LOG_LEVEL=bad level",
        "SWITCHES=\"",
    ] {
        let log = deploy(
            fixture.action().args(["-e", &format!("INPUT_{invalid}")]),
            1,
        );
        assert!(log.contains("invalid"), "{invalid}: {log}");
    }
}

#[test]
#[ignore = "requires Docker"]
fn rsync_receives_literal_arguments_and_agent_socket_without_credentials() {
    let fixture = Fixture::with_keys(PASSPHRASE);
    let stub = fixture.dir.join("rsync");

    checked(
        Command::new("rustc")
            .args([
                "--edition",
                "2024",
                "-C",
                "target-feature=+crt-static",
                "tests/fixtures/rsync_stub.rs",
                "-o",
            ])
            .arg(&stub),
    );

    let action = || {
        let mut cmd = fixture.action();
        cmd.args(["-v", &format!("{}:/usr/bin/rsync:ro", stub.display())])
            .args(["-e", "INPUT_REMOTE_HOST=[::1]"])
            .args(["-e", "INPUT_REMOTE_USER=user@domain"])
            .args(["-e", "INPUT_PATH=literal $name; build/"])
            .args(["-e", "INPUT_SWITCHES=-az --filter=\"merge my rules\""])
            .args(["-e", "INPUT_LOG_LEVEL=INFO"])
            .args(["-e", "INPUT_RSH=-o ConnectTimeout=3"]);
        cmd
    };

    let log = deploy(&mut action(), 42);
    assert!(log.contains("LogLevel=INFO") && log.contains("ConnectTimeout=3"));
    assert!(!log.contains("ssh-rsa"));

    let log = deploy(
        action().args([
            "-e",
            "INPUT_DEBUG=true",
            "-e",
            "INPUT_LEGACY_ALLOW_RSA_HOSTKEYS=true",
        ]),
        42,
    );

    assert!(log.contains("LogLevel=DEBUG") && log.contains("ssh-rsa"));
}
