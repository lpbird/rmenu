#!/bin/bash
set -e

# rmenu installer
# Usage: bash install.sh

BOLD='\033[1m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
CYAN='\033[0;36m'
RED='\033[0;31m'
NC='\033[0m'

INSTALL_DIR="/usr/local/bin"
BINARY_NAME="rmenu"

echo ""
echo -e "${BOLD}rmenu installer${NC} — Cross-platform right-click menu tool"
echo ""

# Step 1: Check for Rust/Cargo
if ! command -v cargo &> /dev/null; then
    echo -e "${RED}error:${NC} Rust/Cargo not found."
    echo ""
    echo "  Install Rust first:"
    echo -e "  ${CYAN}curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh${NC}"
    echo ""
    echo "  Then re-run this installer."
    exit 1
fi

echo -e "  ${GREEN}ok${NC} Rust found: $(rustc --version)"

# Step 2: Build release binary
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

echo -e "  ${CYAN}..${NC} Building release binary..."
cd "$SCRIPT_DIR"
cargo build --release --quiet 2>&1

BINARY_PATH="$SCRIPT_DIR/target/release/$BINARY_NAME"
if [ ! -f "$BINARY_PATH" ]; then
    echo -e "${RED}error:${NC} Build failed. Binary not found at $BINARY_PATH"
    exit 1
fi

BINARY_SIZE=$(ls -lh "$BINARY_PATH" | awk '{print $5}')
echo -e "  ${GREEN}ok${NC} Built: $BINARY_PATH ($BINARY_SIZE)"

# Step 3: Install to PATH
echo -e "  ${CYAN}..${NC} Installing to $INSTALL_DIR/$BINARY_NAME"

if [ -w "$INSTALL_DIR" ]; then
    cp "$BINARY_PATH" "$INSTALL_DIR/$BINARY_NAME"
else
    echo -e "  ${YELLOW}note:${NC} Requires sudo for $INSTALL_DIR"
    sudo cp "$BINARY_PATH" "$INSTALL_DIR/$BINARY_NAME"
fi

chmod +x "$INSTALL_DIR/$BINARY_NAME"
echo -e "  ${GREEN}ok${NC} Installed: $(which $BINARY_NAME)"

# Step 4: Initialize config if needed
if [ ! -f "$HOME/.rmenu/config.yaml" ]; then
    echo -e "  ${CYAN}..${NC} Creating default config..."
    "$INSTALL_DIR/$BINARY_NAME" init
else
    echo -e "  ${GREEN}ok${NC} Config exists: ~/.rmenu/config.yaml"
fi

# Step 5: Install Claude Code slash command (global)
CLAUDE_CMD_DIR="$HOME/.claude/commands"
if [ -d "$HOME/.claude" ]; then
    mkdir -p "$CLAUDE_CMD_DIR"
    if [ -f "$SCRIPT_DIR/.claude/commands/rmenu.md" ]; then
        cp "$SCRIPT_DIR/.claude/commands/rmenu.md" "$CLAUDE_CMD_DIR/rmenu.md"
        echo -e "  ${GREEN}ok${NC} Claude Code skill installed: /rmenu"
    fi
fi

# Done
echo ""
echo -e "${GREEN}${BOLD}Done!${NC} rmenu $(rmenu --version 2>/dev/null | awk '{print $2}') installed."
echo ""
echo -e "  ${BOLD}Quick start:${NC}"
echo -e "    1. Edit config:     ${CYAN}vim ~/.rmenu/config.yaml${NC}"
echo -e "    2. Apply to system: ${CYAN}rmenu apply${NC}"
echo -e "    3. Or use AI:       ${CYAN}/rmenu add a right-click menu to open in Cursor${NC}"
echo ""
echo -e "  ${BOLD}Commands:${NC}"
echo -e "    rmenu init         Create example config"
echo -e "    rmenu validate     Check config syntax"
echo -e "    rmenu apply        Install menus to system"
echo -e "    rmenu list         Show installed menus"
echo -e "    rmenu remove       Uninstall all menus"
echo ""
