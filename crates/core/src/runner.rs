use std::{
    env, fmt, fs,
    io::{self, BufRead, BufReader, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// One program with its arguments. It never passes through a shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cmd {
    pub program: String,
    pub args: Vec<String>,
    /// Text handed to the program, as the content of a settings file for `tee`.
    pub input: Option<String>,
}

impl Cmd {
    pub fn new(program: &str, args: &[&str]) -> Self {
        Self {
            program: program.into(),
            args: args.iter().map(|&arg| arg.into()).collect(),
            input: None,
        }
    }

    pub fn with_input(mut self, text: &str) -> Self {
        self.input = Some(text.into());
        self
    }
}

/// Exactly what is run, quoted as a shell would need it, so that it can be copied.
impl fmt::Display for Cmd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.program)?;
        for arg in &self.args {
            let plain = |c: char| c.is_alphanumeric() || "-_=./:@,%+~".contains(c);
            if !arg.is_empty() && arg.chars().all(plain) {
                write!(f, " {arg}")?;
            } else {
                write!(f, " '{}'", arg.replace('\'', r"'\''"))?;
            }
        }
        Ok(())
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
    fn read(&self, file: &Path) -> Option<String>;
    fn env(&self, name: &str) -> Option<String>;
    /// Reads something, changes nothing.
    fn query(&self, cmd: &Cmd) -> io::Result<Reply>;
    /// Changes the computer. Output goes to the user's screen. Tells whether it succeeded.
    fn run(&self, cmd: &Cmd) -> io::Result<bool>;
}

type Listener = Box<dyn Fn(&str)>;

/// This computer. Inside a Flatpak that is the system around it, reached with `flatpak-spawn --host`.
#[derive(Default)]
pub struct SystemRunner {
    sandboxed: bool,
    /// Gets the output line by line in place of the terminal.
    listener: Option<Listener>,
}

impl SystemRunner {
    pub fn new() -> Self {
        Self {
            sandboxed: Self::is_sandboxed(),
            listener: None,
        }
    }

    pub fn with_listener(listener: impl Fn(&str) + 'static) -> Self {
        Self {
            listener: Some(Box::new(listener)),
            ..Self::new()
        }
    }

    pub fn is_sandboxed() -> bool {
        Path::new("/.flatpak-info").exists()
    }

    /// Runs in `/`, so that settings lying in the current folder (`.cargo/config.toml`, `.npmrc`) have no say.
    fn command(&self, cmd: &Cmd, plain_language: bool) -> Command {
        let mut command;
        if self.sandboxed {
            command = Command::new("flatpak-spawn");
            command.args(["--host", "--watch-bus", "--directory=/"]);
            if plain_language {
                command.arg("--env=LC_ALL=C.UTF-8");
            }
            command.arg(&cmd.program);
        } else {
            command = Command::new(&cmd.program);
            if plain_language {
                command.env("LC_ALL", "C.UTF-8");
            }
        }
        command.args(&cmd.args).current_dir("/");
        command
    }

    fn listen(&self, mut command: Command, input: Option<&str>, listener: &Listener) -> io::Result<bool> {
        let (reader, writer) = io::pipe()?;
        command.stdout(writer.try_clone()?).stderr(writer);
        command.stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });
        let mut child = command.spawn()?;
        // The command holds the other end of the pipe; without this the loop below would never end.
        drop(command);
        if let (Some(input), Some(mut stdin)) = (input, child.stdin.take()) {
            stdin.write_all(input.as_bytes())?;
        }
        for line in BufReader::new(reader).split(b'\n') {
            let line = String::from_utf8_lossy(&line?).into_owned();
            // Progress bars rewrite their line with \r; only the last state counts.
            let line = line
                .trim_end_matches('\r')
                .rsplit('\r')
                .next()
                .unwrap_or_default();
            listener(&line.replace(|c: char| c.is_control() && c != '\t', ""));
        }
        Ok(child.wait()?.success())
    }
}

impl Runner for SystemRunner {
    fn has(&self, program: &str) -> bool {
        let folders: Vec<PathBuf> = if self.sandboxed {
            // A program of the sandbox is of no use, so look where the host keeps its own.
            let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
            ["/run/host/usr/bin", "/run/host/usr/sbin"]
                .map(PathBuf::from)
                .into_iter()
                .chain([home.join(".cargo/bin"), home.join(".local/bin")])
                .collect()
        } else {
            env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect()
        };
        folders
            .iter()
            .filter(|folder| folder.is_absolute())
            .filter_map(|folder| folder.join(program).metadata().ok())
            .any(|file| file.is_file() && file.permissions().mode() & 0o111 != 0)
    }

    fn is_root(&self) -> bool {
        // The owner of /proc/self is the effective user.
        fs::metadata("/proc/self").is_ok_and(|me| me.uid() == 0)
    }

    fn read(&self, file: &Path) -> Option<String> {
        if self.sandboxed && file.starts_with("/etc") {
            return fs::read_to_string(Path::new("/run/host").join(file.strip_prefix("/").ok()?)).ok();
        }
        fs::read_to_string(file).ok()
    }

    fn env(&self, name: &str) -> Option<String> {
        env::var(name).ok().filter(|value| !value.is_empty())
    }

    fn query(&self, cmd: &Cmd) -> io::Result<Reply> {
        let output = self.command(cmd, true).stdin(Stdio::null()).output()?;
        Ok(Reply {
            ok: output.status.success(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }

    fn run(&self, cmd: &Cmd) -> io::Result<bool> {
        let mut command = self.command(cmd, false);
        if let Some(listener) = &self.listener {
            return self.listen(command, cmd.input.as_deref(), listener);
        }
        let Some(input) = &cmd.input else {
            return Ok(command.status()?.success());
        };
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::null()).spawn()?;
        let written = child
            .stdin
            .take()
            .map_or(Ok(()), |mut stdin| stdin.write_all(input.as_bytes()));
        let ok = child.wait()?.success();
        written.map(|()| ok)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    fn heard(cmd: &Cmd) -> (bool, Vec<String>) {
        let lines = Rc::new(RefCell::new(Vec::new()));
        let sink = lines.clone();
        let ok = SystemRunner::with_listener(move |line| sink.borrow_mut().push(line.to_owned())).run(cmd);
        (ok.unwrap(), lines.take())
    }

    #[test]
    fn a_listener_hears_both_streams_and_the_result() {
        let (ok, lines) = heard(&Cmd::new("printf", &["a\n10%%\r50%%\r100%%\n\\033[1mson"]));
        assert!(ok);
        assert_eq!(lines, ["a", "100%", "[1mson"]);
        let (ok, lines) = heard(&Cmd::new("ls", &["/boyle-bir-yer-yok"]));
        assert!(!ok && lines[0].contains("boyle-bir-yer-yok"));
    }

    #[test]
    fn input_reaches_the_program() {
        assert_eq!(
            heard(&Cmd::new("cat", &[]).with_input("bir\niki\n")).1,
            ["bir", "iki"]
        );
    }
}
