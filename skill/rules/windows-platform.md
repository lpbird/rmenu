---
title: Windows Platform
impact: HIGH
impactDescription: Windows-specific registry behavior and Win11 considerations
type: capability
tags: windows, explorer, registry, hkcu, context menu, win11, bat, script, submenu
---

# Windows Platform

**Impact: HIGH** — Windows uses HKCU registry entries, no admin required.

## How It Works

`rmenu apply` writes registry keys under `HKEY_CURRENT_USER\Software\Classes\`:

| Target | Registry Path |
|--------|---------------|
| `file` | `HKCU\Software\Classes\*\shell\` |
| `folder` | `HKCU\Software\Classes\Directory\shell\` |
| `both` | Both of the above |
| `background` | `HKCU\Software\Classes\Directory\Background\shell\` |

## Single Commands

```yaml
windows: "code \"{{path}}\""
windows: "wt -d \"{{path}}\""
windows: "echo {{path}} | clip"
```

## Multi-Step Actions

When using `actions` array, rmenu generates a `.bat` script in `~/.rmenu/scripts/`:

```yaml
windows:
  actions:
    - "cd /d {{path}}"
    - "git pull"
    - "code ."
```

## Submenus

Windows supports **native cascading submenus** via `SubCommands` registry value:

```yaml
- name: "Git"
  children:
    - name: "Git Pull"
      target: folder
      action: "cd {{path}} && git pull"
```

## Windows 11

- Custom items appear in the classic menu by default
- Users may need to click **"Show more options"** to see them
- No extra configuration needed — same registry paths work

## Clipboard

```yaml
# ✅ Works on Windows
windows: "echo {{path}} | clip"
```

## Troubleshooting

| Symptom | Fix |
|---------|-----|
| Items don't appear | Restart Explorer or log out/in |
| Items only in "Show more options" | Normal for Win11 — no workaround |
| Permission denied | Shouldn't happen — uses HKCU (no admin). Check antivirus |
| Batch script errors | Check `~/.rmenu/scripts/` for generated .bat files |
