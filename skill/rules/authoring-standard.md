---
title: Authoring Standard (When No Recipe Matches)
impact: HIGH
impactDescription: Mandatory standard for writing NEW menu items when common-recipes does not cover the user's request
type: capability
tags: new item, custom, standard, convention, how to write, authoring, template, no recipe, generate, rules
---

# Authoring Standard

**Impact: HIGH** — Follow this standard **whenever the user requests a menu item that is NOT covered by [common-recipes](common-recipes.md)**. Do not improvise; produce a config entry that is guaranteed to pass `rmenu validate` and work on both platforms.

## Decision Flow

When the user asks to add / change a right-click menu item:

```
1. Match against common-recipes.md
   ├─ Hit  → copy the recipe, adapt name/args only
   └─ Miss → go to step 2 (this document)

2. Classify the request (see Action Taxonomy below)
3. Pick the target (file / folder / both)
4. Write the command per Platform Command Rules
5. Add filter/children only if the user asked for scoping/grouping
6. Run `rmenu validate` then `rmenu apply --dry-run` before `rmenu apply`
```

## Required Fields (Every New Item)

Every generated item MUST include at minimum:

```yaml
- name: "<Human-readable, Title Case>"      # Required, unique within the config
  target: <file | folder | both>            # Required
  # Plus one of: action | macos | windows | children
```

Optional fields: `filter`, `icon` (Windows only), `separator`, nested `children`.

## Action Taxonomy (Pick One)

| Category | When to use | macOS pattern | Windows pattern |
|----------|-------------|---------------|-----------------|
| **Open in GUI app** | "Open X in <app>" | `open -a '<AppName>' {{path}}` | `"<exe>" "{{path}}"` or `start "" "<exe>" "{{path}}"` |
| **Open terminal here** | "Open <terminal> here" | `open -a <Terminal> {{path}}` | `wt -d "{{path}}"` (or `start <term> -d "{{path}}"`) |
| **Terminal + run cmd** | "Open <terminal> here and run X" | `<term binary> -e bash -c "cd {{path}} && <cmd>"` | `start <term> -e cmd /k "cd /d {{path}} && <cmd>"` |
| **Copy to clipboard** | "Copy X" | `copy_to_clipboard {{var}}` (NEVER `pbcopy`) | `echo {{var}} | clip` |
| **Run interpreter on file** | "Run this .X with Y" | `action: "<interp> {{path}}"` + `filter` | same |
| **Reveal / navigate** | "Show in Finder", "Open parent folder" | `open -R {{path}}` / `open {{dir}}` | `explorer /select,"{{path}}"` / `explorer "{{dir}}"` |
| **Multi-step** | User lists ≥2 sequential commands | `macos: { actions: [...] }` | `windows: { actions: [...] }` |
| **Submenu / grouping** | User says "under a Git menu" etc. | `children:` | `children:` |

If the request does not fit any row → ask a clarifying question instead of guessing.

## Platform Command Rules

### Cross-platform-safe commands → use `action:` (single field)
If and only if the **same command works verbatim on both OS**, use `action`. Typical examples: `node`, `python3`, `git` subcommands that don't need terminal wrappers.

```yaml
- name: "Run with Node"
  target: file
  filter: "*.js,*.ts"
  action: "node {{path}}"
```

### Otherwise → split into `macos:` and `windows:`
Do **not** write one platform only unless the user explicitly says so. Provide both whenever feasible; if one platform truly cannot support the action, omit that key and add a `# note:` comment explaining why.

```yaml
- name: "Open in <App>"
  target: both
  macos: "open -a '<App>' {{path}}"
  windows: "\"<App>.exe\" \"{{path}}\""
```

### Quoting rules (follow exactly)
- **macOS**: do NOT wrap `{{var}}` in quotes. rmenu auto-quotes with `"$_var"`. Wrapping yourself produces double quotes and breaks CJK/space paths.
- **Windows**: DO wrap `{{path}}`/`{{dir}}` in straight double quotes: `"{{path}}"`.
- App names with spaces on macOS: single-quote the app name, not the variable: `open -a 'Visual Studio Code' {{path}}`.

### Clipboard (critical)
- macOS: `copy_to_clipboard {{var}}` — this helper is auto-injected. **Never use `pbcopy`**, it fails silently in the Automator sandbox.
- Windows: `echo {{var}} | clip`

### Multi-step
Use the `actions:` array only when the sequence is required. Prefer a single `&&`-joined command when it also works, since it avoids generating a `.bat`.

```yaml
- name: "Install & Open"
  target: folder
  macos:
    actions:
      - "cd {{path}} && npm install"
      - "open -a 'Visual Studio Code' {{path}}"
  windows:
    actions:
      - "cd /d {{path}} && npm install"
      - "code \"{{path}}\""
```

## Target Selection

| User says... | Use |
|--------------|-----|
| "for files", "right-click a file", mentions `.ext` | `target: file` + usually `filter` |
| "for folders", "on a directory" | `target: folder` |
| Unclear or "anywhere" | `target: both` |
| "empty area background" | `target: background` (Windows-only meaningful) |

If adding a `filter`, always pair it with `target: file`.

## Naming Convention

- Title Case, no trailing punctuation: `Open in VS Code`, not `open in vscode`
- Keep under ~30 characters (macOS Services menu truncates long names)
- Must be unique within the config; if the user adds a second "Open in X", suffix with tool/scope: `Copy Path (Unix)` vs `Copy Path (Windows)`
- Avoid characters that get sanitized out on disk: `/ \ : " '` (they are stripped for filenames anyway, but a clean name avoids confusion)

## Mandatory Self-Check Before Writing

Before emitting the final YAML, verify each item against this checklist:

- [ ] `name` is present, Title Case, unique
- [ ] `target` is one of `file`/`folder`/`both`/`background`
- [ ] Exactly one action source exists: `action`, or `macos`/`windows`, or `children`
- [ ] No `pbcopy` anywhere in `macos:`
- [ ] `{{var}}` is **unquoted** in `macos:` fields, **double-quoted** in `windows:` fields
- [ ] `filter` only used together with `target: file`
- [ ] App paths / binaries referenced exist on a typical install (or call it out as a prerequisite in chat)
- [ ] If user asked for a submenu → used `children:`, not flat items

## Post-Write Workflow (Always)

After editing `~/.rmenu/config.yaml`, run in order:

```bash
rmenu validate            # syntax + semantic check
rmenu apply --dry-run     # preview what will be installed
rmenu apply               # actually install
```

On macOS, if items don't show up: `killall Finder`.

## Template to Copy When Starting From Scratch

```yaml
- name: "<Action Name>"
  target: <file|folder|both>
  # filter: "*.<ext>,*.<ext>"       # only with target: file
  macos: "<mac command using {{path}}>"
  windows: "\"<win command using \"{{path}}\">\""
```

Replace each `<...>` placeholder; delete comments that don't apply. Done.
