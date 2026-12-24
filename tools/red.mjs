// Runs RED (Richly Embedded Documentation) over the engine and every demo.
import { execFile, execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HELP = `node tools/red.mjs [COMMAND]

  check              everything CI asks of the notes (the default)
  fix                follow code that moved and stamp new notes, in every project
  ack KEY...         mark notes as reviewed, by the keys that check prints
  review [ARGS...]   have an agent review what check reports, for a person to approve
                     (--model NAME, --report FILE, --dry-run; CI can run it, see RED's docs/CI.md)
  guide [NAME]       print one of RED's guides (author-seed, review-change, FORMAT, ...)
  cli ARGS...        RED's own command line, e.g. cli show --root demos/seasons 'src/world.rs#new'

RED is fetched once into target/. Set RED_DIR to use a checkout of your own.`;

const RED = {
  url: 'https://github.com/UltimadeiGit/RED.git',
  commit: 'f61f0d24960b86d76652e380225581a12f4024b7',
};

// A game in a repository of its own names it here, and uses this program from its copy of Winter.
const root = resolve(process.env.RED_PROJECT || join(dirname(fileURLToPath(import.meta.url)), '..'));
const target = join(root, 'target');

// What is written by hand to be read and changed, and so needs notes.
const SOURCE = /\.(rs|wgsl|gm|grg|js|mjs|script)$/;
// What RED itself brings, what only feeds a test, and tunings to try things with.
const WITHOUT = /(^|\/)(red|fixtures)\/|^sandbox\/|^editors\/vscode\/test\//;

const git = (...args) => execFileSync('git', ['-C', root, ...args], { encoding: 'utf8', maxBuffer: 1 << 28 });

function redDir() {
  if (process.env.RED_DIR) return resolve(process.env.RED_DIR);
  const dir = join(target, `red-${RED.commit.slice(0, 12)}`);
  if (existsSync(dir)) return dir;
  const half = `${dir}.${process.pid}`;
  mkdirSync(half, { recursive: true });
  const at = (...args) => execFileSync('git', ['-C', half, ...args], { stdio: ['ignore', 'ignore', 'pipe'] });
  try {
    at('init', '--quiet');
    at('fetch', '--quiet', '--depth', '1', RED.url, RED.commit);
    at('checkout', '--quiet', 'FETCH_HEAD');
    renameSync(half, dir);
  } catch (e) {
    rmSync(half, { recursive: true, force: true });
    if (!existsSync(dir)) throw new Error(`RED could not be fetched: ${e.stderr || e.message}`);
  }
  return dir;
}

const cli = () => join(redDir(), 'cli', 'red.js');

// The engine first: the demos' notes link to its notes.
function projects() {
  if (!existsSync(join(root, 'demos'))) return ['.'];
  const demos = readdirSync(join(root, 'demos')).map((d) => `demos/${d}`);
  return ['.', ...demos.filter((d) => existsSync(join(root, d, 'red.toml')))];
}

const files = () => [...new Set(git('ls-files', '-z', '--cached', '--others', '--exclude-standard').split('\0'))]
  .filter((f) => f && existsSync(join(root, f)));

function filesWithoutNotes(all = files()) {
  const known = new Set(all);
  return all.filter((f) => SOURCE.test(f) && !WITHOUT.test(f) && !known.has(`${f}.red`));
}

function withoutNotes() {
  const all = files();
  const known = new Set(all);
  const missing = filesWithoutNotes(all).map((f) => `${f}  has no notes. Write ${f}.red`);
  const strays = all.filter((f) => /^demos\/[^/]+\/Cargo\.toml$/.test(f) && !known.has(`${dirname(f)}/red.toml`))
    .map((f) => `${dirname(f)}  has no red.toml. Copy another demo's, and list it in the root's`);
  return [...strays, ...missing];
}

function checkOne(program, project) {
  return new Promise((done, fail) => {
    const args = [program, 'check', '--json', '--root', join(root, project)];
    execFile(process.execPath, args, { maxBuffer: 1 << 28 }, (error, out, err) => {
      try {
        done(JSON.parse(out).map((i) => `${i.key || i.project}  ${i.message}`));
      } catch {
        fail(new Error(`red check failed in ${project}: ${err || error || out}`));
      }
    });
  });
}

// Warnings count too: they are how RED says that new code may need notes.
async function problems() {
  const program = cli();
  const found = await Promise.all(projects().map((p) => checkOne(program, p)));
  return [...withoutNotes(), ...new Set(found.flat())];
}

const ADVICE = `Write or correct the notes now, as AGENTS.md says ("Notes"), without being asked:
  1. node tools/red.mjs fix            follows moved code and stamps new notes
  2. read each note above against the code as it is, and correct it where it is no longer true
  3. node tools/red.mjs ack KEY...     only for notes you have read
  4. node tools/red.mjs                until nothing is left`;

async function check() {
  const found = await problems();
  console.log(found.length ? `${found.join('\n')}\n\n${found.length} problem(s).\n${ADVICE}` : 'RED: all notes are up to date.');
  return found.length ? 1 : 0;
}

// What the notes and the code are now, in a few characters.
function state() {
  const hash = createHash('sha256').update(git('rev-parse', 'HEAD'));
  for (const line of git('status', '--porcelain', '-z', '--no-renames', '--untracked-files=all').split('\0').filter(Boolean)) {
    const at = statSync(join(root, line.slice(3)), { throwIfNoEntry: false });
    hash.update(`${line} ${at ? at.mtimeMs : ''}\n`);
  }
  return hash.digest('hex');
}

// For Claude Code, when it is about to end its turn: exit code 2 sends it back to work
// with what is on stderr. Each state is reported once, so it can never go round in circles.
async function hook() {
  const seen = join(target, 'red-seen');
  const now = state();
  if (existsSync(seen) && readFileSync(seen, 'utf8') === now) return 0;
  const found = await problems();
  mkdirSync(target, { recursive: true });
  writeFileSync(seen, now);
  if (!found.length) return 0;
  const shown = found.slice(0, 40);
  if (found.length > shown.length) shown.push(`... and ${found.length - shown.length} more`);
  console.error(`RED's notes are behind the code:\n\n${shown.join('\n')}\n\n${ADVICE}

If this comes from work of the user's that you did not touch, or they asked for something
that rules it out, leave it and tell them in a line.`);
  return 2;
}

function run(args) {
  const { status, error } = spawnSync(process.execPath, [cli(), ...args], { stdio: 'inherit' });
  if (error) throw error;
  return status ?? 1;
}

function ack(keys) {
  if (!keys.length) throw new Error('ack what? Give the keys that check prints');
  const roots = new Map(projects().map((p) =>
    [/^name\s*=\s*"(.+)"/m.exec(readFileSync(join(root, p, 'red.toml'), 'utf8'))[1], join(root, p)]));
  const each = new Map();
  for (const key of keys) {
    const [, project, rest] = /^([\w-]+):(.+)$/.exec(key) || [];
    if (!roots.has(project)) throw new Error(`'${key}' does not begin with a project of this repository, as in seasons:src/world.rs.red#new`);
    each.set(project, [...(each.get(project) || []), rest]);
  }
  const codes = [...each].map(([project, notes]) => run(['ack', '--root', roots.get(project), ...notes]));
  return Math.max(...codes);
}

function review(args) {
  const seed = filesWithoutNotes();
  return run(['review', ...projects().map((p) => join(root, p)), '--root', root, ...(seed.length ? ['--seed', seed.join(',')] : []), ...args]);
}

function guide(name) {
  const at = (f) => join(redDir(), f);
  if (!name) return console.log(`FORMAT\n${readdirSync(at('prompts')).filter((f) => f.endsWith('.md')).join('\n').replaceAll('.md', '')}`);
  if (!/^[\w-]+$/.test(name)) throw new Error(`no guide '${name}'`);
  console.log(readFileSync(at(name === 'FORMAT' ? 'docs/FORMAT.md' : `prompts/${name}.md`), 'utf8'));
}

const [command = 'check', ...args] = process.argv.slice(2);
try {
  if (command === 'check') process.exitCode = await check();
  else if (command === 'fix') process.exitCode = Math.max(...projects().map((p) => run(['fix', '--root', join(root, p)])));
  else if (command === 'ack') process.exitCode = ack(args);
  else if (command === 'review') process.exitCode = review(args);
  else if (command === 'guide') guide(args[0]);
  else if (command === 'cli') process.exitCode = run(args);
  else if (command === '--hook') process.exitCode = await hook();
  else {
    console.log(HELP);
    process.exitCode = ['help', '--help'].includes(command) ? 0 : 1;
  }
} catch (e) {
  // As a hook, 1 lets Claude end its turn: not being online is no reason to keep it.
  console.error(`red: ${e.message}`);
  process.exitCode = 1;
}
