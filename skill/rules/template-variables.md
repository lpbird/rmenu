---
title: Template Variables
impact: HIGH
impactDescription: Variables that expand to actual file/folder paths at runtime
type: capability
tags: path, dir, name, stem, ext, parent, variable, placeholder, template
---

# Template Variables

**Impact: HIGH** — Use these in any command. They expand to the actual path of the right-clicked file/folder.

## Variable Table

| Variable | For `/Users/me/project/main.rs` | Description |
|----------|--------------------------------|-------------|
| `{{path}}` | `/Users/me/project/main.rs` | Full absolute path |
| `{{dir}}` | `/Users/me/project` | Parent directory path |
| `{{name}}` | `main.rs` | Filename with extension |
| `{{stem}}` | `main` | Filename without extension |
| `{{ext}}` | `rs` | File extension (no dot) |
| `{{parent}}` | `project` | Parent directory name only |

## For Folders

When right-clicking a folder `/Users/me/project`:

| Variable | Value |
|----------|-------|
| `{{path}}` | `/Users/me/project` |
| `{{dir}}` | `/Users/me/project` (same as path for folders) |
| `{{name}}` | `project` |
| `{{parent}}` | `me` |

## Usage in Commands

Just place variables anywhere in your command string:

```yaml
macos: "open -a 'Visual Studio Code' {{path}}"
windows: "code \"{{path}}\""
action: "cd {{dir}} && git status"
```

## Important Notes

- Variables work in `action`, `macos`, `windows`, and inside `actions` arrays
- On macOS, variables are automatically quoted with `"$_var"` to handle spaces and CJK characters
- On Windows, variables expand to `%1` (file path) or `%V` (directory path)
- **Do NOT manually quote** variables in config — rmenu handles quoting per platform
