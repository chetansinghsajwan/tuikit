# Style guide

The source of truth for style in this repo. General rules live in the author's global agent
instructions; this file holds what is specific to tuikit.

## Tooling

Run everything through Taskfile tasks inside the dev shell (`nix develop`): `task fmt`,
`task clippy`, `task test`, `task scan`, `task check`. Hooks and CI call these tasks, never the raw
tools.

| Language       | Format    | Lint               |
| -------------- | --------- | ------------------ |
| GitHub Actions | yamlfmt   | actionlint, zizmor |
| Markdown       | dprint    | rumdl              |
| Nix            | alejandra | statix, deadnix    |
| Rust           | rustfmt   | clippy             |
| TOML           | taplo     | taplo              |
| YAML           | yamlfmt   | none exists        |
| JavaScript     | none      | none               |

The only JavaScript is two small scripts: the diagram page's (`tools/erd/src/diagrams.js`, embedded in the page by `erd`) and the list of headings of the rustdoc pages (`docs/rustdoc-toc.js`, added by `task doc`); both are hand-formatted, and no formatter or linter is set up for them.

`task doc` (the API docs and diagrams) is not part of `check`, because it builds every crate and
takes minutes; the Docs workflow runs it on every push to `main` and fails on a broken link.
The pre-push hook runs `task check` only; CI runs `task test`, because compiling and running every
test makes a push take minutes. Spelling is checked with typos. Tests run with cargo-nextest. Scans: cargo-deny and osv-scanner
for dependencies, gitleaks for secrets, semgrep for SAST.

## Rust

- **Doc comments:** put a `///` doc comment on every function, type and module (`//!` at the top of
  the file), public or private, and on non-obvious constants. Say what it is for and why it
  exists, in simple language, not what each line does.
- **Spacing:** space code out for the human reader. Put a blank line between struct fields, enum
  variants and trait items that each carry a doc comment or attributes, and between the logical
  steps of a function body (setup, the work, the result). `rustfmt` neither adds nor removes these
  lines.
- **Grouped constants:** related constants (a tool's exit codes) live in one type, not as loose
  `const`s: `app::exit::Exit` holds the exit codes every tool uses.
- **Docs name no consumer:** the docs of a crate never name a tool or another crate that uses it, and
  never say "used by"; the API docs show callers on each item (scraped examples). The one exception
  is the program a function launches (the runner's palette runs `pick`), whose name is its interface.
- **Tests:** a `#[test]` function whose name already says what it checks needs no doc comment.
- **Comments:** prefer `//` line comments over block comments.
- **Errors:** no `unwrap()` in production code; use `?`, or `expect` with the reason it cannot
  fail. Tests may unwrap.
- **No silent failures:** never swallow an error or an invalid input (`let _ =`, `.ok()`,
  `unwrap_or_default()` on a failed read, `Err(_) => {}`, a `continue` on a value the user gave).
  Return it, or log it (`log::warn!`) and show the user a notice. A mistake in a tool's own tables
  (`Keymap::new`) panics with the reason. Only a missing file counts as empty (`NotFound`); an
  unreadable one is an error, and a failed read is never saved over. Ignoring an error is fine
  for cleanup, a closed channel and the terminal restore, with a comment that says so.
- **Format:** `rustfmt.toml` sets the width (100) and heuristics; do not override it per file.
- **Module files:** a module that has a directory keeps its own file inside it as `mod.rs`
  (`app/mod.rs` next to `app/tests.rs`), never beside it as `app.rs`.
- **Names:** follow the `naming` skill (`~/.agents/skills/naming`): a count ends in `_count`, a size
  in `_size`, commands are verb phrases (`move_to_top`), callbacks start with `on_`.
- **Logging:** use the `log` macros (the file log of the tool, `app::logs`), never `eprintln!`
  while the app draws. `error` for what ends the run, `warn` for what failed and was worked around
  (a command that exited non-zero, a file that could not be saved), `info` for what the user
  started (a command run for them, a write to a remote), `debug` for the rest (each command, each
  read command). Never log in a loop that runs every tick, and never log file contents or secrets.

## Commits

Conventional Commits, verified by `cog verify` in the commit-msg hook.

## Temp files

Use `.tmp/` in the repo root. It is git-ignored and excluded from the formatters and linters.
