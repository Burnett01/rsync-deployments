use std::{env, os::unix::process::CommandExt, process::Command};

fn main() -> Result<(), &'static str> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [ssh, src, dst] = args.as_slice() else {
        return Err("expected SSH command, source and destination");
    };

    let switches = env::var("INPUT_SWITCHES").map_err(|_| "missing or invalid switches")?;
    let options = shlex::split(&switches).ok_or("invalid quoting in switches")?;

    let error = Command::new("rsync")
        .args(options)
        .args(["-e", ssh, "--", src, dst])
        .exec();

    eprintln!("Cannot start rsync: {error}");
    std::process::exit(127);
}
