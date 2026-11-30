import { readFileSync, readdirSync, lstatSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { join, resolve, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
const root = process.argv[2] ? resolve(process.argv[2]) : fileURLToPath(new URL('..', import.meta.url));
if (lstatSync(join(root, 'vendor')).isSymbolicLink()) throw new Error('vendor root link refused');
const inventory = JSON.parse(readFileSync(join(root, 'third-party.json'), 'utf8'));
const lock = readFileSync(join(root, 'Cargo.lock'), 'utf8').replaceAll('\r\n','\n');
const packages = lock.split('[[package]]').slice(1).filter(block => /^source = "registry\+/m.test(block));
if (packages.length !== inventory.length) throw new Error('vendor inventory/lock package count mismatch');
if (JSON.stringify(readdirSync(join(root, 'vendor')).sort()) !== JSON.stringify(inventory.map(p => p.name).sort())) throw new Error('vendor directory inventory mismatch');
let count = 0;
for (const p of inventory) {
    if (!/^[a-z0-9-]+$/.test(p.name)) throw new Error('invalid vendor name');
    const block = packages.find(b => b.includes(`\nname = "${p.name}"\n`));
    if (!block?.includes(`\nversion = "${p.version}"\n`) || !block.includes(`\nchecksum = "${p.checksum}"\n`)) throw new Error(`vendor lock mismatch: ${p.name}`);
    const directory = join(root, 'vendor', p.name);
    if (!lstatSync(directory).isDirectory() || lstatSync(directory).isSymbolicLink()) throw new Error('invalid vendor directory');
    const manifestBytes = readFileSync(join(directory, '.cargo-checksum.json'));
    if (createHash('sha256').update(manifestBytes).digest('hex') !== p.files_manifest_sha256) throw new Error(`vendor checksum manifest changed: ${p.name}`);
    const sums = JSON.parse(manifestBytes.toString('utf8'));
    if (sums.package !== p.checksum) throw new Error(`vendor package checksum mismatch: ${p.name}`);
    const actual = [];
    function visit(path) {
        for (const name of readdirSync(path)) {
            const file = join(path, name), stat = lstatSync(file);
            if (stat.isSymbolicLink()) throw new Error('vendor link refused');
            if (stat.isDirectory()) visit(file);
            else if (stat.isFile()) actual.push(relative(directory, file).split(sep).join('/'));
            else throw new Error('vendor special file refused');
        }
    }
    visit(directory);
    const expected = Object.keys(sums.files);
    if (JSON.stringify(actual.filter(p => p !== '.cargo-checksum.json').sort()) !== JSON.stringify([...expected].sort())) throw new Error(`vendor file inventory mismatch: ${p.name}`);
    for (const [path, digest] of Object.entries(sums.files)) {
        const file = resolve(directory, path), rel = relative(directory, file);
        if (rel.startsWith('..') || path.includes('\\') || !/^[a-f0-9]{64}$/.test(digest)) throw new Error('unsafe vendor checksum entry');
        if (createHash('sha256').update(readFileSync(file)).digest('hex') !== digest) throw new Error(`vendor source changed: ${p.name}/${path}`);
        count++;
    }
}
let notices = 'Sovra third-party notices\nThe following pinned dependency sources are distributed under their MIT option.\nConditional platform dependencies may not be linked in every executable.\n\n';
for (const p of inventory) {
    const expectedSource = `https://static.crates.io/crates/${p.name}/${p.name}-${p.version}.crate`;
    if (p.source !== expectedSource) throw new Error('vendor source identity mismatch');
    const directory = join(root, 'vendor', p.name);
    const names = readdirSync(directory).filter(name => name.toLowerCase() === 'license-mit');
    if (names.length !== 1) throw new Error('vendor license notice missing');
    notices += `===== ${p.name} ${p.version} =====\n${p.source}\n\n` + readFileSync(join(directory, names[0]), 'utf8').replaceAll('\r\n','\n').trimEnd() + '\n\n';
}
if (readFileSync(join(root, 'THIRD_PARTY_NOTICES.txt'), 'utf8') !== notices) throw new Error('embedded dependency notices changed');
console.log(`PASS vendored integrity: ${inventory.length} pinned crates, ${count} files`);
