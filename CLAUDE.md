# rmenu

This is a cross-platform right-click context menu customization tool written in Rust.

## Architecture

- `src/config.rs` — YAML config parsing (serde)
- `src/variables.rs` — Template variable engine ({{path}}, {{name}}, etc.)
- `src/platform/macos.rs` — Generates Automator .workflow bundles in ~/Library/Services/
- `src/platform/windows.rs` — Writes HKCU registry entries (winreg crate)
- `src/commands/` — CLI commands: init, validate, apply, list, remove

## Key Decisions

- macOS: `pbcopy` does NOT work in Automator sandbox. Use `osascript` via built-in `copy_to_clipboard()`.
- macOS: Info.plist MUST have `NSServices` block. `serviceInputTypeIdentifier` must be `com.apple.Automator.fileSystemObject`.
- Windows: All registry under HKCU (no admin required). Multi-step actions generate .bat scripts.
- Template variables are replaced in shell scripts: `{{path}}` → `"$_path"` (macOS) or `%1` (Windows).

## Build & Test

```bash
cargo build --release
cargo test
./target/release/rmenu apply --dry-run
```

## Custom Slash Command

`/rmenu` — AI-driven menu configuration assistant. See `.claude/commands/rmenu.md`.
