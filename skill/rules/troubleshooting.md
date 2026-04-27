---
title: Troubleshooting
impact: MEDIUM
impactDescription: Common problems and their solutions
type: capability
tags: not working, error, not showing, debug, fix, broken, missing, empty, clipboard
---

# Troubleshooting

**Impact: MEDIUM** — Solutions for common issues.

## macOS Issues

### Menu items don't appear in Finder

1. Run `killall Finder` to restart Finder
2. Check **System Settings → Keyboard → Keyboard Shortcuts → Services** — items may be unchecked
3. Run `rmenu list` to confirm items are installed
4. Run `/System/Library/CoreServices/pbs -flush` to flush the services cache

### "This service cannot run because it is not configured correctly"

The workflow file is corrupted or outdated. Fix:
```bash
rmenu remove
rmenu apply
killall Finder
```

### Clipboard copy results in empty paste

**Never use `pbcopy`** in rmenu macOS commands. It doesn't work in Automator's sandbox.

Use instead:
```yaml
macos: "copy_to_clipboard {{path}}"
```

### Items appear under Services, not at top level

This is by design. macOS only allows third-party workflows under the **Services** submenu. Apple does not provide an API to add items to the top-level context menu.

## Windows Issues

### Items don't appear in right-click menu

1. Try restarting Explorer: `taskkill /f /im explorer.exe && start explorer`
2. On Windows 11, check under **"Show more options"**
3. Run `rmenu list` to confirm items are installed

### Permission denied when applying

rmenu uses `HKEY_CURRENT_USER` — no admin should be needed. If blocked, check:
- Antivirus/security software blocking registry writes
- Group Policy restrictions (enterprise environments)

### Multi-step action doesn't work

Check the generated batch script:
```bash
dir %USERPROFILE%\.rmenu\scripts\
```
Open the `.bat` file to verify the commands are correct.

## General Issues

### Config parse error

Run `rmenu validate` for detailed error messages. Common issues:
- YAML indentation (must use spaces, not tabs)
- Missing quotes around commands with special characters
- Invalid `target` value (must be `file`, `folder`, or `both`)

### Variable not expanding

Ensure you use double curly braces: `{{path}}` not `{path}` or `$path`.

### rmenu command not found

The binary is not in PATH. Either:
```bash
# Re-run the installer
bash install.sh

# Or manually add
sudo cp target/release/rmenu /usr/local/bin/
```
