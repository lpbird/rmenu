# rmenu

**Cross-platform right-click context menu customization tool.**

One YAML config → works on both macOS Finder and Windows Explorer.

```
$ rmenu apply
  installed Copy File Path
  installed Open in VS Code
  installed Ghostty + Claude Code
  installed Open Terminal Here
Done!
```

## Why rmenu?

| | rmenu | Nilesoft Shell | FileMenu Tools | OpenInTerminal |
|---|---|---|---|---|
| macOS | ✅ | ❌ | ❌ | ✅ |
| Windows | ✅ | ✅ | ✅ | ❌ |
| Config as code | ✅ YAML | .nss | GUI | GUI |
| Combo actions | ✅ | ✅ | ❌ | ❌ |
| AI-driven config | ✅ `/rmenu` | ❌ | ❌ | ❌ |
| No admin needed | ✅ | ❌ | ❌ | ✅ |
| Single binary | ✅ 1.3MB | ✅ | ❌ | ✅ |

## Install

```bash
git clone https://github.com/lpbird/rmenu.git
cd rmenu
bash install.sh
```

Requires [Rust](https://rustup.rs/). The script builds from source and copies to `/usr/local/bin/`.

## Quick Start

```bash
# 1. Create default config
rmenu init

# 2. Edit to your liking
vim ~/.rmenu/config.yaml

# 3. Install to system
rmenu apply
```

Or let AI do it (in Claude Code):

```
/rmenu add a right-click menu to open files in Cursor
```

## Config Format

`~/.rmenu/config.yaml`:

```yaml
settings:
  group: "rmenu"
  submenu: false

menus:
  - name: "Copy File Path"
    target: file
    macos: "copy_to_clipboard {{path}}"
    windows: "echo {{path}} | clip"

  - name: "Open in VS Code"
    target: both
    macos: "open -a 'Visual Studio Code' {{path}}"
    windows: "code \"{{path}}\""

  - name: "Ghostty + Claude Code"
    target: folder
    macos: "/Applications/Ghostty.app/Contents/MacOS/ghostty -e bash -c \"cd {{path}} && claude\""
    windows: "start ghostty -e cmd /k \"cd /d {{path}} && claude\""

  - name: "Open Terminal Here"
    target: folder
    macos: "open -a Terminal {{path}}"
    windows: "wt -d \"{{path}}\""
```

## Template Variables

| Variable | Example | Description |
|----------|---------|-------------|
| `{{path}}` | `/Users/you/project/main.rs` | Full path |
| `{{dir}}` | `/Users/you/project` | Parent directory |
| `{{name}}` | `main.rs` | Filename with extension |
| `{{stem}}` | `main` | Filename without extension |
| `{{ext}}` | `rs` | Extension |
| `{{parent}}` | `project` | Parent directory name |

## Features

### Target types

```yaml
target: file        # Only when right-clicking files
target: folder      # Only when right-clicking folders
target: both        # Files and folders
```

### File type filters

```yaml
- name: "Run with Node"
  target: file
  filter: "*.js,*.ts"
  action: "node {{path}}"
```

### Multi-step actions

```yaml
- name: "Build & Test"
  target: folder
  macos:
    actions:
      - "cd {{path}} && cargo build"
      - "cd {{path}} && cargo test"
```

### Submenus

```yaml
- name: "Git"
  children:
    - name: "Git Pull"
      target: folder
      action: "cd {{path}} && git pull"
    - name: "Git Status"
      target: folder
      action: "cd {{path}} && git status"
```

> On macOS, submenus are flattened to `[Git] Pull` format. On Windows, they use native cascading menus.

### Platform-specific commands

```yaml
- name: "Open in Finder/Explorer"
  target: file
  macos: "open -R {{path}}"
  windows: "explorer /select,\"{{path}}\""
```

## CLI Reference

| Command | Description |
|---------|-------------|
| `rmenu init` | Create `~/.rmenu/config.yaml` with examples |
| `rmenu validate` | Check config syntax and semantics |
| `rmenu apply` | Install all menu items to system |
| `rmenu apply --dry-run` | Preview without installing |
| `rmenu apply -c path.yaml` | Use custom config file |
| `rmenu list` | List installed menu items |
| `rmenu remove` | Remove all rmenu items |
| `rmenu remove "Name"` | Remove a specific item |

## Claude Code Integration

rmenu includes a `/rmenu` slash command for Claude Code. In any Claude Code session within this project:

```
/rmenu add a menu to open folders in Warp terminal
/rmenu add a Copy File Name action
/rmenu remove the Open Terminal Here menu
/rmenu show my current config
```

Claude will read your config, make the changes, validate, and apply automatically.

## Platform Notes

### macOS

- Menu items appear under **right-click → Services**
- After `rmenu apply`, run `killall Finder` if items don't appear
- `pbcopy` doesn't work in Automator sandbox — use `copy_to_clipboard` instead
- Go to **System Settings → Keyboard → Keyboard Shortcuts → Services** to enable/reorder

### Windows

- Menu items appear directly in the Explorer right-click menu
- Uses HKCU registry — no admin privileges needed
- On Windows 11, items may be under "Show more options"
- Multi-step actions generate `.bat` scripts in `~/.rmenu/scripts/`

## FAQ

**Q: Can I add icons?**
A: On Windows, yes — use the `icon` field. macOS Quick Actions don't support custom icons.

**Q: How do I uninstall everything?**
A: `rmenu remove` cleans up all installed items. No leftover files or registry entries.

**Q: Can I share my config with my team?**
A: Yes! `~/.rmenu/config.yaml` is just a text file. Commit it to your dotfiles repo.

## License

MIT
