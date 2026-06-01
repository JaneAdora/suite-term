# suite-term

Shared TUI primitives for the dashboard widget suite. One source of truth for the
helpers that used to be copy-pasted (and drift) across every repo.

- `quote` (always compiled, std-only): `shell_quote` / `quote_path` for emitted
  `cd` / `eval "$(launcher)"` commands.
- `clipboard` (feature, default): OSC 52 (`osc52_sequence` / `emit_osc52` / `copy`,
  capped at a UTF-8 char boundary) plus best-effort `wl_copy` / `wl_clear` /
  `wl_clear_after_secs`, all with stdout/stderr nulled so a wl-copy error over SSH
  can't corrupt the TUI.
- `panic-hook` (feature): `install_panic_hook()` restores the terminal on panic.

## Use

```toml
suite-term = { git = "https://github.com/JaneAdora/suite-term", rev = "<sha>", features = ["clipboard", "panic-hook"] }
```
