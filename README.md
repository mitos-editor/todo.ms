# TODOs for Mitos

Run `:todo.list` to find `TODO`, `FIXME` and `HACK` in tracked files. Type to filter the first 200 matches, then press Enter to jump to the line. Save changes first. This command uses `git grep` from the workspace root.

## Install

Use the experimental Mitos plugin API 0.2. Check your version with
`ms --health --summary`.

```fish
ms --install-plugin mitos-editor/todo.ms
```

In an open editor, run `:plugin-reload todo`. Only run tools in a project you trust. Use `:workspace-trust` to review access.

## Build locally

With Rust, `wasm-tools` and Mitos installed, run

```fish
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/mitos_todo.wasm -o plugin.wasm
ms --package-plugin . todo.tar.gz
```
