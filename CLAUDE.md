# FoxCenter

- Read `ARCHITECTURE.md` first. User-facing text is Turkish, code and comments are English, catalog fields are Turkish.
- Check: `cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo deny check`
- The window builds only in a container: `tools/images/build.sh` once, then `tools/gui.sh clippy|test|build`
- Try: `cargo run -- kur ripgrep --dry-run --dagitim ubuntu`. Never install for real outside a container.
- After a change in `catalog/`: `tools/check-sources.sh`, `tools/site.sh`, raise `catalog.version`, `tools/sign.sh catalog`
- Release: `tools/package.sh`, `tools/flatpak.sh`, `tools/container-test.sh`, `tools/system-test.sh`, `tools/sign.sh release`
- The secret signing key is in `~/.config/foxcenter-imza/`. Never print, copy or commit it.
