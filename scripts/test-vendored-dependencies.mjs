import assert from 'node:assert/strict';
import { cpSync, copyFileSync, mkdtempSync, rmSync, writeFileSync, readFileSync } from 'node:fs';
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
    console.log('PASS vendor regressions: pristine, changed source, extra file and altered package identity');
} finally { rmSync(scratch,{recursive:true,force:true}); }
