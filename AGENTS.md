# AGENTS.md

Instructions for AI coding agents working in this repository. Read this file
and `CONTRIBUTING.md` before making any change.

## Project

`vice-city-save-editor` is a clean-room, open-source reimplementation of a
classic GTA: Vice City save-game editor, written in Rust. It reads and edits
save files from every classic version — PC retail and Steam (`GTAVCsf*.b`)
and the Android/iOS 10th-anniversary ports (`GTA3sf*.b`) — without data
loss: untouched regions of a save are preserved byte-for-byte.

- Core library: `crates/vcsave`
- Update checker: `crates/vcse-update`
- Command line interface: `crates/vcse-cli`
- Graphical interface: `crates/vcse-gui` (egui)
- Browser editor: `crates/vcse-web` (WebAssembly, GitHub Pages)

## Hard rules

1. **Language**: write everything (code, comments, commits, docs, issues) in
   English. Never write Chinese or other non-English prose.
2. **Commits**: Conventional Commits only
   (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`, `ci:`).
3. **Push immediately** after every green build. The working environment is
   unstable; do not accumulate uncommitted work.
4. **Small files, modular layout.** Prefer several focused modules over one
   large file. Do not add large binary files (the icon under `assets/` is the
   only permitted asset).
5. **Storage discipline.** Never commit `target/` directories, build
   artifacts, or test dumps. Keep an eye on disk usage in CI and locally.
6. **Do not stop until the task is finished.** Every feature ships with tests.

## Before you push

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --workspace
cargo doc --no-deps --workspace
```

All of them must pass. CI runs the same commands.

## Code style

- Idiomatic Rust: `Result`-based errors, `Option` for absence, no `unwrap()`
  in library code paths that handle untrusted input.
- Save-file parsing treats every input as untrusted: validate sizes, offsets
  and block counts before indexing.
- The editor must round-trip unmodified bytes exactly. Any code that
  rewrites a block must only touch the field it intends to change.
- No `Manager`/`Factory`/`Helper` suffixes; name things what they are.
- Run `cargo fmt` — do not hand-format.

## Format knowledge

The save format facts (block layout, offsets, checksum) live in
`docs/FORMAT.md`. They were derived from public documentation and published
reverse-engineering of the game's own save routines (see the references in
that file). Keep that document in sync with the code: if you add a field,
document it there.

## Update notifications

`vcse-update` compares the running version against GitHub releases using
semantic versioning. Never make update checks blocking; they must fail
silently offline.
