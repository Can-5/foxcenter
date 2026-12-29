//! FoxCenter on the command line. Everything it does lives in `foxcenter-core`; this only talks.

mod app;
mod args;
#[cfg(test)]
mod tests;
mod ui;

use app::App;
use foxcenter_core::{Distro, Hardware, SystemRunner};
use std::{
    env,
    io::{self, IsTerminal},
    path::PathBuf,
    process::ExitCode,
};

fn main() -> ExitCode {
    let args = env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned());
    let set = |name| env::var_os(name).is_some_and(|value| !value.is_empty());
    let terminal = io::stdout().is_terminal();
    let ui = ui::Ui {
        input: &mut io::stdin().lock(),
        out: &mut io::stdout(),
        err: &mut io::stderr(),
        color: terminal && !set("NO_COLOR") && env::var_os("TERM").is_none_or(|term| term != "dumb"),
        interactive: terminal && io::stdin().is_terminal(),
    };
    let folder = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    let Some(home) = folder("HOME") else {
        ui.err
            .write_all("Hata: HOME ortam değişkeni ayarlı değil.\n".as_bytes())
            .ok();
        return ExitCode::from(app::FAILED);
    };
    // The standard says to ignore a relative XDG_STATE_HOME. Inside a Flatpak it points into the sandbox.
    let state = folder("XDG_STATE_HOME")
        .filter(|_| !SystemRunner::is_sandboxed())
        .unwrap_or_else(|| home.join(".local/state"));
    let runner = SystemRunner::new();
    let mut app = App {
        ui,
        runner: &runner,
        distro: Distro::detect(&runner),
        hardware: Hardware::detect(),
        home,
        state: state.join("foxcenter"),
    };
    ExitCode::from(app.run(args))
}
