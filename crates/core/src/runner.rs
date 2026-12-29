use std::{env, fmt, io, os::unix::fs::MetadataExt, os::unix::fs::PermissionsExt, process};

/// One program with its arguments. It never passes through a shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cmd {
    pub program: String,
    pub args: Vec<String>,
}

impl Cmd {
    pub fn new(program: &str, args: &[&str]) -> Self {
        Self {
            program: program.into(),
            args: args.iter().map(|&arg| arg.into()).collect(),
        }
    }
}

/// Exactly what is run. Catalog names hold no character that would need quoting.
impl fmt::Display for Cmd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.program)?;
        self.args.iter().try_for_each(|arg| write!(f, " {arg}"))
    }
}

#[derive(Debug, Clone, Default)]
pub struct Reply {
    pub ok: bool,
    pub out: String,
    pub err: String,
}

/// The only door to the computer. Tests put a pretend computer behind it.
pub trait Runner {
    fn has(&self, program: &str) -> bool;
    fn is_root(&self) -> bool;
    /// Reads something, changes nothing.
    fn query(&self, cmd: &Cmd) -> io::Result<Reply>;
    /// Changes the computer. Output goes to the user's screen. Tells whether it succeeded.
    fn run(&self, cmd: &Cmd) -> io::Result<bool>;
}

pub struct SystemRunner;

impl SystemRunner {
    /// Runs in `/`, so a `.cargo/config.toml` or `rust-toolchain.toml` in the current folder has no say.
    fn command(cmd: &Cmd) -> process::Command {
        let mut command = process::Command::new(&cmd.program);
        command.args(&cmd.args).current_dir("/");
        command
    }
}

impl Runner for SystemRunner {
    fn has(&self, program: &str) -> bool {
        env::split_paths(&env::var_os("PATH").unwrap_or_default())
            .filter(|folder| folder.is_absolute())
            .filter_map(|folder| folder.join(program).metadata().ok())
            .any(|file| file.is_file() && file.permissions().mode() & 0o111 != 0)
    }

    fn is_root(&self) -> bool {
        // The owner of /proc/self is the effective user.
        std::fs::metadata("/proc/self").is_ok_and(|me| me.uid() == 0)
    }

    fn query(&self, cmd: &Cmd) -> io::Result<Reply> {
        let output = Self::command(cmd)
            .env("LC_ALL", "C")
            .stdin(process::Stdio::null())
            .output()?;
        Ok(Reply {
            ok: output.status.success(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }

    fn run(&self, cmd: &Cmd) -> io::Result<bool> {
        Ok(Self::command(cmd).status()?.success())
    }
}
