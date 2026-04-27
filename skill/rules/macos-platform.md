---
title: macOS Platform
impact: HIGH
impactDescription: Critical macOS-specific behavior and workarounds
type: capability
tags: macos, finder, automator, workflow, services, quick actions, pbcopy, osascript, clipboard
---

# macOS Platform

**Impact: HIGH** — macOS has unique constraints due to Automator sandbox.

## How It Works

`rmenu apply` generates Automator Quick Action `.workflow` bundles in `~/Library/Services/`. These appear in Finder under **right-click → Services**.

## Critical: Clipboard Operations

**`pbcopy` does NOT work in Automator's sandboxed environment.**

Use the built-in helper instead:

```yaml
# ✅ CORRECT — uses osascript under the hood
macos: "copy_to_clipboard {{path}}"

# ❌ WRONG — silent failure, clipboard stays empty
macos: "echo {{path}} | pbcopy"
```

`copy_to_clipboard` is automatically injected into every generated shell script. It accepts one argument.

## Opening Applications

```yaml
# Open file/folder in an app
macos: "open -a 'Visual Studio Code' {{path}}"
macos: "open -a Cursor {{path}}"
macos: "open -a Terminal {{path}}"

# Reveal in Finder (don't open, just select)
macos: "open -R {{path}}"
```

## Terminal + Command Combos

```yaml
# Ghostty terminal → cd → run command
macos: "/Applications/Ghostty.app/Contents/MacOS/ghostty -e bash -c \"cd {{path}} && claude\""

# iTerm2
macos: "open -a iTerm {{path}}"
```

## After Apply

- Items appear under **right-click → Services** submenu
- If items don't show, run: `killall Finder`
- To enable/disable: **System Settings → Keyboard → Keyboard Shortcuts → Services**
- Submenus are NOT supported — nested items are flattened: `[Git] Pull`, `[Git] Status`

## Troubleshooting

| Symptom | Fix |
|---------|-----|
| Menu items don't appear | `killall Finder` then retry |
| "This service cannot run" error | Re-run `rmenu apply` — workflow format may be stale |
| Clipboard copy does nothing | Use `copy_to_clipboard`, not `pbcopy` |
| Items in wrong location | They live under Services, not Quick Actions root |
