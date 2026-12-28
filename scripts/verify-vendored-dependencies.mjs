import { readFileSync, readdirSync, lstatSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { join, resolve, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
const root = process.argv[2] ? resolve(process.argv[2]) : fileURLToPath(new URL('..', import.meta.url));
if (lstatSync(join(root, 'vendor')).isSymbolicLink()) throw new Error('vendor root link refused');
const inventory = JSON.parse(readFileSync(join(root, 'third-party.json'), 'utf8'));
const lock = readFileSync(join(root, 'Cargo.lock'), 'utf8').replaceAll('\r\n','\n');
const packages = lock.split('[[package]]').slice(1).filter(block => /^source = "registry\+/m.test(block));
if (!Array.isArray(inventory)) throw new Error('invalid vendor inventory');
const identities = new Set(), directories = new Set();
for (const p of inventory) {
    if (!/^[a-z0-9_-]+$/.test(p.name) || !/^[0-9]+\.[0-9]+\.[0-9]+(?:[-+][a-zA-Z0-9.-]+)?$/.test(p.version)) throw new Error('invalid vendor identity');
    const directory = p.directory ?? p.name;
    if (directory !== p.name && directory !== `${p.name}-${p.version}`) throw new Error('invalid vendor directory name');
    const identity = `${p.name}@${p.version}`;
    if (identities.has(identity) || directories.has(directory)) throw new Error('duplicate vendor identity or directory');
    identities.add(identity); directories.add(directory);
}
if (packages.length !== inventory.length) throw new Error('vendor inventory/lock package count mismatch');
if (JSON.stringify(readdirSync(join(root, 'vendor')).sort()) !== JSON.stringify([...directories].sort())) throw new Error('vendor directory inventory mismatch');
let count = 0;
for (const p of inventory) {
    const block = packages.find(b => b.includes(`\nname = "${p.name}"\n`) && b.includes(`\nversion = "${p.version}"\n`));
    if (!block?.includes(`\nversion = "${p.version}"\n`) || !block.includes(`\nchecksum = "${p.checksum}"\n`)) throw new Error(`vendor lock mismatch: ${p.name}`);
    const directory = join(root, 'vendor', p.directory ?? p.name);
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
const explicitLicenses = inventory.some(p => p.license_files !== undefined);
if (explicitLicenses && inventory.some(p => !Array.isArray(p.license_files) || p.license_files.length === 0)) throw new Error('explicit licenses required for every package');
let notices = 'Sovra third-party notices\nThe following pinned dependency sources are distributed under their MIT option.\nConditional platform dependencies may not be linked in every executable.\n\n';
if (explicitLicenses) notices = 'Sovra third-party notices\nPinned dependency license texts are reproduced below.\nConditional platform dependencies may not be linked in every executable.\n\n';
for (const p of inventory) {
    const expectedSource = `https://static.crates.io/crates/${p.name}/${p.name}-${p.version}.crate`;
    if (p.source !== expectedSource) throw new Error('vendor source identity mismatch');
    const directory = join(root, 'vendor', p.directory ?? p.name);
    const names = p.license_files ?? readdirSync(directory).filter(name => name.toLowerCase() === 'license-mit');
    if ((!explicitLicenses && names.length !== 1) || new Set(names).size !== names.length) throw new Error('vendor license notice missing or duplicated');
    for (const name of names) {
        if (typeof name !== 'string' || name.split('/').some(part => !/^[A-Za-z0-9_.-]+$/.test(part) || part === '.' || part === '..')) throw new Error('unsafe vendor license path');
        if (!lstatSync(join(directory, name)).isFile()) throw new Error('vendor license file missing');
    }
    notices += `===== ${p.name} ${p.version} =====\n${p.source}\n\n` + names.map(name => (explicitLicenses ? `--- ${name} ---\n` : '') + readFileSync(join(directory, name), 'utf8').replaceAll('\r\n','\n').trimEnd()).join('\n\n') + '\n\n';
}
if (readFileSync(join(root, 'THIRD_PARTY_NOTICES.txt'), 'utf8') !== notices) throw new Error('embedded dependency notices changed');
console.log(`PASS vendored integrity: ${inventory.length} pinned crates, ${count} files`);
