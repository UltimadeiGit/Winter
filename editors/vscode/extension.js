// Runs winter-lint on every rule and model file, shows what it finds, and asks it what
// names mean.

const vscode = require('vscode');
const { spawn } = require('child_process');
const path = require('path');

const FILES = '**/*.{grg,gm}';
const GRGEN = { language: 'grgen', scheme: 'file' };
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
        const files = await sources();
        show(files.length > 0 ? await run({ files }) : []);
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

  function run(request) {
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
      child.stdin.end(JSON.stringify(request));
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
        const [other, what] = problem.also;
        diagnostic.relatedInformation = [new vscode.DiagnosticRelatedInformation(place(other), what)];
      }
      byFile.set(problem.path, [...(byFile.get(problem.path) || []), diagnostic]);
    }
    problems.clear();
    problems.set([...byFile].map(([file, list]) => [vscode.Uri.file(file), list]));
  }

  /** What the name at a position means, or null. */
  async function meaning(document, position) {
    const at = { path: document.uri.fsPath, line: position.line, column: position.character };
    try {
      return await run({ files: await sources(), at });
    } catch (error) {
      output.appendLine(String(error.message || error));
      return null;
    }
  }

  const place = (found) => new vscode.Location(vscode.Uri.file(found.path), range(found));

  const hovers = {
    async provideHover(document, position) {
      const found = await meaning(document, position);
      if (!found) {
        return null;
      }
      const text = new vscode.MarkdownString();
      text.appendCodeblock(found.text, 'grgen');
      if (found.comment) {
        // appendText would keep long lines from wrapping.
        text.appendMarkdown(found.comment.replace(/[^\p{L}\p{N}\s]/gu, (c) => '&#' + c.codePointAt(0) + ';') + '\n\n');
      }
      const { path: file, line } = found.definition;
      text.appendMarkdown('*' + found.kind + ', ' + path.basename(file) + ':' + (line + 1) + '*');
      return new vscode.Hover(text, range(found.at));
    },
  };

  const definitions = {
    async provideDefinition(document, position) {
      const found = await meaning(document, position);
      return found && place(found.definition);
    },
  };

  const references = {
    async provideReferences(document, position, { includeDeclaration }) {
      const found = await meaning(document, position);
      if (!found) {
        return [];
      }
      const { path: file, line, start } = found.definition;
      const isDeclaration = (m) => m.path === file && m.line === line && m.start === start;
      return found.mentions.filter((m) => includeDeclaration || !isDeclaration(m)).map(place);
    },
  };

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
    vscode.languages.registerHoverProvider(GRGEN, hovers),
    vscode.languages.registerDefinitionProvider(GRGEN, definitions),
    vscode.languages.registerReferenceProvider(GRGEN, references),
    vscode.commands.registerCommand('grgen.check', () => schedule(0)),
    { dispose: () => clearTimeout(timer) },
  );
  schedule(0);
}

module.exports = { activate };
