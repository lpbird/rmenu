---
title: CLI Commands
impact: MEDIUM
impactDescription: All rmenu CLI commands, flags, and usage patterns
type: capability
tags: apply, init, validate, list, remove, dry-run, command, cli, config
---

# CLI Commands

**Impact: MEDIUM** — Reference for all rmenu operations.

## Commands

### `rmenu init`

Create a starter config file at `~/.rmenu/config.yaml` with example menu items.

```bash
rmenu init          # Create config (skip if exists)
rmenu init --force  # Overwrite existing config
```

### `rmenu validate`

Check config syntax and semantic correctness. Reports warnings for missing actions, empty names, etc.

```bash
rmenu validate                       # Check default config
rmenu validate --config ./my.yaml    # Check specific file
```

### `rmenu apply`

Install all menu items to the system. Automatically removes previous rmenu items first (clean apply).

```bash
rmenu apply                          # Install from default config
rmenu apply --dry-run                # Preview without installing
rmenu apply --config ./my.yaml       # Use custom config file
```

### `rmenu list`

Show all currently installed rmenu menu items.

```bash
rmenu list
```

### `rmenu remove`

Remove installed menu items.

```bash
rmenu remove                # Remove ALL rmenu items
rmenu remove "Item Name"    # Remove a specific item by name
```

## Typical Workflow

```bash
# First time
rmenu init
vim ~/.rmenu/config.yaml    # Edit to your needs
rmenu validate              # Check for errors
rmenu apply                 # Install

# Adding items later
vim ~/.rmenu/config.yaml    # Add new items
rmenu apply                 # Re-apply (auto-cleans old items)

# Preview before applying
rmenu apply --dry-run

# Clean slate
rmenu remove
```

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | Error (config parse failure, file not found, etc.) |
