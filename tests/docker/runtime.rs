use super::*;

#[test]
#[ignore = "requires Docker"]
fn executable_directories_contain_only_deployment_tools() {
    let fixture = Fixture::new();
    let archive = fixture.dir.join("runtime.tar");

    docker(&["create", "--name", &fixture.client, &client_image()]);
    checked(
        Command::new("docker")
            .args(["export", &fixture.client, "-o"])
            .arg(&archive),
    );

    let listing = checked(Command::new("tar").arg("-tf").arg(archive));
    let files = String::from_utf8(listing.stdout).unwrap();
    let mut bins: Vec<_> = files
        .lines()
        .filter(|file| {
            !file.ends_with('/') && file.split('/').any(|part| matches!(part, "bin" | "sbin"))
        })
        .collect();
    bins.sort_unstable();

    assert_eq!(
        bins,
        [
            "usr/bin/rsync",
            "usr/bin/ssh",
            "usr/bin/ssh-add",
            "usr/bin/ssh-agent",
            "usr/local/bin/rsync-deploy"
        ]
    );
}
