use std::{
    env,
    process::{Command, ExitCode},
};

fn cargo(args: &[&str]) -> bool {
    Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .args(args)
        .status()
        .is_ok_and(|s| s.success())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["version"] => version(),
        ["check"] => check(),
        ["check", "windows"] => check_windows(),
        ["build", rest @ ..] => build(rest),
        _ => usage(),
    }
}

fn version() -> ExitCode {
    println!("{}", env!("CARGO_PKG_VERSION"));
    ExitCode::SUCCESS
}

fn check() -> ExitCode {
    exit_code(
        cargo(&["fmt", "--all", "--check"])
            && cargo(&[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ])
            && cargo(&["test", "--workspace"]),
    )
}

fn check_windows() -> ExitCode {
    let mut cmd = vec![];
    if !cfg!(windows) {
        cmd.push("xwin");
    }
    cmd.extend([
        "clippy",
        "--workspace",
        "--exclude",
        "xtask",
        "--target",
        "x86_64-pc-windows-msvc",
        "--",
        "-D",
        "warnings",
    ]);
    exit_code(cargo(&cmd))
}

fn build(mut rest: &[&str]) -> ExitCode {
    let mut cmd = vec!["build", "-p", "developer-editor"];
    let mut debug = false;
    while !rest.is_empty() {
        match rest {
            ["--debug", tail @ ..] => {
                debug = true;
                rest = tail;
            }
            ["--target", target, tail @ ..] if !target.starts_with('-') => {
                cmd.extend(["--target", target]);
                rest = tail;
            }
            _ => return usage(),
        }
    }
    if !debug {
        cmd.push("--release");
    }
    exit_code(cargo(&cmd))
}

fn usage() -> ExitCode {
    eprintln!("cargo xtask check [windows] | build [--target T] [--debug] | version");
    ExitCode::FAILURE
}

fn exit_code(ok: bool) -> ExitCode {
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
