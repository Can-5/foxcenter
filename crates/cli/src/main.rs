//! FoxCenter on the command line. Everything it does lives in `foxcenter-core`; this only talks.

mod app;
mod args;
#[cfg(test)]
mod tests;
mod ui;

use app::App;
use foxcenter_core::{Distro, Records, SystemRunner};
use std::{
    env,
    io::{self, IsTerminal},
    path::{Path, PathBuf},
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
    let Some(state) = state_folder() else {
        ui.err
            .write_all("Hata: HOME ortam değişkeni ayarlı değil.\n".as_bytes())
            .ok();
        return ExitCode::from(app::FAILED);
    };
    let mut app = App {
        ui,
        runner: &SystemRunner,
        distro: Distro::detect(Path::new("/etc/os-release")),
        records: Records::at(state.join("foxcenter/kurulumlar.json")),
    };
    ExitCode::from(app.run(args))
}

/// `$XDG_STATE_HOME`, or where it is by default. The standard says to ignore relative paths.
fn state_folder() -> Option<PathBuf> {
    let folder = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    folder("XDG_STATE_HOME").or_else(|| Some(folder("HOME")?.join(".local/state")))
}
