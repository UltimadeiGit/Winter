// Runs winter-lint on every rule and model file, and shows what it finds.

const vscode = require('vscode');
const { spawn } = require('child_process');
const path = require('path');

const FILES = '**/*.{grg,gm}';
const DELAY = 200; // milliseconds after the last key

const SEVERITY = {
  error: vscode.DiagnosticSeverity.Error,
  warning: vscode.DiagnosticSeverity.Warning,
  information: vscode.DiagnosticSeverity.Information,
  hint: vscode.DiagnosticSeverity.Hint,
};

function activate(context) {
  const problems = vscode.languages.createDiagnosticCollection('grgen');
  const output = vscode.window.createOutputChannel('GrGen');
  let timer;
  let running = false;
  let again = false;
  let warned = false;

  const settings = () => vscode.workspace.getConfiguration('grgen.lint');

  /** The path of the linter: a setting, or the one packed with the extension. */
  function linter() {
    const name = process.platform === 'win32' ? 'winter-lint.exe' : 'winter-lint';
    return settings().get('path') || context.asAbsolutePath(path.join('bin', name));
  }

  function schedule(delay = DELAY) {
    clearTimeout(timer);
    timer = setTimeout(check, delay);
  }

  /** Everything is checked each time, since a model affects all that use it. */
  async function check() {
    if (running) {
      again = true;
      return;
    }
    running = true;
    try {
      if (settings().get('enabled')) {
        show(await run(await sources()));
      } else {
        problems.clear();
      }
      warned = false;
    } catch (error) {
      output.appendLine(String(error.message || error));
      if (!warned) {
        warned = true;
        const choice = vscode.window.showErrorMessage('GrGen files cannot be checked: ' + error.message, 'Details');
        choice.then((chosen) => chosen && output.show());
      }
    } finally {
      running = false;
      if (again) {
        again = false;
        schedule(0);
      }
    }
  }

  /** Files in the workspace and open ones, with whatever is not saved yet. */
  async function sources() {
    const found = await vscode.workspace.findFiles(FILES, settings().get('exclude'));
    const files = new Map(found.map((uri) => [uri.fsPath, { path: uri.fsPath }]));
    for (const document of vscode.workspace.textDocuments) {
      if (document.languageId === 'grgen' && document.uri.scheme === 'file') {
        const { fsPath } = document.uri;
        files.set(fsPath, { path: fsPath, text: document.isDirty ? document.getText() : null });
      }
    }
    return [...files.values()];
  }

  function run(files) {
    if (files.length === 0) {
      return [];
    }
    return new Promise((resolve, reject) => {
      const child = spawn(linter(), ['--json'], { windowsHide: true });
      const [out, errors] = [[], []];
      child.on('error', reject);
      child.stdout.on('data', (data) => out.push(data));
      child.stderr.on('data', (data) => errors.push(data));
      child.stdin.on('error', () => {}); // it stopped early, which 'close' reports
      child.on('close', (code) => {
        if (code !== 0) {
          reject(new Error('winter-lint failed. ' + Buffer.concat(errors).toString().trim()));
          return;
        }
        try {
          resolve(JSON.parse(Buffer.concat(out).toString()));
        } catch (error) {
          reject(error);
        }
      });
      child.stdin.end(JSON.stringify({ files }));
    });
  }

  function show(found) {
    const levels = settings().get('levels') || {};
    const byFile = new Map();
    for (const problem of found) {
      const level = problem.lint === 'error' ? 'error' : levels[problem.lint] || problem.level;
      if (level === 'off') {
        continue;
      }
      const diagnostic = new vscode.Diagnostic(range(problem), problem.message, SEVERITY[level]);
      diagnostic.source = 'grgen';
      if (problem.lint !== 'error') {
        diagnostic.code = problem.lint;
      }
      if (problem.lint.startsWith('unused-') || problem.lint === 'unreachable') {
        diagnostic.tags = [vscode.DiagnosticTag.Unnecessary];
      }
      if (problem.also) {
        const [place, what] = problem.also;
        const location = new vscode.Location(vscode.Uri.file(place.path), range(place));
        diagnostic.relatedInformation = [new vscode.DiagnosticRelatedInformation(location, what)];
      }
      byFile.set(problem.path, [...(byFile.get(problem.path) || []), diagnostic]);
    }
    problems.clear();
    problems.set([...byFile].map(([file, list]) => [vscode.Uri.file(file), list]));
  }

  const range = ({ line, start, end }) => new vscode.Range(line, start, line, end);
  const ifGrgen = (document) => document.languageId === 'grgen' && schedule();
  const watcher = vscode.workspace.createFileSystemWatcher(FILES);
  context.subscriptions.push(
    problems,
    output,
    watcher,
    watcher.onDidCreate(() => schedule()),
    watcher.onDidChange(() => schedule()),
    watcher.onDidDelete(() => schedule()),
    vscode.workspace.onDidOpenTextDocument(ifGrgen),
    vscode.workspace.onDidCloseTextDocument(ifGrgen),
    vscode.workspace.onDidChangeTextDocument((event) => ifGrgen(event.document)),
    vscode.workspace.onDidChangeWorkspaceFolders(() => schedule()),
    vscode.workspace.onDidChangeConfiguration((event) => event.affectsConfiguration('grgen') && schedule()),
    vscode.commands.registerCommand('grgen.check', () => schedule(0)),
    { dispose: () => clearTimeout(timer) },
  );
  schedule(0);
}

module.exports = { activate };
