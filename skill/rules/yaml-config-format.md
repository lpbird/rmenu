---
title: YAML Config Format
impact: HIGH
impactDescription: Core config structure - must understand to generate any menu item
type: capability
tags: config, yaml, format, structure, settings, menus, target, filter, children, separator
---

# YAML Config Format

**Impact: HIGH** — All menu configuration lives in `~/.rmenu/config.yaml`.

## Full Structure

```yaml
# Global settings
settings:
  group: "rmenu"       # Group name (submenu parent on Windows)
  submenu: false        # Wrap in submenu (Windows only)

# Menu items
menus:
  - name: "Display Name"          # Required: shown in right-click menu
    target: file                   # Required: file | folder | both
    action: "shell command"        # Cross-platform command (same on both OS)
    macos: "mac command"           # macOS-specific command (overrides action)
    windows: "win command"         # Windows-specific command (overrides action)
    filter: "*.js,*.ts"            # Optional: only show for these extensions
    icon: "path/to/icon"           # Optional: icon (Windows only)

  - name: "Multi-step"
    target: folder
    macos:
      actions:                     # Sequential commands
        - "command1"
        - "command2"
    windows:
      actions:
        - "command1"
        - "command2"

  - name: "Parent Menu"
    children:                      # Submenu (native on Windows, flat on macOS)
      - name: "Child Item"
        target: folder
        action: "command"

  - separator: true                # Visual separator line
```

## Field Reference

| Field | Required | Type | Values |
|-------|----------|------|--------|
| `name` | Yes | string | Display text in menu |
| `target` | Yes | enum | `file`, `folder`, `both` |
| `action` | No* | string | Cross-platform shell command |
| `macos` | No* | string or object | macOS-specific command |
| `windows` | No* | string or object | Windows-specific command |
| `filter` | No | string | Comma-separated globs: `"*.js,*.ts"` |
| `icon` | No | string | Icon path (Windows only) |
| `children` | No | array | Nested menu items |
| `separator` | No | bool | `true` for separator line |

*At least one of `action`, `macos`, or `windows` is required (unless `children` is set).

## Priority Order

When both `action` and platform-specific fields exist:
1. `macos:` / `windows:` takes priority on its respective platform
2. `action:` is the fallback for both platforms
