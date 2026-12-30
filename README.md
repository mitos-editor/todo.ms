# TODOs for Mitos

Run `:todo.list` to find `TODO`, `FIXME` and `HACK` in tracked files. Type to filter the first 200 matches, then press Enter to jump to the line. Save changes first. This command uses `git grep` from the workspace root.

## Install

Check that `ms --health --summary` shows plugin API 0.4, then run

```fish
ms --install-plugin mitos-editor/todo.ms
```

For older editors, pin a release in your [Mitos config](https://github.com/mitos-editor/mitos/blob/main/book/src/plugins.md#keep-your-plugin-list-in-configtoml).
Use [v0.3.0](https://github.com/mitos-editor/todo.ms/releases/tag/v0.3.0) for API 0.3 and [v0.1.0](https://github.com/mitos-editor/todo.ms/releases/tag/v0.1.0) for API 0.2.

In an open editor, run `:plugin-reload todo`. Only run tools in a project you trust. Use `:workspace-trust` to review access.

## Build locally

With Rust, `wasm-tools` and Mitos installed, run

```fish
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/mitos_todo.wasm -o plugin.wasm
ms --package-plugin . todo.tar.gz
```
