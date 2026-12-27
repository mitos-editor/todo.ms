# TODOs for Mitos

Save your changes, then run `:todo.list` in a trusted Git workspace. Type to filter the messages. Move through the results to preview the file on the right, then press Enter to jump to the line.

| Kind | Message | Path |
| --- | --- | --- |
| TODO | Ask @sam about #42 | src/lib.rs:12 |
| FIXME | Handle an empty response | client.py:30 |
| HACK | Remove after the migration | index.js:8 |

The kind uses your theme’s info, error or warning color. If the `comment` grammar is installed, Mitos also highlights references and mentions in the message.

The plugin uses `git grep` to find tracked files, then checks the matches against Tree-sitter comment nodes. It skips strings, identifiers and files without a parser. It shows up to 200 matches from the first 1,024 candidate files. Mitos skips files larger than 2 MiB and limits each search to 32 MiB.

## Try this branch

This version needs plugin API 0.4.1 from [Mitos #1554](https://github.com/mitos-editor/mitos/pull/1554). Check your editor with `ms --health --summary`. The plugin pins the SDK from the same commit.

With Rust and `wasm-tools` installed, run these commands from this checkout.

```fish
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/mitos_todo.wasm -o plugin.wasm
ms --package-plugin . todo.tar.gz
ms --install-plugin ./todo.tar.gz
```

In an open editor, run `:plugin-reload todo`. Use `:workspace-trust` to review access.

## Install the released version

For plugin API 0.3, run `ms --install-plugin mitos-editor/todo.ms`. For API 0.2, pin [v0.1.0](https://github.com/mitos-editor/todo.ms/releases/tag/v0.1.0) in your [Mitos config](https://github.com/mitos-editor/mitos/blob/main/book/src/plugins.md#keep-your-plugin-list-in-configtoml).
