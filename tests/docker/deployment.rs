use super::*;

#[test]
#[ignore = "requires Docker"]
fn pinned_transfer_preserves_bytes_and_applies_exclusions_and_delete() {
    let fixture = Fixture::with_server(PASSPHRASE);
    let server = fixture.server.as_deref().unwrap();

    let src = fixture.dir.join("workspace/release folder");
    fs::create_dir(src.join("assets")).unwrap();
    fs::write(src.join("assets/café file.txt"), "Hello, 世界").unwrap();
    fs::write(
        src.join("data.bin"),
        (0..=255u8).cycle().take(65536).collect::<Vec<_>>(),
    )
    .unwrap();
    fs::write(src.join(".hidden"), "").unwrap();
    fs::write(src.join("skip me.txt"), "excluded").unwrap();

    docker(&["exec", server, "mkdir", "-p", DEST]);
    docker(&["exec", server, "touch", &format!("{DEST}obsolete")]);

    deploy(&mut fixture.action(), 0);

    let received = fixture.dir.join("received");
    checked(
        Command::new("docker")
            .args(["cp", &format!("{server}:{DEST}.")])
            .arg(&received),
    );

    fs::remove_file(src.join("skip me.txt")).unwrap();
    checked(Command::new("diff").arg("-r").arg(src).arg(received));
}

#[test]
#[ignore = "requires Docker"]
fn full_known_hosts_line_and_unencrypted_key() {
    let fixture = Fixture::with_server("");
    let pin = format!("[receiver]:2222 {}", fixture.read("host.pub"));

    deploy(
        fixture
            .action()
            .env("INPUT_REMOTE_KEY_PASS", "")
            .env("INPUT_KNOWN_HOSTS", pin),
        0,
    );
}

#[test]
#[ignore = "requires Docker"]
fn missing_source_propagates_rsync_status() {
    let fixture = Fixture::with_server(PASSPHRASE);
    deploy(fixture.action().args(["-e", "INPUT_PATH=missing/"]), 23);
}
