// Runs the grammar the way VS Code does.

import assert from 'node:assert/strict';
import { execSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const require = createRequire(import.meta.url);
const oniguruma = require('vscode-oniguruma');
const { INITIAL, Registry, parseRawGrammar } = require('vscode-textmate');

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '../../..');
await oniguruma.loadWASM(readFileSync(require.resolve('vscode-oniguruma/release/onig.wasm')).buffer);
const path = join(here, '../syntaxes/grgen.tmLanguage.json');
const registry = new Registry({
  onigLib: Promise.resolve({
    createOnigScanner: (patterns) => new oniguruma.OnigScanner(patterns),
    createOnigString: (text) => new oniguruma.OnigString(text),
  }),
  loadGrammar: async () => parseRawGrammar(readFileSync(path, 'utf8'), path),
});
const grammar = await registry.loadGrammar('source.grgen');

/** Each line's tokens, with their innermost scope and how deep the line begins. */
function read(text) {
  let stack = INITIAL;
  return text.split(/\r?\n/).map((line) => {
    const depth = stack.depth;
    const result = grammar.tokenizeLine(line, stack);
    stack = result.ruleStack;
    const tokens = result.tokens.map((t) => ({
      text: line.slice(t.startIndex, t.endIndex),
      scope: t.scopes.at(-1).replace(/\.grgen$/, ''),
      scopes: t.scopes,
    }));
    return { line, depth, tokens };
  });
}

/** Checks scopes given as ['text', 'scope', ...], in the order they come. */
function expect(text, ...wanted) {
  const tokens = read(text).flatMap((l) => l.tokens);
  let from = 0;
  for (let i = 0; i < wanted.length; i += 2) {
    const [word, scope] = [wanted[i], wanted[i + 1]];
    const at = tokens.findIndex((t, n) => n >= from && t.text.trim() === word);
    assert.notEqual(at, -1, word + ' is not a token of its own after the one before it, in ' + text);
    assert.ok(tokens[at].scope.startsWith(scope), word + ' is ' + tokens[at].scope + ', not ' + scope + ', in ' + text);
    from = at + 1;
  }
}

const TYPE = 'entity.name.type';
const RULE = 'entity.name.function';
const NAME = 'variable.other.readwrite';
const FIELD = 'variable.other.property';
const EDGE = 'keyword.operator.edge';
const SIGN = 'keyword.operator.arithmetic';

test('models', () => {
  expect('abstract node class A extends B, C { x:int = -4; y = E::one; l:array<D>; }',
    'abstract', 'storage.modifier', 'node', 'storage.type', 'class', 'storage.type', 'A', TYPE,
    'B', 'entity.other.inherited-class', 'x', FIELD, 'int', 'storage.type', '4', 'constant.numeric',
    'y', FIELD, 'E', TYPE, 'one', 'variable.other.enummember', 'l', FIELD, 'array', 'storage.type', 'D', TYPE);
  expect('enum E { one, two = 7 }\nedge class F;', 'E', TYPE, 'one', 'variable.other.enummember', '7', 'constant.numeric', 'F', TYPE);
});

test('patterns', () => {
  expect("rule R(x:N, -e:E->, var i:int) : (N, int) { x -e-> y:A\\(B + C); ", 'rule', 'storage.type', 'R', RULE,
    'x', NAME, 'N', TYPE, '-', EDGE, 'e', NAME, 'E', TYPE, '->', EDGE, 'var', 'storage.type', 'i', NAME,
    'int', 'storage.type', 'N', TYPE, 'x', NAME, 'y', NAME, 'A', TYPE, 'B', TYPE, 'C', TYPE);
  expect('test T { a <-:E- :N ?--? b <-- c; p:Sub(a, 1 - 2); :typeof(a)<b>; hom(a, b); }',
    '<-', EDGE, 'E', TYPE, '-', EDGE, 'N', TYPE, '?--?', EDGE, '<--', EDGE,
    'p', NAME, 'Sub', RULE, 'a', NAME, '-', SIGN, 'typeof', 'keyword', 'b', NAME, 'hom', 'keyword.control');
  expect('test T { negative { x --> ; } alternative { One { } Two { } } if { x.a > 1 ? b : c; } }',
    'negative', 'keyword.control', 'alternative', 'keyword.control', 'One', RULE, 'Two', RULE,
    'if', 'keyword.control', 'a', FIELD, '>', 'keyword.operator.comparison', 'b', NAME, ':', 'keyword.operator.ternary', 'c', NAME);
});

test('rewrites', () => {
  expect('rule R { modify { a !-e->! b:M<a, c>@(k = 1); p(1 --- yield s); --- def var s:int = 0; eval { yield s = a.k - 1; } emit("\\n"); } }',
    'modify', 'keyword.control', '!', EDGE, 'M', TYPE, 'a', NAME, 'k', FIELD, 'p', RULE, '---', 'keyword.control',
    'yield', 'keyword.control', 's', NAME, '---', 'keyword.control', 'def', 'storage.type', 'int', 'storage.type',
    'eval', 'keyword.control', 'yield', 'keyword.control', 's', NAME, 'k', FIELD, '-', SIGN, 'emit', 'support.function',
    '\\n', 'constant.character.escape');
});

test('statements', () => {
  expect('procedure P(ref l:array<int>) : (int) { for(i:int in [0:n]) { if (i == ::g) { continue; } } (l[0], def var q:T) = f(Math::sin(1.0)); return (q); }',
    'P', RULE, 'l', NAME, 'array', 'storage.type', 'int', 'storage.type', 'for', 'keyword.control', 'i', NAME,
    'int', 'storage.type', 'in', 'keyword.control', 'n', NAME, 'if', 'keyword.control', 'g', 'variable.other.global',
    'continue', 'keyword.control', 'def', 'storage.type', 'q', NAME, 'T', TYPE, 'f', RULE, 'Math', 'support.class',
    'sin', 'support.function', '1.0', 'constant.numeric.float', 'return', 'keyword.control');
  expect('function f(x:N) : double { return ((int) x.size() + E::a); }', 'f', RULE, 'double', 'storage.type',
    'int', 'storage.type', 'size', RULE, 'E', TYPE, 'a', 'variable.other.enummember');
});

test('sequences', () => {
  expect('rule R { modify { --- exec((a:N, b) = One(x, 1) ;> [Two]* && $.(0.5 Three, 1 Four) ;> if{ok; Five} ;> { a.k = 1; } ;> in x.shape { Six }); } }',
    'exec', 'keyword.control', 'a', NAME, 'N', TYPE, 'b', NAME, '=', 'keyword.operator.assignment', 'One', RULE,
    'x', NAME, ';>', 'keyword.operator.sequence', 'Two', RULE, '*', 'keyword.operator.sequence', '0.5', 'constant.numeric',
    'Three', RULE, 'Four', RULE, 'if', 'keyword.control', 'Five', RULE, 'k', FIELD, 'in', 'keyword.control',
    'shape', FIELD, 'Six', RULE);
  expect('rule R { modify { --- exec(for{m:match<T> in [?T(1)]; U(m.x) => ::w} ;> v:int = 3 ;> W); } }',
    'for', 'keyword.control', 'm', NAME, 'match', 'storage.type', 'T', TYPE, 'in', 'keyword.control', 'T', RULE,
    'U', RULE, 'x', FIELD, 'w', 'variable.other.global', 'v', NAME, 'int', 'storage.type', '3', 'constant.numeric', 'W', RULE);
});

test('comments and text do not leak', () => {
  expect('#include "a.grg"\n/* rule\n x */ // rule Y {\nvar ::g:int;', '#include', 'keyword.control.directive', '"a.grg"', 'string', 'g', 'variable.other.global');
  expect('rule R { x:N; modify { --- emit("never ends\n); } }\nrule S { }', 'S', RULE);
});

/** The lines of a file with nothing where its comments were. */
function withoutComments(text) {
  const blank = (found) => (found.startsWith('"') ? found : found.replace(/[^\r\n]/g, ' '));
  return text.replace(/"(?:\\.|[^"\\\r\n])*"|\/\*[\s\S]*?\*\/|\/\/.*/g, blank).split(/\r?\n/);
}

test('every file in the repository comes out balanced', () => {
  const files = execSync('git ls-files -z -- "*.grg" "*.gm"', { cwd: root, encoding: 'utf8' }).split('\0').filter(Boolean);
  assert.ok(files.length > 10);
  const starts = /^(rule|test|pattern|function|procedure|var|ref|enum|abstract|const|node|edge|class|undirected|directed|arbitrary|#)/;
  for (const file of files) {
    const text = readFileSync(join(root, file), 'utf8');
    const code = withoutComments(text);
    read(text).forEach(({ depth, tokens }, i) => {
      // A line of a comment may begin with any of these words.
      if (starts.test(code[i])) {
        assert.equal(depth, 1, file + ':' + (i + 1) + ' is still inside what came before it');
      }
      for (const { text, scopes } of tokens) {
        assert.ok(scopes.length > 1 || /^\s*$/.test(text), file + ':' + (i + 1) + ': nothing covers ' + text);
        assert.ok(!scopes.some((s) => s.startsWith('invalid')), file + ':' + (i + 1) + ': ' + text);
      }
    });
  }
});

test('names in the repository are coloured as what they are', () => {
  const files = execSync('git ls-files -z -- "demos/*.grg"', { cwd: root, encoding: 'utf8' }).split('\0').filter(Boolean);
  for (const file of files) {
    const text = readFileSync(join(root, file), 'utf8');
    const used = [...text.matchAll(/#using "(.*?)"/g)].map((m) => readFileSync(join(root, dirname(file), m[1]), 'utf8')).join('\n');
    const all = (pattern, from) => new Set([...from.matchAll(pattern)].map((m) => m[1]));
    const classes = all(/\bclass (\w+)/g, used);
    const rules = all(/^(?:rule|test|pattern|function|procedure) (\w+)/gm, text);
    read(text).forEach(({ tokens }, i) => {
      for (const { text: word, scope } of tokens) {
        const [isClass, isRule] = [classes.has(word), rules.has(word)];
        if (isClass === isRule || /comment|string/.test(scope)) continue;
        // A name can be used again for something else in a rule.
        const wanted = isClass ? 'entity.name' : /entity\.name\.function|variable|support\.function/;
        assert.match(scope, new RegExp(wanted), file + ':' + (i + 1) + ': ' + word);
      }
    });
  }
});
