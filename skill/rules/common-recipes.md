---
title: Common Recipes
impact: HIGH
impactDescription: Ready-to-use config snippets for the most requested menu actions
type: capability
tags: copy path, open editor, terminal, claude code, ghostty, vscode, cursor, warp, iterm, node, python
---

# Common Recipes

**Impact: HIGH** — Copy-paste these into `~/.rmenu/config.yaml`.

## Copy Operations

```yaml
- name: "Copy File Path"
  target: file
  macos: "copy_to_clipboard {{path}}"
  windows: "echo {{path}} | clip"

- name: "Copy File Name"
  target: file
  macos: "copy_to_clipboard {{name}}"
  windows: "echo {{name}} | clip"

- name: "Copy Folder Path"
  target: folder
  macos: "copy_to_clipboard {{path}}"
  windows: "echo {{path}} | clip"
```

## Open in Editor

```yaml
- name: "Open in VS Code"
  target: both
  macos: "open -a 'Visual Studio Code' {{path}}"
  windows: "code \"{{path}}\""

- name: "Open in Cursor"
  target: both
  macos: "open -a Cursor {{path}}"
  windows: "cursor \"{{path}}\""

- name: "Open in Zed"
  target: both
  macos: "open -a Zed {{path}}"

- name: "Open in Sublime Text"
  target: both
  macos: "open -a 'Sublime Text' {{path}}"
  windows: "subl \"{{path}}\""

- name: "Open in WebStorm"
  target: both
  macos: "open -a WebStorm {{path}}"
  windows: "webstorm \"{{path}}\""
```

## Terminal Launchers

```yaml
- name: "Open Terminal Here"
  target: folder
  macos: "open -a Terminal {{path}}"
  windows: "wt -d \"{{path}}\""

- name: "Open iTerm Here"
  target: folder
  macos: "open -a iTerm {{path}}"

- name: "Open Warp Here"
  target: folder
  macos: "open -a Warp {{path}}"
```

## Terminal + CLI Tool Combos

```yaml
- name: "Ghostty + Claude Code"
  target: folder
  macos: "/Applications/Ghostty.app/Contents/MacOS/ghostty -e bash -c \"cd {{path}} && claude\""
  windows: "start ghostty -e cmd /k \"cd /d {{path}} && claude\""

- name: "Terminal + npm install"
  target: folder
  macos: "open -a Terminal {{path}}"
  windows: "wt -d \"{{path}}\" cmd /k npm install"
```

## File Type Specific

```yaml
- name: "Run with Node"
  target: file
  filter: "*.js,*.ts,*.mjs"
  action: "node {{path}}"

- name: "Run Python Script"
  target: file
  filter: "*.py"
  action: "python3 {{path}}"

- name: "Preview Markdown"
  target: file
  filter: "*.md"
  macos: "open -a 'Marked 2' {{path}}"
  windows: "start {{path}}"
```

## Git Submenu

```yaml
- name: "Git"
  children:
    - name: "Git Status"
      target: folder
      action: "cd {{path}} && git status"
    - name: "Git Pull"
      target: folder
      action: "cd {{path}} && git pull"
    - name: "Git Log"
      target: folder
      action: "cd {{path}} && git log --oneline -20"
```

## Utility

```yaml
- name: "Show in Finder/Explorer"
  target: file
  macos: "open -R {{path}}"
  windows: "explorer /select,\"{{path}}\""

- name: "Open Containing Folder"
  target: file
  macos: "open {{dir}}"
  windows: "explorer \"{{dir}}\""

- name: "New Terminal Tab Here"
  target: folder
  macos: "open -a Terminal {{path}}"
  windows: "wt -w 0 nt -d \"{{path}}\""
```
