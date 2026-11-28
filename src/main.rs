use eyre::eyre;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::{Command, ExitCode};
use tempfile::TempDir;

struct Args {
    masks: Vec<OsString>,
    program: OsString,
    program_args: Vec<OsString>,
}

fn main() -> eyre::Result<ExitCode> {
    let args = parse_args(std::env::args_os())?;

    let pid = std::process::id();
    let tempdir = TempDir::with_prefix(format!("binmask-{pid}-"))?;

    for mask in args.masks {
        ensure_binary_name(&mask)?;

        let path = tempdir.path().join(mask);
        // TODO: support more OS (std::os::{win,osx,..})
        // TODO: support custom mocks (foo:true, bar:/bin/false, ..)
        std::os::unix::fs::symlink("/bin/true", &path)?;
    }

    let mut paths = vec![tempdir.path().to_path_buf()];
    let path = std::env::var_os("PATH").expect("'PATH' expected??");
    paths.extend(std::env::split_paths(&path));
    let path = std::env::join_paths(paths)?;

    let mut child = Command::new(args.program)
        .args(args.program_args)
        .env("PATH", path)
        .spawn()?;
    child.wait()?;

    Ok(ExitCode::SUCCESS)
}

fn parse_args(args: impl IntoIterator<Item = OsString>) -> eyre::Result<Args> {
    let mut masks = Vec::new();

    let mut args = args.into_iter().skip(1);
    loop {
        let Some(arg) = args.next() else {
            return Err(eyre!("no '--' part found"));
        };

        if arg == "--" {
            break;
        }

        masks.push(arg)
    }

    let Some(program) = args.next() else {
        return Err(eyre!("no command given"));
    };

    let program_args = args.collect();

    Ok(Args {
        masks,
        program,
        program_args,
    })
}

fn ensure_binary_name(arg: &OsStr) -> eyre::Result<()> {
    let path = Path::new(arg);

    if path.components().count() != 1 {
        return Err(eyre!("invalid mask"));
    }

    if path == "." {
        return Err(eyre!("invalid mask"));
    }

    if path == ".." {
        return Err(eyre!("invalid mask"));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_binary_name() {}
}
