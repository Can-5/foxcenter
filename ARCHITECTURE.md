# Architecture

`foxcenter-core` knows and does; it never prints and never asks. `foxcenter-cli` talks. The GTK window of version 0.2 will use the same core.

| Part | Job |
| --- | --- |
| `catalog/*.json` | One file per tool. Built into the program by `crates/core/build.rs` |
| `core/catalog.rs` | Reads and checks entries, filters by primary language, explains mistakes in Turkish |
| `core/engine.rs` | Makes a `Plan`, and applies it only with an `Approval` |
| `core/runner.rs` | The only door to the computer. `query` reads, `run` changes |
| `core/records.rs` | What FoxCenter installed, in `~/.local/state/foxcenter/kurulumlar.json` |
| `core/testing.rs` | A pretend computer for tests (feature `testing`) |
| `cli/args.rs`, `app.rs`, `ui.rs` | Arguments, commands and menu, terminal |
| `docs/` | The website, served by GitHub Pages. `docs/katalog.js` comes from `tools/site.sh` |

## Decisions

- **No shell.** Programs start with a list of arguments. Package names may hold only `a-z 0-9 - _`, and `--` stands before them.
- **Undo commands are made from the method, not stored in the catalog.** A catalog contribution can therefore never bring a command of its own.
- **Sudo has its own approval**, and `Engine::apply` checks both. FoxCenter refuses to install as root.
- **The record is written before the package manager starts** and removed if the package did not arrive. A closed terminal cannot leave a package that undo does not know.
- **apt is asked with `--simulate` first**, so the plan names every package that comes or goes. `--no-remove` keeps an install from removing anything.
- **cargo versions are pinned and `--locked`.** cargo checks the checksums. Build scripts still run as the user; the plan says so.
- **Programs start in `/`**, so a `.cargo/config.toml` in the current folder has no say.
- **Arguments are read by hand.** clap's messages are English, and the program speaks Turkish.
- **One static musl program** serves both DEB and RPM. Rejected: a glibc build per distribution.
- **Dry runs** use the same planning; `apply` returns before it touches anything. `--dagitim` also skips every query.
