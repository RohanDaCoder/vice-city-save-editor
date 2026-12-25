# Contributing to vice-city-save-editor

Thanks for contributing! This project is a clean-room Rust reimplementation of
a classic GTA: Vice City save editor for PC save files (`GTAVCsf*.b`).

## Getting started

```bash
git clone https://github.com/RohanDaCoder/vice-city-save-editor.git
cd vice-city-save-editor
cargo build --workspace
cargo test --workspace
```

The workspace contains five crates:

| Crate | Purpose |
| --- | --- |
| `crates/vcsave` | Save-file parser/editor core (no I/O framework dependencies) |
| `crates/vcse-update` | Semantic-version update checks against GitHub Releases |
| `crates/vcse-cli` | Command line interface (clap) |
| `crates/vcse-gui` | Desktop GUI (egui) |
| `crates/vcse-web` | Browser editor (WebAssembly via trunk, deployed to Pages) |

## Ground rules

- **English only** in code, comments, commit messages, and documentation.
- **Conventional Commits**: `feat:`, `fix:`, `docs:`, `test:`, `refactor:`,
  `chore:`, `ci:` — see https://www.conventionalcommits.org.
- **Modular files.** Split large implementations into focused modules rather
  than growing one file.
- **No large binaries.** `assets/icon.ico` is the only asset; nothing else
  belongs in the repository.
- **Back up your work**: push after every green change. CI is the source of
  truth for "green".

## Before opening a pull request

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --workspace
```

CI runs `cargo fmt --check`, clippy with `-D warnings`, the full test suite
and a doc build. PRs that fail any of these are not merged.

## Testing expectations

- Every parser field getter/setter in `vcsave` needs a unit test.
- Anything that writes to a save file needs a round-trip test that proves
  unmodified bytes stay identical.
- New CLI subcommands need an integration test exercising `--help` at
  minimum, plus a functional test on a generated fixture save.

## Save-file safety

Treat every save file as precious user data:

1. The library must never rewrite bytes it was not asked to change.
2. The CLI writes to the requested output path only (default: in place is
   forbidden unless `--force`/`-o` semantics say otherwise — see README).
3. Checksums are recomputed on save; a mismatch on load is reported, not
   silently repaired (repair is an explicit `fix` command).

## Format documentation

Field offsets and block layout are documented in `docs/FORMAT.md`. If you add
or fix a field, update that document in the same commit.
