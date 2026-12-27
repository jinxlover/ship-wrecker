// Builds the Rust core, bundles the page and packs everything into dist/ and dist/ship-wrecker-itch.zip.
// Usage: node build.mjs [--fast]   (--fast skips the zip)
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync, readdirSync, mkdirSync, rmSync, existsSync, statSync, copyFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { deflateRawSync, crc32 } from 'node:zlib';
import { build } from 'esbuild';
const here = dirname(fileURLToPath(import.meta.url)), at = (...p) => join(here, ...p), out = at('dist'), target = process.env.CARGO_TARGET_DIR || at('target');
execFileSync('cargo', ['build', '--release', '--lib', '--target', 'wasm32-unknown-unknown'], { cwd: here, stdio: 'inherit', env: { ...process.env, CARGO_TARGET_DIR: target } });
rmSync(out, { recursive: true, force: true }); mkdirSync(out, { recursive: true });
await build({ entryPoints: [at('web/src/main.js')], bundle: true, minify: true, format: 'iife', target: ['chrome100', 'firefox100', 'safari16'], outfile: join(out, 'game.js'), legalComments: 'none', plugins: existsSync(at('web/src/audio.js')) ? [] : [{ name: 'silent', setup(b) { b.onResolve({ filter: /audio\.js$/ }, () => ({ path: at('web/src/silent.js') })) } }] });
// Data is packed into scripts, so the page also runs when opened straight from a folder.
const b64 = f => readFileSync(f).toString('base64'), data = { wasm: b64(join(target, 'wasm32-unknown-unknown/release/ship_wrecker.wasm')) }; for (const f of readdirSync(at('web/tex'))) data['tex/' + f.replace('.webp', '')] = b64(at('web/tex', f));
const pack = (name, o) => writeFileSync(join(out, name + '.js'), `(globalThis.SW_PACK=globalThis.SW_PACK||{}).${name}=${JSON.stringify(o)};`); pack('data', data);
const sound = {}; if (existsSync(at('web/audio'))) for (const f of readdirSync(at('web/audio'))) if (/\.(ogg|mp3|m4a|webm|json)$/.test(f)) { const k = f.endsWith('.json') ? f : f; sound[k] = b64(at('web/audio', f)); } pack('sound', sound);
copyFileSync(at('web/index.html'), join(out, 'index.html')); writeFileSync(join(out, 'style.css'), readFileSync(at('web/style.css'), 'utf8').replace('/*FONTS*/', [['Anton', 400, 'anton'], ['Oswald', 400, 'oswald-400'], ['Oswald', 600, 'oswald-600']].map(([n, w, f]) => `@font-face{font-family:${n};font-weight:${w};src:url(data:font/woff2;base64,${b64(at('web/fonts', f + '.woff2'))})}`).join('\n')));
writeFileSync(join(out, 'licences.txt'), ['Anton', 'Oswald'].map(f => `${f} typeface\n\n` + readFileSync(at('web/fonts', f + '-OFL.txt'), 'utf8')).join('\n\n----\n\n'));
const files = readdirSync(out).sort(), size = files.reduce((a, f) => a + statSync(join(out, f)).size, 0); for (const f of files) console.log(`${f}  ${(statSync(join(out, f)).size / 1048576).toFixed(2)} MB`); console.log(`total ${(size / 1048576).toFixed(1)} MB`); if (size > 40 * 1048576) throw new Error('over the 40 MB limit');
if (!process.argv.includes('--fast')) { // a plain zip, index.html at its root
  const parts = [], dir = []; let off = 0; for (const f of files) { const d = readFileSync(join(out, f)), z = deflateRawSync(d, { level: 9 }), n = Buffer.from(f), crc = crc32(d), h = Buffer.alloc(30); h.writeUInt32LE(0x04034b50, 0); h.writeUInt16LE(20, 4); h.writeUInt16LE(8, 8); h.writeUInt16LE(0, 10); h.writeUInt16LE(0x5a21, 12); h.writeUInt32LE(crc, 14); h.writeUInt32LE(z.length, 18); h.writeUInt32LE(d.length, 22); h.writeUInt16LE(n.length, 26); const c = Buffer.alloc(46); c.writeUInt32LE(0x02014b50, 0); c.writeUInt16LE(20, 4); c.writeUInt16LE(20, 6); h.copy(c, 10, 8, 30); c.writeUInt32LE(off, 42); c.writeUInt16LE(n.length, 28); dir.push(c, n); parts.push(h, n, z); off += 30 + n.length + z.length }
  const cd = Buffer.concat(dir), e = Buffer.alloc(22); e.writeUInt32LE(0x06054b50, 0); e.writeUInt16LE(files.length, 8); e.writeUInt16LE(files.length, 10); e.writeUInt32LE(cd.length, 12); e.writeUInt32LE(off, 16); const zip = Buffer.concat([...parts, cd, e]); writeFileSync(join(out, 'ship-wrecker-itch.zip'), zip); console.log(`ship-wrecker-itch.zip  ${(zip.length / 1048576).toFixed(2)} MB`) }
