# FoxCenter

- Read `ARCHITECTURE.md` first. User-facing text is Turkish, code and comments are English, catalog fields are Turkish.
- Check: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo nextest run && cargo deny check`
- Try: `cargo run -- kur ripgrep --dry-run --dagitim ubuntu`. Never install for real outside a container.
- After a change in `catalog/`: `tools/site.sh`
- Packages: `tools/package.sh`, then `tools/container-test.sh` (podman, real installs in throwaway containers)
- Not in 0.1: GUI, themes, privacy module, dotfiles, AI and MCP categories, dnf and pacman.
