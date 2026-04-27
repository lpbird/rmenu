---
name: rmenu-context-menu
description: "Cross-platform right-click context menu configuration skill. Use this skill when the user wants to add, modify, remove, or manage custom right-click (context menu) actions in macOS Finder or Windows Explorer. Triggers on tasks involving: right-click menu, context menu, Finder actions, Explorer actions, copy file path, open in terminal, open in editor from Finder, quick actions, shell integration, file manager customization."
license: MIT
metadata:
  version: "1.0.0"
  repository: "https://github.com/lpbird/rmenu"
---

## Overview

rmenu is a CLI tool that manages right-click context menus via a single YAML config (`~/.rmenu/config.yaml`). One config works on both macOS and Windows.

**Workflow**: Edit YAML → `rmenu apply` → right-click menu appears in Finder/Explorer.

## Authoring Decision Flow (Read First)

When the user asks to add or change a menu item, follow this order — **do not improvise commands**:

1. **Match the request against [common-recipes](rules/common-recipes.md).**
   If a recipe fits (copy path, open in editor, terminal here, git submenu, etc.), copy it and only rename / adapt arguments.
2. **No recipe hit → switch to [authoring-standard](rules/authoring-standard.md).**
   That file defines the Action Taxonomy, required fields, quoting rules, naming convention, and a self-check list. Produce the new item strictly according to it.
3. **Always run** `rmenu validate` then `rmenu apply --dry-run` before `rmenu apply`.

This flow guarantees generated items pass validation and behave identically on macOS and Windows.

## Prerequisite

The `rmenu` CLI must be installed. If not available, instruct the user:

```bash
git clone https://github.com/lpbird/rmenu.git && cd rmenu && bash install.sh
```

Or if Rust is available: `cargo install --path .` from the rmenu repo.

## Capability Rules

| Rule | Keywords | Description |
|------|----------|-------------|
| [authoring-standard](rules/authoring-standard.md) | new item, custom, standard, no recipe, how to write, convention | **Read when no recipe matches** — mandatory standard for writing new menu items |
| [common-recipes](rules/common-recipes.md) | copy path, open editor, terminal, claude code, ghostty, vscode, cursor | **Check first** — ready-to-use config snippets for common actions |
| [yaml-config-format](rules/yaml-config-format.md) | config, yaml, format, structure, settings | YAML config structure and all available fields |
| [template-variables](rules/template-variables.md) | path, dir, name, stem, ext, parent, variable, placeholder | Template variables available in commands |
| [macos-platform](rules/macos-platform.md) | macos, finder, automator, workflow, services, quick actions, pbcopy | macOS-specific behavior, gotchas, and workarounds |
| [windows-platform](rules/windows-platform.md) | windows, explorer, registry, hkcu, context menu, win11 | Windows-specific behavior and registry details |
| [cli-commands](rules/cli-commands.md) | apply, init, validate, list, remove, dry-run, command | All CLI commands and flags |
| [troubleshooting](rules/troubleshooting.md) | not working, error, not showing, debug, fix | Common problems and solutions |

## Quick Reference

```bash
rmenu init            # Create ~/.rmenu/config.yaml
rmenu validate        # Check syntax
rmenu apply           # Install to system
rmenu apply --dry-run # Preview only
rmenu list            # Show installed items
rmenu remove          # Uninstall all
```

## Reference

- [rmenu GitHub](https://github.com/lpbird/rmenu)
- [rmenu README](https://github.com/lpbird/rmenu/blob/main/README.md)
