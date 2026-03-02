# AI-Chain Issue Tracker - VS Code Extension

A simple, lean issue tracker for AI-assisted development, integrated directly into VS Code.

## Features

- **Session Management**: Start/end work sessions with handoff notes for context preservation
- **Context Compression Resilience**: Breadcrumb tracking via `session action` survives AI context resets
- **Issue Tracking**: Create, update, and manage issues without leaving your editor
- **Quick Workflow**: `ai-chain quick` creates, labels, and starts work in one command
- **Issue Templates**: Built-in templates for bugs, features, audits, investigations, and more
- **JSON & Quiet Modes**: `--json` for structured output, `--quiet` for pipe-friendly results
- **Stale Session Detection**: Auto-ends sessions idle >4 hours on next startup
- **Daemon Auto-Start**: Background daemon keeps session state fresh
- **Cross-Platform**: Works on Windows, Linux, and macOS
- **Agent-Agnostic**: Context provider script works with any AI coding assistant

## Requirements

- **Python 3.6+**: Required for Claude Code hooks to function. The extension will warn you if Python is not detected in your PATH.

## Installation

1. Install from the VS Code Extensions Marketplace (search "AI-Chain Issue Tracker")
2. Open a project folder
3. Run `AI-Chain: Initialize Project` from the command palette

## Commands

All commands are available from the VS Code Command Palette (Ctrl+Shift+P / Cmd+Shift+P).

### Session Management

| VS Code Command | CLI Equivalent | Description |
|-----------------|----------------|-------------|
| `AI-Chain: Start Session` | `ai-chain session start` | Start a new work session |
| `AI-Chain: End Session` | `ai-chain session end --notes "..."` | End session with optional handoff notes |
| `AI-Chain: Session Status` | `ai-chain session status` | Show current session info and last action |
| `AI-Chain: Set Working Issue` | `ai-chain session work <id>` | Set the issue you're currently working on |
| `AI-Chain: Record Action Breadcrumb` | `ai-chain session action "..."` | Record a breadcrumb (survives context compression) |
| `AI-Chain: Show Last Handoff Notes` | `ai-chain session last-handoff` | Retrieve handoff notes from the previous session |

### Issue Creation

| VS Code Command | CLI Equivalent | Description |
|-----------------|----------------|-------------|
| `AI-Chain: Create Issue` | `ai-chain create <title> -p <priority>` | Create a new issue with priority picker |
| `AI-Chain: Quick Create` | `ai-chain quick <title> -p <pri> -l <label>` | Create + label + set as active work item |
| `AI-Chain: Create from Template` | `ai-chain create <title> --template <tmpl>` | Create from template (bug/feature/audit/etc.) |
| `AI-Chain: Create Subissue` | `ai-chain subissue <parent> <title>` | Create a subissue under a parent |

### Issue Management

| VS Code Command | CLI Equivalent | Description |
|-----------------|----------------|-------------|
| `AI-Chain: Show Issue Details` | `ai-chain show <id>` | View details of a specific issue |
| `AI-Chain: Update Issue` | `ai-chain update <id> ...` | Update title, description, or priority |
| `AI-Chain: Close Issue` | `ai-chain close <id>` | Close an issue |
| `AI-Chain: Close All Issues` | `ai-chain close-all` | Close all open issues (with confirmation) |
| `AI-Chain: Reopen Issue` | `ai-chain reopen <id>` | Reopen a closed issue |
| `AI-Chain: Delete Issue` | `ai-chain delete <id>` | Delete an issue (with confirmation) |

### Comments, Labels & Dependencies

| VS Code Command | CLI Equivalent | Description |
|-----------------|----------------|-------------|
| `AI-Chain: Add Comment` | `ai-chain comment <id> "text"` | Add a comment to an issue |
| `AI-Chain: Add Label` | `ai-chain label <id> <label>` | Add a label to an issue |
| `AI-Chain: Remove Label` | `ai-chain unlabel <id> <label>` | Remove a label from an issue |
| `AI-Chain: Block Issue` | `ai-chain block <id> <blocker>` | Mark issue as blocked by another |
| `AI-Chain: Unblock Issue` | `ai-chain unblock <id> <blocker>` | Remove blocking relationship |
| `AI-Chain: Relate Issues` | `ai-chain relate <id1> <id2>` | Link two related issues together |
| `AI-Chain: Unrelate Issues` | `ai-chain unrelate <id1> <id2>` | Remove relationship between issues |

### Navigation & Search

| VS Code Command | CLI Equivalent | Description |
|-----------------|----------------|-------------|
| `AI-Chain: List Issues` | `ai-chain list` | Show all open issues |
| `AI-Chain: Show Ready Issues` | `ai-chain ready` | List issues ready to work on (no blockers) |
| `AI-Chain: Show Blocked Issues` | `ai-chain blocked` | List all blocked issues |
| `AI-Chain: Suggest Next Issue` | `ai-chain next` | Recommend the next issue to work on |
| `AI-Chain: Show Issue Tree` | `ai-chain tree` | Show all issues in a tree hierarchy |
| `AI-Chain: Search Issues` | `ai-chain search <query>` | Search issues by keyword |

### Setup & Daemon

| VS Code Command | CLI Equivalent | Description |
|-----------------|----------------|-------------|
| `AI-Chain: Initialize Project` | `ai-chain init` | Initialize ai-chain in current workspace |
| `AI-Chain: Start Daemon` | `ai-chain daemon start` | Manually start the background daemon |
| `AI-Chain: Stop Daemon` | `ai-chain daemon stop` | Stop the background daemon |
| `AI-Chain: Daemon Status` | `ai-chain daemon status` | Check if daemon is running |

> **Tip:** All commands also work via CLI. Add `--quiet` / `-q` for minimal output, or `--json` for structured output.

## Configuration

### VS Code Settings

| Setting | Default | Description |
|---------|---------|-------------|
| `ai-chain.binaryPath` | `""` | Override path to ai-chain binary (for development) |
| `ai-chain.autoStartDaemon` | `true` | Auto-start daemon when .chainlink project detected |
| `ai-chain.showOutputChannel` | `false` | Show output channel for daemon logs |

### Hook Configuration

AI behavior is controlled by `.chainlink/hook-config.json` in your project:

```json
{
  "tracking_mode": "strict",
  "blocked_git_commands": ["git push", "git commit", "..."],
  "allowed_bash_prefixes": ["ai-chain ", "git status", "..."]
}
```

#### Tracking Mode

| Mode | Behavior | Best For |
|------|----------|----------|
| `strict` | **Blocks** code changes without an active issue. Forceful prompt language. | Every change must be tracked |
| `normal` | **Reminds** but doesn't block. Gentle prompt language. | Balanced — tracks most work |
| `relaxed` | **No enforcement**. Only git mutation blocks apply. | Opt-in tracking only |

Each mode loads its wording from `.chainlink/rules/tracking-{mode}.md` — edit these files to customize the prompt language.

#### Git Command Blocking

Git mutation commands (push, commit, merge, rebase, etc.) are **permanently blocked in all modes**. Read-only commands (status, diff, log) are always allowed. Both lists are customizable in `hook-config.json`.

### Customizable Rules

Rules in `.chainlink/rules/` control what gets injected into AI prompts:

| File | Purpose |
|------|---------|
| `global.md` | Security, correctness, and style rules |
| `tracking-strict.md` | Strict mode issue tracking instructions |
| `tracking-normal.md` | Normal mode issue tracking instructions |
| `tracking-relaxed.md` | Relaxed mode tracking reference |
| `project.md` | Your project-specific rules |
| `rust.md`, `python.md`, etc. | Language-specific best practices |

Edit any file and changes take effect on the next prompt. Reset with `ai-chain init --force`.

## Development

### Building the Extension

```bash
# Install dependencies
cd vscode-extension
npm install

# Compile TypeScript
npm run compile

# Build binaries for all platforms
npm run build:binaries

# Package the extension
npm run package
```

### Building Binaries

The extension bundles platform-specific binaries. To build them:

```bash
# Build all platforms (Windows native, Linux via WSL)
node scripts/build-binaries.js

# Build specific platform
node scripts/build-binaries.js --platform windows
node scripts/build-binaries.js --platform linux
```

**Requirements:**
- Windows: Visual Studio Build Tools with Rust
- Linux: WSL with Fedora 42 (or another distro with Rust installed)
- macOS: Xcode Command Line Tools with Rust

### Testing Locally

1. Open the `vscode-extension` folder in VS Code
2. Press F5 to launch Extension Development Host
3. Set `ai-chain.binaryPath` to your local debug binary path

## Architecture

```
vscode-extension/
├── src/
│   ├── extension.ts    # Extension entry point, command registration
│   ├── daemon.ts       # Daemon lifecycle management
│   └── platform.ts     # Platform detection, binary resolution
├── bin/                # Platform binaries (populated by build script)
│   ├── ai-chain-win.exe
│   ├── ai-chain-linux
│   └── ai-chain-darwin
├── scripts/
│   └── build-binaries.js  # Cross-compilation orchestration
└── package.json
```

## Daemon Behavior

The daemon runs as a background process that:
- Auto-flushes session state every 30 seconds
- Self-terminates when VS Code closes (zombie prevention via stdin monitoring)
- Writes logs to `.chainlink/daemon.log`

## Using with Any AI Agent

AI-Chain includes a context provider script that works with **any** AI coding assistant, not just Claude Code.

### Context Provider

After running `AI-Chain: Initialize Project`, you'll have a context provider at:
```
.chainlink/integrations/context-provider.py
```

This script generates intelligent context including:
- Current session state and handoff notes
- Open/ready issues
- Project structure
- Language-specific coding rules

### Shell Aliases

Add to your `~/.bashrc`, `~/.zshrc`, or PowerShell profile:

**Bash/Zsh:**
```bash
# Copy ai-chain context to clipboard
ai-chain-ctx() {
    python .chainlink/integrations/context-provider.py --clipboard
}

# Aider with ai-chain context
aider-cl() {
    python .chainlink/integrations/context-provider.py --format md > /tmp/cl-ctx.md
    aider --read /tmp/cl-ctx.md "$@"
}
```

**PowerShell:**
```powershell
function ai-chain-ctx {
    python .chainlink\integrations\context-provider.py | Set-Clipboard
}
```

### Usage Examples

```bash
# Full context (XML format, best for LLMs)
python .chainlink/integrations/context-provider.py

# Markdown format (human readable)
python .chainlink/integrations/context-provider.py --format md

# Just coding rules
python .chainlink/integrations/context-provider.py --rules

# Copy to clipboard for web UIs
python .chainlink/integrations/context-provider.py --clipboard

# Generate .cursorrules for Cursor
python .chainlink/integrations/context-provider.py --format md --rules > .cursorrules
```

### Agent-Specific Integration

| Agent | Method |
|-------|--------|
| **Cursor** | `python context-provider.py --format md --rules > .cursorrules` |
| **Aider** | `aider --read context.md` (generate context.md first) |
| **Continue.dev** | Add exec context provider in `.continue/config.json` |
| **Web UIs** | `--clipboard` then paste as first message |
| **Claude Code** | Built-in hooks, no setup needed |

### What Gets Injected

```xml
<ai-chain-session>
Session #5 active
Working on: #12 Fix authentication bug
</ai-chain-session>

<ai-chain-issues>
Ready issues (unblocked):
  #12   high     Fix authentication bug
</ai-chain-issues>

<coding-rules>
### Rust Best Practices
- Use `?` operator over `.unwrap()`
...
</coding-rules>
```

For full documentation, see the [main README](https://github.com/brainRottedCoder/ai-chain#using-ai-chain-with-any-ai-agent).

## License

MIT
