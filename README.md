# tuikit

A terminal UI toolkit in Rust (on [ratatui](https://ratatui.rs)) and the tools built on it. One shared design, so every tool looks and behaves the same: colors, chrome, keys, menus.

## Tools

- **`pick`**: fuzzy picker for files, stdin, grep and git sources, with preview.
- **`pv`**: preview files in the terminal: code, Markdown, images, media, documents, tables, diffs.
- **`fe`**: file explorer.
- **`gu`**: multi-pane git screen.
- **`tb`**: table editor (round-trips Markdown tables).
- **`lv`**: log viewer (a file or a pipe, followed as it grows, one row per log with its serial number, time, level and subject, search, level filter, relative time, time zone, preview).
- **`nu`**: network connections (Wi-Fi, Bluetooth); NetworkManager and BlueZ on Linux, CoreWLAN and IOBluetooth on macOS.
- **`op`**: open files: text in `$EDITOR`, anything else with the system opener; `op --with CMD path` picks the command.
- **`mdexport`**: Markdown to PDF through Typst.

## Crates

| Crate                      | What it is                                                 |
| -------------------------- | ---------------------------------------------------------- |
| `tuikit-app`               | App runner: terminal, keymap, event loop, overlays         |
| `tuikit-clipboard`         | Copy to the system clipboard through the terminal (OSC 52) |
| `tuikit-config`            | The user's settings: a shared TOML file and one per tool   |
| `tuikit-diagnostics-panel` | Editor-independent diagnostics panel                       |
| `tuikit-files`             | File explorer panel                                        |
| `tuikit-git`               | Git status, diffs and history on gix                       |
| `tuikit-git-panel`         | Git changes panel with diff preview                        |
| `tuikit-keymap`            | Commands, bindings and key sequences, resolved to commands |
| `tuikit-nu-core`           | Connection backends for `nu`                               |
| `tuikit-pick`              | Picker library (sources, matching, preview)                |
| `tuikit-pv`                | Preview and rendering library                              |
| `tuikit-symbols-panel`     | Editor-independent symbols panel                           |
| `tuikit-tb`                | Table editing library                                      |
| `tuikit-ui`                | Shared design: theme, lists, prompts, popups, animation    |
| `tuikit-utils`             | Small shared helpers: times as people read them            |
| `tuikit-watch`             | Folder watch: native file events, debounced                |

Libraries live in `crates/`, the panels (`tuikit-*-panel`) in `crates/panels/`, the tools (`tuikit-<tool>` packages, binaries with the short names above) in `tools/`. In code the libraries keep their short names (`use ui::...`, `use pv::...`).

## API docs

`task doc` builds the API docs of every library and, next to them, a type diagram per library (`tools/erd`): the public structs, enums, traits and type aliases, grouped by module, with arrows for what a field or variant holds, what a type implements and what converts into what, including across crates (a type of a dependency is a dashed box that links to its crate), and traits mark which items an `impl` must provide. Each module's public functions are listed in a box too. Open `target/doc/index.html`, the front page that groups the crates as libraries, panels and tools. The diagrams are drawn in the browser (by Viz.js, loaded from jsDelivr with a pinned version and hash, so they need a network and JavaScript): click the title of a box to fold or unfold its rows, and boxes with many rows start folded. `erd --format svg` or `png` draws static pictures with Graphviz instead, which the dev shell has. The pages are published to GitHub Pages on every push to `main`.

## Build

```sh
cargo build --workspace
cargo test --workspace
cargo run -p tuikit-pick-cli      # any tool: tuikit-<name>-cli, tuikit-gu, tuikit-nu, tuikit-mdexport
```

With Nix, every tool is a package of the flake: `nix build .#pick` (also `pv`, `fe`, `gu`, `tb`, `lv`, `nu`, `op`, `mdexport`).

## Design

- [`docs/ui-design.md`](docs/ui-design.md): the look every tool follows.
- [`docs/usage-design.md`](docs/usage-design.md): keys, menus, shared verbs.

## Used by

[helix-improved](https://github.com/chetansinghsajwan/helix-improved) embeds the panels and the picker by path.

## License

MIT OR Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
