// Stand in for rsync without installing a shell or test tools in the action image.
use std::{env, fs, os::unix::fs::FileTypeExt, process::ExitCode};

fn main() -> ExitCode {
    let socket = env::var("SSH_AUTH_SOCK").expect("missing agent socket");
    assert!(
        fs::metadata(socket)
            .expect("agent socket")
            .file_type()
            .is_socket()
    );

    for name in [
        "INPUT_REMOTE_KEY",
        "INPUT_REMOTE_KEY_PASS",
        "DEPLOY_ASKPASS",
    ] {
        assert!(env::var_os(name).is_none(), "{name} leaked to rsync");
    }

    let args: Vec<_> = env::args().skip(1).collect();
    assert_eq!(args[..3], ["-az", "--filter=merge my rules", "-e"]);
    assert_eq!(
        args[4..],
        [
            "--",
            "/workspace/literal $name; build/",
            "user@domain@[::1]:/tmp/remote folder/"
        ]
    );

    println!("{}", args[3]);
    ExitCode::from(42)
}
