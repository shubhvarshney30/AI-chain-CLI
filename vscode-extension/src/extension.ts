import * as vscode from 'vscode';
import * as path from 'path';
import * as fs from 'fs';
import * as os from 'os';
import { execSync } from 'child_process';
import { DaemonManager } from './daemon';
import { validateBinaries, resolveBinaryPath } from './platform';

let daemonManager: DaemonManager | null = null;
let outputChannel: vscode.OutputChannel;
let statusBarItem: vscode.StatusBarItem;

export async function activate(context: vscode.ExtensionContext): Promise<void> {
    outputChannel = vscode.window.createOutputChannel('AI-Chain');
    context.subscriptions.push(outputChannel);

    // Create status bar item
    statusBarItem = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Left, 100);
    statusBarItem.command = 'ai-chain.daemonStatus';
    context.subscriptions.push(statusBarItem);

    // Validate binaries are present
    const validation = validateBinaries(context.extensionPath);
    if (!validation.valid) {
        outputChannel.appendLine(`Binary validation failed: ${validation.error}`);
        vscode.window.showErrorMessage(
            `AI-Chain: Binary not found for your platform. ${validation.error}`
        );
        return;
    }

    // Add binary directory to PATH for all terminals and child processes
    const binDir = path.join(context.extensionPath, 'bin');
    addToPath(context, binDir);
    outputChannel.appendLine(`Added to PATH: ${binDir}`);

    // Install binary to user's bin directory for shells that bypass VS Code's environment
    // (e.g., Git Bash spawned by Claude Code or other AI agents)
    try {
        const installed = await installToUserBin(context.extensionPath, outputChannel);
        if (installed) {
            outputChannel.appendLine(`Installed ai-chain to user bin directory`);
        }
    } catch (err) {
        const message = err instanceof Error ? err.message : String(err);
        outputChannel.appendLine(`Note: Could not install to user bin: ${message}`);
    }

    // Get workspace folder
    const workspaceFolder = getWorkspaceFolder();
    if (!workspaceFolder) {
        outputChannel.appendLine('No workspace folder open');
        updateStatusBar(false);
        registerCommands(context);
        return;
    }

    // Get configuration
    const config = vscode.workspace.getConfiguration('ai-chain');
    const overridePath = config.get<string>('binaryPath');
    const autoStart = config.get<boolean>('autoStartDaemon', true);
    const showOutput = config.get<boolean>('showOutputChannel', false);

    // Initialize daemon manager
    daemonManager = new DaemonManager({
        extensionPath: context.extensionPath,
        workspaceFolder,
        outputChannel,
        overrideBinaryPath: overridePath,
    });

    // Register commands
    registerCommands(context);

    // Auto-start daemon if configured and .ai-chain exists
    if (autoStart && daemonManager.hasAiChainProject()) {
        try {
            await daemonManager.start();
            updateStatusBar(true);
            if (showOutput) {
                outputChannel.show();
            }
        } catch (err) {
            const message = err instanceof Error ? err.message : String(err);
            outputChannel.appendLine(`Failed to auto-start daemon: ${message}`);
            updateStatusBar(false);
        }
    } else {
        updateStatusBar(false);
    }

    // Watch for configuration changes
    context.subscriptions.push(
        vscode.workspace.onDidChangeConfiguration((e) => {
            if (e.affectsConfiguration('ai-chain')) {
                handleConfigChange();
            }
        })
    );

    // Check if Python is available for Claude Code hooks
    if (workspaceFolder) {
        checkPythonForHooks(workspaceFolder, outputChannel);
    }

    outputChannel.appendLine('AI-Chain extension activated');
}

export function deactivate(): void {
    // Critical: Stop daemon when extension deactivates
    // This prevents zombie processes when VS Code closes
    if (daemonManager) {
        daemonManager.dispose();
        daemonManager = null;
    }
    outputChannel?.appendLine('AI-Chain extension deactivated');
}

function registerCommands(context: vscode.ExtensionContext): void {
    const reg = (id: string, handler: () => Promise<void>) => {
        context.subscriptions.push(vscode.commands.registerCommand(id, handler));
    };

    // ── Init ──
    reg('ai-chain.init', async () => {
        await executeAiChainCommand(['init'], 'Initializing ai-chain project...');
    });

    // ── Session commands ──
    reg('ai-chain.sessionStart', async () => {
        await executeAiChainCommand(['session', 'start'], 'Starting session...');
    });

    reg('ai-chain.sessionEnd', async () => {
        const notes = await vscode.window.showInputBox({
            prompt: 'Enter handoff notes (optional)',
            placeHolder: 'What should the next session know?',
        });
        const args = ['session', 'end'];
        if (notes) {
            args.push('--notes', notes);
        }
        await executeAiChainCommand(args, 'Ending session...');
    });

    reg('ai-chain.sessionStatus', async () => {
        await executeAiChainCommand(['session', 'status'], 'Getting session status...');
    });

    reg('ai-chain.sessionWork', async () => {
        const id = await vscode.window.showInputBox({
            prompt: 'Issue ID to work on',
            placeHolder: 'Enter issue number',
        });
        if (!id) { return; }
        await executeAiChainCommand(['session', 'work', id], `Setting working issue to #${id}...`);
    });

    reg('ai-chain.sessionAction', async () => {
        const text = await vscode.window.showInputBox({
            prompt: 'Action breadcrumb',
            placeHolder: 'What are you working on right now?',
        });
        if (!text) { return; }
        await executeAiChainCommand(['session', 'action', text], 'Recording action...');
    });

    reg('ai-chain.sessionLastHandoff', async () => {
        await executeAiChainCommand(['session', 'last-handoff'], 'Getting last handoff notes...');
    });

    // ── Daemon commands ──
    reg('ai-chain.daemonStart', async () => {
        if (!daemonManager) {
            vscode.window.showErrorMessage('No workspace folder open');
            return;
        }
        try {
            await daemonManager.start();
            updateStatusBar(true);
            vscode.window.showInformationMessage('AI-Chain daemon started');
        } catch (err) {
            const message = err instanceof Error ? err.message : String(err);
            vscode.window.showErrorMessage(`Failed to start daemon: ${message}`);
        }
    });

    reg('ai-chain.daemonStop', async () => {
        if (!daemonManager) {
            vscode.window.showErrorMessage('No workspace folder open');
            return;
        }
        daemonManager.stop();
        updateStatusBar(false);
        vscode.window.showInformationMessage('AI-Chain daemon stopped');
    });

    reg('ai-chain.daemonStatus', async () => {
        if (!daemonManager) {
            vscode.window.showInformationMessage('AI-Chain: No workspace open');
            return;
        }
        const running = daemonManager.isRunning();
        const pid = daemonManager.getPid();
        if (running && pid) {
            vscode.window.showInformationMessage(`AI-Chain daemon running (PID: ${pid})`);
        } else {
            vscode.window.showInformationMessage('AI-Chain daemon not running');
        }
    });

    // ── Issue listing & navigation ──
    reg('ai-chain.listIssues', async () => {
        await executeAiChainCommand(['list'], 'Listing issues...');
    });

    reg('ai-chain.readyIssues', async () => {
        await executeAiChainCommand(['ready'], 'Listing ready issues...');
    });

    reg('ai-chain.blockedIssues', async () => {
        await executeAiChainCommand(['blocked'], 'Listing blocked issues...');
    });

    reg('ai-chain.nextIssue', async () => {
        await executeAiChainCommand(['next'], 'Suggesting next issue...');
    });

    reg('ai-chain.treeView', async () => {
        await executeAiChainCommand(['tree'], 'Showing issue tree...');
    });

    reg('ai-chain.searchIssues', async () => {
        const query = await vscode.window.showInputBox({
            prompt: 'Search query',
            placeHolder: 'Enter search terms',
        });
        if (!query) { return; }
        await executeAiChainCommand(['search', query], `Searching for "${query}"...`);
    });

    // ── Issue creation ──
    reg('ai-chain.createIssue', async () => {
        const title = await vscode.window.showInputBox({
            prompt: 'Issue title',
            placeHolder: 'Enter issue title',
        });
        if (!title) { return; }

        const priority = await vscode.window.showQuickPick(
            ['low', 'medium', 'high', 'critical'],
            { placeHolder: 'Select priority' }
        );

        const args = ['create', title];
        if (priority) {
            args.push('-p', priority);
        }

        await executeAiChainCommand(args, 'Creating issue...');
    });

    reg('ai-chain.quickCreate', async () => {
        const title = await vscode.window.showInputBox({
            prompt: 'Issue title',
            placeHolder: 'Enter issue title',
        });
        if (!title) { return; }

        const priority = await vscode.window.showQuickPick(
            ['low', 'medium', 'high', 'critical'],
            { placeHolder: 'Select priority' }
        );

        const label = await vscode.window.showInputBox({
            prompt: 'Label (optional)',
            placeHolder: 'e.g. bug, feature, refactor',
        });

        const args = ['quick', title];
        if (priority) {
            args.push('-p', priority);
        }
        if (label) {
            args.push('-l', label);
        }

        await executeAiChainCommand(args, 'Quick creating issue...');
    });

    reg('ai-chain.createWithTemplate', async () => {
        const title = await vscode.window.showInputBox({
            prompt: 'Issue title',
            placeHolder: 'Enter issue title',
        });
        if (!title) { return; }

        const template = await vscode.window.showQuickPick(
            ['bug', 'feature', 'refactor', 'research', 'audit', 'continuation', 'investigation'],
            { placeHolder: 'Select template' }
        );
        if (!template) { return; }

        await executeAiChainCommand(['create', title, '--template', template], `Creating ${template} issue...`);
    });

    reg('ai-chain.createSubissue', async () => {
        const parentId = await vscode.window.showInputBox({
            prompt: 'Parent issue ID',
            placeHolder: 'Enter parent issue number',
        });
        if (!parentId) { return; }

        const title = await vscode.window.showInputBox({
            prompt: 'Subissue title',
            placeHolder: 'Enter subissue title',
        });
        if (!title) { return; }

        await executeAiChainCommand(['subissue', parentId, title], 'Creating subissue...');
    });

    // ── Issue details & modification ──
    reg('ai-chain.showIssue', async () => {
        const id = await vscode.window.showInputBox({
            prompt: 'Issue ID',
            placeHolder: 'Enter issue number',
        });
        if (!id) { return; }
        await executeAiChainCommand(['show', id], `Showing issue #${id}...`);
    });

    reg('ai-chain.updateIssue', async () => {
        const id = await vscode.window.showInputBox({
            prompt: 'Issue ID to update',
            placeHolder: 'Enter issue number',
        });
        if (!id) { return; }

        const field = await vscode.window.showQuickPick(
            [
                { label: 'Title', value: '--title' },
                { label: 'Description', value: '-d' },
                { label: 'Priority', value: '-p' },
            ],
            { placeHolder: 'What to update?' }
        );
        if (!field) { return; }

        let newValue: string | undefined;
        if (field.value === '-p') {
            newValue = await vscode.window.showQuickPick(
                ['low', 'medium', 'high', 'critical'],
                { placeHolder: 'Select new priority' }
            );
        } else {
            newValue = await vscode.window.showInputBox({
                prompt: `New ${field.label.toLowerCase()}`,
                placeHolder: `Enter new ${field.label.toLowerCase()}`,
            });
        }
        if (!newValue) { return; }

        await executeAiChainCommand(['update', id, field.value, newValue], `Updating issue #${id}...`);
    });

    reg('ai-chain.closeIssue', async () => {
        const id = await vscode.window.showInputBox({
            prompt: 'Issue ID to close',
            placeHolder: 'Enter issue number',
        });
        if (!id) { return; }
        await executeAiChainCommand(['close', id], `Closing issue #${id}...`);
    });

    reg('ai-chain.closeAllIssues', async () => {
        const confirm = await vscode.window.showWarningMessage(
            'Close all open issues?',
            { modal: true },
            'Close All'
        );
        if (confirm !== 'Close All') { return; }
        await executeAiChainCommand(['close-all'], 'Closing all issues...');
    });

    reg('ai-chain.reopenIssue', async () => {
        const id = await vscode.window.showInputBox({
            prompt: 'Issue ID to reopen',
            placeHolder: 'Enter issue number',
        });
        if (!id) { return; }
        await executeAiChainCommand(['reopen', id], `Reopening issue #${id}...`);
    });

    reg('ai-chain.deleteIssue', async () => {
        const id = await vscode.window.showInputBox({
            prompt: 'Issue ID to delete',
            placeHolder: 'Enter issue number',
        });
        if (!id) { return; }

        const confirm = await vscode.window.showWarningMessage(
            `Delete issue #${id}? This cannot be undone.`,
            { modal: true },
            'Delete'
        );
        if (confirm !== 'Delete') { return; }

        await executeAiChainCommand(['delete', id, '-f'], `Deleting issue #${id}...`);
    });

    // ── Comments & labels ──
    reg('ai-chain.addComment', async () => {
        const id = await vscode.window.showInputBox({
            prompt: 'Issue ID',
            placeHolder: 'Enter issue number',
        });
        if (!id) { return; }

        const text = await vscode.window.showInputBox({
            prompt: 'Comment text',
            placeHolder: 'Enter your comment',
        });
        if (!text) { return; }

        await executeAiChainCommand(['comment', id, text], `Adding comment to #${id}...`);
    });

    reg('ai-chain.addLabel', async () => {
        const id = await vscode.window.showInputBox({
            prompt: 'Issue ID',
            placeHolder: 'Enter issue number',
        });
        if (!id) { return; }

        const label = await vscode.window.showInputBox({
            prompt: 'Label to add',
            placeHolder: 'e.g. bug, feature, refactor',
        });
        if (!label) { return; }

        await executeAiChainCommand(['label', id, label], `Adding label to #${id}...`);
    });

    reg('ai-chain.removeLabel', async () => {
        const id = await vscode.window.showInputBox({
            prompt: 'Issue ID',
            placeHolder: 'Enter issue number',
        });
        if (!id) { return; }

        const label = await vscode.window.showInputBox({
            prompt: 'Label to remove',
            placeHolder: 'Enter label name',
        });
        if (!label) { return; }

        await executeAiChainCommand(['unlabel', id, label], `Removing label from #${id}...`);
    });

    // ── Dependencies & relations ──
    reg('ai-chain.blockIssue', async () => {
        const id = await vscode.window.showInputBox({
            prompt: 'Issue ID that is blocked',
            placeHolder: 'Enter blocked issue number',
        });
        if (!id) { return; }

        const blockerId = await vscode.window.showInputBox({
            prompt: 'Blocker issue ID',
            placeHolder: 'Enter the issue that blocks it',
        });
        if (!blockerId) { return; }

        await executeAiChainCommand(['block', id, blockerId], `Blocking #${id} with #${blockerId}...`);
    });

    reg('ai-chain.unblockIssue', async () => {
        const id = await vscode.window.showInputBox({
            prompt: 'Issue ID to unblock',
            placeHolder: 'Enter blocked issue number',
        });
        if (!id) { return; }

        const blockerId = await vscode.window.showInputBox({
            prompt: 'Blocker issue ID to remove',
            placeHolder: 'Enter the blocker issue number',
        });
        if (!blockerId) { return; }

        await executeAiChainCommand(['unblock', id, blockerId], `Unblocking #${id} from #${blockerId}...`);
    });

    reg('ai-chain.relateIssues', async () => {
        const id1 = await vscode.window.showInputBox({
            prompt: 'First issue ID',
            placeHolder: 'Enter issue number',
        });
        if (!id1) { return; }

        const id2 = await vscode.window.showInputBox({
            prompt: 'Second issue ID',
            placeHolder: 'Enter related issue number',
        });
        if (!id2) { return; }

        await executeAiChainCommand(['relate', id1, id2], `Relating #${id1} and #${id2}...`);
    });

    reg('ai-chain.unrelateIssues', async () => {
        const id1 = await vscode.window.showInputBox({
            prompt: 'First issue ID',
            placeHolder: 'Enter issue number',
        });
        if (!id1) { return; }

        const id2 = await vscode.window.showInputBox({
            prompt: 'Second issue ID',
            placeHolder: 'Enter related issue number',
        });
        if (!id2) { return; }

        await executeAiChainCommand(['unrelate', id1, id2], `Unrelating #${id1} and #${id2}...`);
    });
}

async function executeAiChainCommand(args: string[], statusMessage: string): Promise<void> {
    if (!daemonManager) {
        vscode.window.showErrorMessage('No workspace folder open');
        return;
    }

    try {
        await vscode.window.withProgress(
            {
                location: vscode.ProgressLocation.Notification,
                title: statusMessage,
                cancellable: false,
            },
            async () => {
                const output = await daemonManager!.executeCommand(args);
                if (output) {
                    outputChannel.appendLine(`$ ai-chain ${args.join(' ')}`);
                    outputChannel.appendLine(output);
                    outputChannel.show(true);

                    // Show brief output in notification for short responses
                    const lines = output.split('\n');
                    if (lines.length <= 3) {
                        vscode.window.showInformationMessage(output);
                    }
                }
            }
        );
    } catch (err) {
        const message = err instanceof Error ? err.message : String(err);
        outputChannel.appendLine(`Error: ${message}`);
        vscode.window.showErrorMessage(`AI-Chain: ${message}`);
    }
}

function getWorkspaceFolder(): string | undefined {
    const folders = vscode.workspace.workspaceFolders;
    if (!folders || folders.length === 0) {
        return undefined;
    }
    // Use first workspace folder
    return folders[0].uri.fsPath;
}

function updateStatusBar(running: boolean): void {
    if (running) {
        statusBarItem.text = '$(pulse) AI-Chain';
        statusBarItem.tooltip = 'AI-Chain daemon running (click for status)';
        statusBarItem.backgroundColor = undefined;
    } else {
        statusBarItem.text = '$(circle-slash) AI-Chain';
        statusBarItem.tooltip = 'AI-Chain daemon not running (click for status)';
        statusBarItem.backgroundColor = new vscode.ThemeColor('statusBarItem.warningBackground');
    }
    statusBarItem.show();
}

function handleConfigChange(): void {
    const config = vscode.workspace.getConfiguration('ai-chain');
    const newOverridePath = config.get<string>('binaryPath');

    // If binary path changed, we need to restart the daemon
    if (daemonManager?.isRunning()) {
        outputChannel.appendLine('Configuration changed, restarting daemon...');
        daemonManager.stop();

        const workspaceFolder = getWorkspaceFolder();
        if (workspaceFolder) {
            daemonManager = new DaemonManager({
                extensionPath: vscode.extensions.getExtension('ai-chain.chainlink-issue-tracker')?.extensionPath || '',
                workspaceFolder,
                outputChannel,
                overrideBinaryPath: newOverridePath,
            });

            daemonManager.start().then(() => {
                updateStatusBar(true);
            }).catch((err) => {
                const message = err instanceof Error ? err.message : String(err);
                outputChannel.appendLine(`Failed to restart daemon: ${message}`);
                updateStatusBar(false);
            });
        }
    }
}

/**
 * Adds the ai-chain binary directory to PATH for all VS Code terminals and tasks.
 * Uses VS Code's EnvironmentVariableCollection API which persists across sessions.
 * This allows `chainlink` commands to work in terminals and from AI agents.
 */
function addToPath(context: vscode.ExtensionContext, binDir: string): void {
    const envCollection = context.environmentVariableCollection;

    // Clear any stale entries first
    envCollection.delete('PATH');

    // Prepend our bin directory to PATH
    // This works cross-platform: Windows uses `;` separator, Unix uses `:`
    const separator = process.platform === 'win32' ? ';' : ':';
    envCollection.prepend('PATH', binDir + separator);

    // Make the modification persistent across VS Code restarts
    envCollection.persistent = true;

    // Also set for Windows Path (case variation)
    if (process.platform === 'win32') {
        envCollection.prepend('Path', binDir + separator);
    }
}

/**
 * Installs ai-chain binary to user's personal bin directory.
 * This ensures the binary is available in shells that bypass VS Code's environment,
 * such as Git Bash spawned by Claude Code or other AI coding assistants.
 *
 * Target directories (in order of preference):
 * - Windows: %USERPROFILE%\bin, %USERPROFILE%\.local\bin
 * - Unix: ~/.local/bin, ~/bin
 */
async function installToUserBin(extensionPath: string, output: vscode.OutputChannel): Promise<boolean> {
    const homeDir = os.homedir();
    const isWindows = process.platform === 'win32';

    // Candidate directories - these are commonly in PATH
    const candidates = isWindows
        ? [
            path.join(homeDir, 'bin'),
            path.join(homeDir, '.local', 'bin'),
        ]
        : [
            path.join(homeDir, '.local', 'bin'),
            path.join(homeDir, 'bin'),
        ];

    // Find source binary
    const sourceBinary = resolveBinaryPath(extensionPath);
    const targetName = isWindows ? 'ai-chain.exe' : 'ai-chain';

    // Try each candidate directory
    for (const binDir of candidates) {
        // Check if directory exists (don't create it - user should have set it up)
        if (!fs.existsSync(binDir)) {
            continue;
        }

        const targetPath = path.join(binDir, targetName);

        // Always overwrite to ensure latest version
        if (fs.existsSync(targetPath)) {
            output.appendLine(`Updating ai-chain at ${targetPath}`);
        }

        // Copy binary to user bin
        try {
            fs.copyFileSync(sourceBinary, targetPath);

            // Ensure executable on Unix
            if (!isWindows) {
                fs.chmodSync(targetPath, 0o755);
            }

            output.appendLine(`Installed ai-chain to ${targetPath}`);
            return true;
        } catch (err) {
            output.appendLine(`Failed to copy to ${targetPath}: ${err}`);
            // Try next candidate
            continue;
        }
    }

    // No suitable bin directory found - try to create ~/.local/bin as fallback
    const fallbackDir = isWindows
        ? path.join(homeDir, 'bin')
        : path.join(homeDir, '.local', 'bin');

    try {
        fs.mkdirSync(fallbackDir, { recursive: true });
        const targetPath = path.join(fallbackDir, targetName);
        fs.copyFileSync(sourceBinary, targetPath);

        if (!isWindows) {
            fs.chmodSync(targetPath, 0o755);
        }

        output.appendLine(`Installed ai-chain to ${targetPath}`);

        // Warn user they may need to add to PATH
        const pathHint = isWindows
            ? `Add ${fallbackDir} to your PATH environment variable`
            : `Add 'export PATH="$PATH:${fallbackDir}"' to your ~/.bashrc or ~/.zshrc`;

        vscode.window.showInformationMessage(
            `Chainlink installed to ${fallbackDir}. ${pathHint}`,
            'OK'
        );

        return true;
    } catch (err) {
        output.appendLine(`Failed to create fallback directory: ${err}`);
        return false;
    }
}

/**
 * Checks if Python is available when Claude Code hooks are configured.
 * Shows a warning if hooks exist but Python cannot be found.
 */
function checkPythonForHooks(workspaceFolder: string, output: vscode.OutputChannel): void {
    // Check if .claude/hooks directory exists with Python scripts
    const claudeHooksDir = path.join(workspaceFolder, '.claude', 'hooks');
    if (!fs.existsSync(claudeHooksDir)) {
        return; // No hooks directory, nothing to check
    }

    // Look for Python files in hooks directory
    let hasPythonHooks = false;
    try {
        const files = fs.readdirSync(claudeHooksDir);
        hasPythonHooks = files.some(f => f.endsWith('.py'));
    } catch {
        return; // Can't read directory, skip check
    }

    if (!hasPythonHooks) {
        return; // No Python hooks, nothing to check
    }

    // Check if Python is available
    const pythonCommands = process.platform === 'win32'
        ? ['python', 'python3', 'py']
        : ['python3', 'python'];

    let pythonFound = false;
    for (const cmd of pythonCommands) {
        try {
            execSync(`${cmd} --version`, {
                stdio: 'pipe',
                timeout: 5000
            });
            pythonFound = true;
            output.appendLine(`Python found: ${cmd}`);
            break;
        } catch {
            // Try next command
        }
    }

    if (!pythonFound) {
        output.appendLine('WARNING: Python not found but Claude Code hooks require it');
        vscode.window.showWarningMessage(
            'AI-Chain: Python is required for Claude Code hooks but was not found. ' +
            'Install Python and ensure it\'s in your PATH for hooks to work.',
            'Install Python',
            'Dismiss'
        ).then(selection => {
            if (selection === 'Install Python') {
                vscode.env.openExternal(vscode.Uri.parse('https://www.python.org/downloads/'));
            }
        });
    }
}
