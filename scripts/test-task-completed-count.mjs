// Public pilot acceptance checks; not the blinded study's independent oracle.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync, readdirSync, statSync, existsSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const compiler = resolve('target/debug/svr');
const source = resolve(process.argv[2] ?? 'dogfood/01-task-manager/main.svr');
const dir = mkdtempSync(join(tmpdir(), 'svr-count-pilot-'));
function run(exe, args, status = 0) {
    const r = spawnSync(exe, args, { encoding: 'utf8', timeout: 30000 });
    assert.ifError(r.error);
    assert.equal(r.status, status, r.stdout + r.stderr);
    assert.equal(r.stderr, '');
    return r.stdout.replaceAll('\r\n', '\n');
}
try {
    const js = join(dir, 'app.cjs');
    writeFileSync(js, run(compiler, ['build', '--emit', 'js', source]));
    for (const [engine, exe, prefix] of [
        ['interpreter', compiler, ['run', source, '--']],
        ['javascript', process.execPath, [js]],
    ]) {
        const file = join(dir, engine + '.txt');
        const count = (status = 0) => run(exe, [...prefix, 'completed-count', file], status);
        assert.equal(count(), 'completed 0\n', 'missing file');
        assert.equal(existsSync(file), false);
        for (const [label, state, expected] of [
            ['empty', 'SVR-TASKS-2\n1\n', 0],
            ['mixed', 'SVR-TASKS-2\n8\n1|0|Open\n3|1|Café|猫\n7|1|Done\n', 2],
            ['all open', 'SVR-TASKS-2\n2\n1|0|Open\n', 0],
            ['all done', 'SVR-TASKS-2\n3\n1|1|One\n2|1|Two\n', 2],
            ['legacy', 'SVR-TASKS-1\n3\n1|1|Old\n0|0|\n2|0|Open\n', 1],
        ]) {
            writeFileSync(file, state);
            writeFileSync(file + '.view', 'SVR-TASK-VIEW-1\nopen\nnot found');
            writeFileSync(file + '.page', 'SVR-TASK-PAGE-1\n99\n');
            const paths = [file, file + '.view', file + '.page'];
            const before = paths.map(p => [readFileSync(p), statSync(p, { bigint: true }).mtimeNs]);
            const entries = readdirSync(dir).sort();
            for (let n = 0; n < 3; n++) assert.equal(count(), `completed ${expected}\n`, label);
            paths.forEach((p, i) => {
                assert.deepEqual(readFileSync(p), before[i][0], label);
                assert.equal(statSync(p, { bigint: true }).mtimeNs, before[i][1], label);
            });
            assert.deepEqual(readdirSync(dir).sort(), entries, 'no locks or sidecars');
        }
        for (const data of ['bad', 'SVR-TASKS-2\n3\n1|1|A\n1|0|B\n',
            'SVR-TASKS-2\n2\n1|2|A\n', 'SVR-TASKS-2\n2\n1|1|A']) {
            writeFileSync(file, data);
            assert.equal(count(1), 'error: invalid task file\n');
            assert.equal(readFileSync(file, 'utf8'), data);
        }
        writeFileSync(file, Buffer.from([255]));
        assert.equal(count(1), 'error: load invalid_utf8\n');
        assert.deepEqual(readFileSync(file), Buffer.from([255]));
        for (const args of [[], [file, 'extra']]) {
            assert.equal(run(exe, [...prefix, 'completed-count', ...args], 1),
                'error: expected completed-count <path>\n');
        }
        console.log(`${engine}: completed-count acceptance passed`);
    }
} finally { rmSync(dir, { recursive: true, force: true }); }
