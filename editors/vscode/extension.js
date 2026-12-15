// SPDX-License-Identifier: MIT OR Apache-2.0
// **ST-305/ST-405b**: extension mỏng — khởi động `vis lsp --stdio`.
// Ưu tiên shim visup theo workspace (ADR-011 Pha 3) khi người dùng chưa đặt serverPath tường minh.
const { execFile } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');

let vscode;
let LanguageClient;
let TransportKind;
try {
  vscode = require('vscode');
  ({ LanguageClient, TransportKind } = require('vscode-languageclient/node'));
} catch (_) {
  // Cho phép node --check / smoke test resolveVisCommand ngoài VS Code.
}

let client;

function resolveVisCommand(configuredPath, env, homeDir, existsSyncFn) {
  const cfg = typeof configuredPath === 'string' ? configuredPath.trim() : '';
  if (cfg && cfg !== 'vis') {
    return cfg;
  }
  const binName = process.platform === 'win32' ? 'vis.exe' : 'vis';
  const exists = existsSyncFn || fs.existsSync;
  const candidates = [];
  if (env && env.VIS_HOME) {
    candidates.push(path.join(env.VIS_HOME, 'bin', binName));
  }
  const defaultHome = homeDir || os.homedir();
  if (defaultHome) {
    const def = path.join(defaultHome, '.vis', 'bin', binName);
    if (!candidates.includes(def)) candidates.push(def);
  }
  for (const candidate of candidates) {
    if (exists(candidate)) {
      return candidate;
    }
  }
  return 'vis';
}

function activate(context) {
  const workspace = vscode.workspace;
  const configured = workspace.getConfiguration('viscript').get('serverPath');
  const command = resolveVisCommand(configured, process.env, os.homedir(), fs.existsSync);
  const workspaceFolder =
    workspace.workspaceFolders && workspace.workspaceFolders.length > 0
      ? workspace.workspaceFolders[0]
      : undefined;
  const serverOptions = {
    command,
    args: ['lsp', '--stdio'],
    transport: TransportKind.stdio,
    options: workspaceFolder ? { cwd: workspaceFolder.uri.fsPath } : undefined,
  };
  const clientOptions = {
    documentSelector: [{ scheme: 'file', language: 'viscript' }],
  };
  client = new LanguageClient(
    'viscript',
    'ViScript Language Server',
    serverOptions,
    clientOptions,
  );
  context.subscriptions.push(client.start());
  // CodeLens của server phát lệnh `vis.test.run` (uri, tên test) — phải đăng ký ở đây,
  // nếu không bấm lens sẽ báo "command not found".
  const runTest = vscode.commands.registerCommand('vis.test.run', (uriText, testName) => {
    const folder =
      uriText && workspace.getWorkspaceFolder(vscode.Uri.parse(String(uriText)));
    const cwd = folder ? folder.uri.fsPath : undefined;
    const visBin = resolveVisCommand(
      workspace.getConfiguration('viscript').get('serverPath'),
      process.env,
      os.homedir(),
      fs.existsSync,
    );
    const output = vscode.window.createOutputChannel('ViScript Test');
    output.show(true);
    const name = String(testName || '');
    output.appendLine(`vis test --filter ${name}`);
    return new Promise((resolve) => {
      execFile(visBin, ['test', '--filter', name], { cwd }, (err, stdout, stderr) => {
        if (stdout) output.append(stdout);
        if (stderr) output.append(stderr);
        if (err && err.code) output.appendLine(`(vis test thoát ${err.code})`);
        resolve();
      });
    });
  });
  context.subscriptions.push(runTest);
}

function deactivate() {
  return client ? client.stop() : undefined;
}

module.exports = { activate, deactivate, resolveVisCommand };
