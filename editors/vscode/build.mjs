// Builds the linter and packs it with the extension. With --install, VS Code gets it too.

import { execFileSync, execSync } from 'node:child_process';
import { copyFileSync, mkdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const { name, version } = JSON.parse(readFileSync(join(here, 'package.json'), 'utf8'));
const show = { cwd: here, stdio: 'inherit' };

const build = ['build', '--release', '-p', 'winter-lint', '--message-format', 'json-render-diagnostics'];
const messages = execFileSync('cargo', build, { cwd: here, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
const program = messages
  .split('\n')
  .filter((line) => line.startsWith('{'))
  .map((line) => JSON.parse(line).executable)
  .find(Boolean);
mkdirSync(join(here, 'bin'), { recursive: true });
copyFileSync(program, join(here, 'bin', process.platform === 'win32' ? 'winter-lint.exe' : 'winter-lint'));

const target = process.platform + '-' + process.arch;
const file = name + '-' + version + '.vsix';
execSync('npx vsce package --target ' + target + ' --allow-missing-repository --skip-license --out ' + file, show);
if (process.argv.includes('--install')) {
  execSync('code --install-extension ' + file + ' --force', show);
}
