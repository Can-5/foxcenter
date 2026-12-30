# Architecture

`foxcenter-core` knows and does; it never prints and never asks. `foxcenter-cli` talks in the terminal, `foxcenter-gui` in a GTK 4 window. Both share the record of what was done.

| Part | Job |
| --- | --- |
| `catalog/*.json` | One file per tool. Built into the program by `crates/core/build.rs` |
| `core/catalog.rs` | Reads and checks entries, filters by primary language, explains mistakes in Turkish |
| `core/engine.rs` | Makes a `Plan`, and applies it only with an `Approval` |
| `core/managers.rs`, `method.rs` | The commands of apt, dnf, pacman, flatpak, cargo, npm and pipx |
| `core/modules.rs`, `steps.rs` | The modules, and the system steps of the privacy module |
| `core/hardware.rs` | Reads which processor and graphics card there is, for driver suggestions |
| `core/dotfiles.rs` | Copies settings from a git repository, keeps the old files, brings them back |
| `core/update.rs` | The signed catalog: commands to fetch it, signature and version check |
| `core/runner.rs` | The only door to the computer. `query` reads, `run` changes. Leaves a Flatpak through `flatpak-spawn` |
| `core/records.rs` | What FoxCenter did, in `~/.local/state/foxcenter/kurulumlar.json` |
| `core/testing.rs` | A pretend computer for tests (feature `testing`) |
| `cli/args.rs`, `app.rs`, `ui.rs` | Arguments, commands and menu, terminal |
| `gui/window.rs`, `sheet.rs` | Pages, and the dialog that every change goes through |
| `gui/work.rs`, `look.rs`, `settings.rs` | Core calls away from the window's thread, themes, preferences |
| `docs/` | The website, served by GitHub Pages. `katalog.js` comes from `tools/site.sh`, `katalog.json` from `tools/sign.sh`. `hareket.js` only adds movement; the page is complete without it |

## Decisions

- **No shell.** Programs start with a list of arguments. Package names may hold only `a-z 0-9 - _`, and `--` stands before them.
- **Undo commands are made from the method, not stored in the catalog.** A catalog contribution can therefore never bring a command of its own.
- **Sudo has its own approval**, and `Engine::apply` checks both. FoxCenter refuses to install as root.
- **The record is written before the package manager starts** and removed if the package did not arrive. A closed terminal cannot leave a package that undo does not know.
- **apt, dnf and pacman are asked for a simulation first**, so the plan names every package that comes or goes. `--no-remove` keeps an install from removing anything.
- **cargo, npm and pipx versions are pinned**, cargo also `--locked`. Their packages can still run code of their own while they install; the plan says so.
- **Programs start in `/`**, so a `.cargo/config.toml` in the current folder has no say.
- **Arguments are read by hand.** clap's messages are English, and the program speaks Turkish.
- **The terminal program is one static musl file** for DEB, RPM and Arch. The window is built once against Ubuntu 24.04, the oldest supported GTK, and runs on everything newer. Debian 12 is too old for it.
- **Dry runs** use the same planning; `apply` returns before it touches anything. `--dagitim` also skips every query.
- **The window asks with pkexec**, so FoxCenter never sees a password and never runs as root itself.
- **The catalog is signed with minisign.** The public key is built in (`catalog.pub`); the secret key is outside the repository. A catalog that is older than the one in use is refused, and the kept one is verified again at every start. curl fetches it, so there is no network code in FoxCenter.
- **The Flatpak is packaging, not protection.** `org.freedesktop.Flatpak` lets it start programs of the host, which is its job.
- **Not included:** snap, extensions of single editors, signed RPM and DEB files.
