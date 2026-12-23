// What the checks of scripted games share: running cargo, and reading the PNGs
// that the engine writes (8 bits, RGBA, not interlaced).
'use strict';
const { spawnSync } = require('child_process');
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');

exports.repo = path.resolve(__dirname, '../../..');

exports.fail = (why) => {
  console.log(why);
  process.exit(1);
};

exports.gameFolder = () => {
  const folder = path.resolve(process.argv[2] || '.');
  if (!fs.existsSync(path.join(folder, 'Cargo.toml'))) exports.fail(`there is no Cargo.toml in ${folder}`);
  // Files that were copied here may have old dates, and Cargo would then not build them again.
  const now = new Date();
  for (const dir of ['src', 'rules']) {
    if (!fs.existsSync(path.join(folder, dir))) continue;
    for (const name of fs.readdirSync(path.join(folder, dir), { recursive: true })) fs.utimesSync(path.join(folder, dir, String(name)), now, now);
  }
  return folder;
};

// Runs cargo and returns what it printed, or stops the check.
exports.cargo = (folder, ...words) => {
  const ran = spawnSync('cargo', words, { cwd: folder, encoding: 'utf8', maxBuffer: 1 << 26 });
  if (ran.error) exports.fail(ran.error.message);
  if (ran.status !== 0) exports.fail(`cargo ${words.join(' ')} failed:\n${ran.stdout}\n${ran.stderr}`);
  return ran.stdout;
};

exports.readPng = (file) => {
  const data = fs.readFileSync(file);
  let at = 8, width = 0, height = 0;
  const parts = [];
  while (at < data.length) {
    const length = data.readUInt32BE(at);
    const type = data.toString('latin1', at + 4, at + 8);
    const body = data.subarray(at + 8, at + 8 + length);
    if (type === 'IHDR') {
      [width, height] = [body.readUInt32BE(0), body.readUInt32BE(4)];
      if (body[8] !== 8 || body[9] !== 6 || body[12] !== 0) throw new Error(`${file}: not 8-bit RGBA`);
    }
    if (type === 'IDAT') parts.push(body);
    at += length + 12;
  }
  const raw = zlib.inflateSync(Buffer.concat(parts));
  const row = width * 4;
  const pixels = Buffer.alloc(row * height);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (row + 1)];
    for (let x = 0; x < row; x++) {
      const left = x >= 4 ? pixels[y * row + x - 4] : 0;
      const up = y > 0 ? pixels[(y - 1) * row + x] : 0;
      const corner = x >= 4 && y > 0 ? pixels[(y - 1) * row + x - 4] : 0;
      let guess = [0, left, up, (left + up) >> 1][filter];
      if (filter === 4) {
        const [a, b, c] = [left, up, corner].map((n) => Math.abs(left + up - corner - n));
        guess = a <= b && a <= c ? left : b <= c ? up : corner;
      }
      pixels[y * row + x] = raw[y * (row + 1) + 1 + x] + guess;
    }
  }
  return { width, height, pixels };
};
