import assert from 'node:assert/strict';
import { cpSync, copyFileSync, mkdtempSync, rmSync, writeFileSync, readFileSync, renameSync, readdirSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';
const root = fileURLToPath(new URL('..', import.meta.url));
const scratch = mkdtempSync(join(tmpdir(), 'svr-vendor-test-'));
try {
    cpSync(join(root, 'vendor'), join(scratch, 'vendor'), {recursive:true});
    for (const name of ['third-party.json', 'Cargo.lock', 'THIRD_PARTY_NOTICES.txt']) copyFileSync(join(root,name),join(scratch,name));
    const check = () => spawnSync(process.execPath,[join(root,'scripts/verify-vendored-dependencies.mjs'),scratch],{encoding:'utf8'});
    assert.equal(check().status,0);
    const source=join(scratch,'vendor/signal-hook/src/flag.rs'), original=readFileSync(source);
    writeFileSync(source,'changed');assert.notEqual(check().status,0);
    const manifest=join(scratch,'vendor/signal-hook/.cargo-checksum.json'), manifestOriginal=readFileSync(manifest);
    const forged=JSON.parse(manifestOriginal);forged.files['src/flag.rs']=createHash('sha256').update('changed').digest('hex');
    writeFileSync(manifest,JSON.stringify(forged));assert.notEqual(check().status,0);
    writeFileSync(manifest,manifestOriginal);writeFileSync(source,original);
    const extra=join(scratch,'vendor/signal-hook/unlisted');writeFileSync(extra,'extra');assert.notEqual(check().status,0);rmSync(extra);
    const notices=join(scratch,'THIRD_PARTY_NOTICES.txt'), noticeText=readFileSync(notices);
    writeFileSync(notices,'missing');assert.notEqual(check().status,0);writeFileSync(notices,noticeText);
    const inventory=join(scratch,'third-party.json'), text=readFileSync(inventory,'utf8');
    writeFileSync(inventory,text.replace('"checksum": "','"checksum": "0'));assert.notEqual(check().status,0);
    writeFileSync(inventory,text);
    const entries = JSON.parse(text);
    const refuseInventory = mutate => {
        const changed = structuredClone(entries);
        mutate(changed);
        writeFileSync(inventory, JSON.stringify(changed));
        assert.notEqual(check().status, 0);
        writeFileSync(inventory, text);
    };
    refuseInventory(items => { items[0].directory = '../escape'; });
    refuseInventory(items => { items[1] = items[0]; });
    refuseInventory(items => { items[0].version = '1.0.0\\escape'; });
    refuseInventory(items => { items[0].license_files = ['../LICENSE']; });
    // Explicit license lists and versioned directories must preserve the same sources.
    let explicitNotices = 'Sovra third-party notices\nPinned dependency license texts are reproduced below.\nConditional platform dependencies may not be linked in every executable.\n\n';
    for (const entry of entries) {
        const oldDirectory = entry.directory ?? entry.name;
        entry.license_files ??= [readdirSync(join(scratch, 'vendor', oldDirectory)).find(name => name.toLowerCase() === 'license-mit')];
        entry.directory = `${entry.name}-${entry.version}`;
        if (oldDirectory !== entry.directory) renameSync(join(scratch, 'vendor', oldDirectory), join(scratch, 'vendor', entry.directory));
        explicitNotices += `===== ${entry.name} ${entry.version} =====\n${entry.source}\n\n` + entry.license_files.map(name => `--- ${name} ---\n` + readFileSync(join(scratch, 'vendor', entry.directory, name), 'utf8').replaceAll('\r\n', '\n').trimEnd()).join('\n\n') + '\n\n';
    }
    writeFileSync(notices, explicitNotices);
    const save = () => writeFileSync(inventory, JSON.stringify(entries));
    save(); assert.equal(check().status, 0);
    const licenses = entries[0].license_files;
    for (const invalid of [['../LICENSE'], ['LICENSE-MIT', 'LICENSE-MIT'], [], ['absent'], ['.']]) {
        entries[0].license_files = invalid;
        save(); assert.notEqual(check().status, 0);
    }
    entries[0].license_files = licenses;
    save(); assert.equal(check().status, 0);
    // Model a crate whose third-party license lives below its root.
    const nestedEntry = entries[0];
    const nestedRoot = join(scratch, 'vendor', nestedEntry.directory);
    mkdirSync(join(nestedRoot, 'third-party'));
    const oldLicense = nestedEntry.license_files[0];
    const nestedLicense = `third-party/${oldLicense}`;
    renameSync(join(nestedRoot, oldLicense), join(nestedRoot, nestedLicense));
    const nestedManifestPath = join(nestedRoot, '.cargo-checksum.json');
    const nestedManifest = JSON.parse(readFileSync(nestedManifestPath));
    nestedManifest.files[nestedLicense] = nestedManifest.files[oldLicense];
    delete nestedManifest.files[oldLicense];
    const nestedBytes = JSON.stringify(nestedManifest);
    writeFileSync(nestedManifestPath, nestedBytes);
    nestedEntry.files_manifest_sha256 = createHash('sha256').update(nestedBytes).digest('hex');
    nestedEntry.license_files = [nestedLicense, ...licenses.slice(1)];
    explicitNotices = explicitNotices.replace(`--- ${oldLicense} ---`, `--- ${nestedLicense} ---`);
    writeFileSync(notices, explicitNotices);
    save(); assert.equal(check().status, 0);
    for (const invalid of ['../LICENSE', 'third-party/../LICENSE', '/LICENSE', 'third-party//LICENSE', 'third-party/./LICENSE', 'third-party\\LICENSE']) {
        nestedEntry.license_files = [invalid];
        save(); assert.notEqual(check().status, 0);
    }
    nestedEntry.license_files = [nestedLicense, ...licenses.slice(1)];
    save(); assert.equal(check().status, 0);
    // Synthetic second version: exercise lock identity matching, not Cargo resolution.
    const second = structuredClone(entries[0]);
    second.version = '999.0.0';
    second.directory = `${second.name}-${second.version}`;
    second.source = `https://static.crates.io/crates/${second.name}/${second.name}-${second.version}.crate`;
    cpSync(join(scratch, 'vendor', entries[0].directory), join(scratch, 'vendor', second.directory), {recursive:true});
    const lockPath = join(scratch, 'Cargo.lock');
    const lockText = readFileSync(lockPath, 'utf8');
    const block = lockText.split('[[package]]').find(part => part.includes(`name = "${second.name}"`));
    writeFileSync(lockPath, lockText + '\n[[package]]' + block.replace(`version = "${entries[0].version}"`, `version = "${second.version}"`));
    entries.push(second);
    const secondLicense = second.license_files.map(name => `--- ${name} ---\n` + readFileSync(join(scratch, 'vendor', second.directory, name), 'utf8').replaceAll('\r\n', '\n').trimEnd()).join('\n\n');
    writeFileSync(notices, explicitNotices + `===== ${second.name} ${second.version} =====\n${second.source}\n\n${secondLicense}\n\n`);
    save(); assert.equal(check().status, 0);
    second.checksum = '0'.repeat(64);
    save(); assert.notEqual(check().status, 0);
    console.log('PASS vendor regressions: integrity, identity, simultaneous versions and explicit license validation');
} finally { rmSync(scratch,{recursive:true,force:true}); }
