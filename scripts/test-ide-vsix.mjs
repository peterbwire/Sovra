import assert from 'node:assert/strict';
import { deflateRawSync } from 'node:zlib';
import { verifyIdeVsix, crc32 } from './verify-ide-vsix.mjs';

assert.equal(crc32(Buffer.from('123456789')), 0xcbf43926);
function zip(entries, descriptorStyle = null, deflated = false, trailing = Buffer.alloc(0)) {
    const local = [], central = []; let offset = 0;
    for (const [name, text] of entries) {
        const file = Buffer.from(name), data = Buffer.from(text), crc = crc32(data);
        const packed = deflated ? Buffer.concat([deflateRawSync(data), name === 'extension/package.json' ? trailing : Buffer.alloc(0)]) : data;
        const header = Buffer.alloc(30); header.writeUInt32LE(0x04034b50); header.writeUInt16LE(20, 4);
        header.writeUInt32LE(crc, 14); header.writeUInt32LE(packed.length, 18); header.writeUInt32LE(data.length, 22); header.writeUInt16LE(file.length, 26);
        if (deflated) header.writeUInt16LE(8, 8);
        const streamed = descriptorStyle && name === 'extension/package.json';
        let descriptor = Buffer.alloc(0);
        if (streamed) {
            header.writeUInt16LE(8, 6); header.fill(0, 14, 26);
            const prefix = descriptorStyle === 'signed' ? 4 : 0;
            descriptor = Buffer.alloc(prefix + 12);
            if (prefix) descriptor.writeUInt32LE(0x08074b50);
            descriptor.writeUInt32LE(crc, prefix); descriptor.writeUInt32LE(packed.length, prefix + 4); descriptor.writeUInt32LE(data.length, prefix + 8);
        }
        local.push(header, file, packed, descriptor);
        const directory = Buffer.alloc(46); directory.writeUInt32LE(0x02014b50); directory.writeUInt16LE(20, 4); directory.writeUInt16LE(20, 6);
        if (streamed) directory.writeUInt16LE(8, 8);
        if (deflated) directory.writeUInt16LE(8, 10);
        directory.writeUInt32LE(crc, 16); directory.writeUInt32LE(packed.length, 20); directory.writeUInt32LE(data.length, 24); directory.writeUInt16LE(file.length, 28); directory.writeUInt32LE(offset, 42);
        central.push(directory, file); offset += header.length + file.length + packed.length + descriptor.length;
    }
    const directory = Buffer.concat(central), end = Buffer.alloc(22); end.writeUInt32LE(0x06054b50);
    end.writeUInt16LE(entries.length, 8); end.writeUInt16LE(entries.length, 10); end.writeUInt32LE(directory.length, 12); end.writeUInt32LE(offset, 16);
    return Buffer.concat([...local, directory, end]);
}
const ide = { name: 'sovra-language', version: '0.3.0', publisher: 'sovra-local' };
const entries = [['[Content_Types].xml', '<Types/>'], ['extension.vsixmanifest', '<Identity Id="sovra-language" Version="0.3.0" Publisher="sovra-local"/>'], ['extension/package.json', '{"name":"sovra-language"}']];
const expected = new Map([['extension/package.json', Buffer.from(entries[2][1])]]);
verifyIdeVsix(zip(entries), expected, ide);
for (const invalid of [
    zip([...entries, entries[2]]), zip([...entries, ['../outside', 'bad']]), zip(entries.slice(0, 2)),
    zip([...entries.slice(0, 2), ['extension/package.json', 'stale source']]),
    zip([entries[0], [entries[1][0], entries[1][1].replace('0.3.0', '0.2.0')], entries[2]]),
    zip([...entries.slice(0, 2), ['extension/package.json', 'x'.repeat(1024 * 1024 + 1)]]),
    Buffer.from('invalid ZIP'), zip(entries).subarray(0, 100),
]) assert.throws(() => verifyIdeVsix(invalid, expected, ide));
const damaged = zip(entries); damaged[damaged.indexOf(Buffer.from('<Types/>'))] ^= 1;
assert.throws(() => verifyIdeVsix(damaged, expected, ide));
// Local headers must describe the same member as the trusted central directory.
for (const change of [
    (bytes, offset) => { bytes[offset + 30] ^= 1; },
    (bytes, offset) => bytes.writeUInt16LE(1, offset + 6),
    (bytes, offset) => bytes.writeUInt16LE(8, offset + 8),
    (bytes, offset) => bytes.writeUInt32LE(0, offset + 14),
    (bytes, offset) => bytes.writeUInt32LE(1, offset + 18),
    (bytes, offset) => bytes.writeUInt32LE(1, offset + 22),
]) {
    const bytes = zip(entries);
    const offset = bytes.indexOf(Buffer.from('extension/package.json')) - 30;
    change(bytes, offset);
    assert.throws(() => verifyIdeVsix(bytes, expected, ide), /VSIX/);
}
// VSCE uses streamed members; both standard descriptor forms retain exact identity.
for (const style of ['signed', 'unsigned']) {
    const streamed = zip(entries, style);
    verifyIdeVsix(streamed, expected, ide);
    const descriptor = streamed.indexOf(Buffer.from(entries[2][1])) + Buffer.byteLength(entries[2][1]);
    const prefix = style === 'signed' ? 4 : 0;
    for (const field of [0, 4, 8]) {
        const invalid = Buffer.from(streamed);
        invalid[descriptor + prefix + field] ^= 1;
        assert.throws(() => verifyIdeVsix(invalid, expected, ide), /VSIX data descriptor/);
    }
}
const missingDescriptor = zip(entries);
const localPackage = missingDescriptor.indexOf(Buffer.from('extension/package.json')) - 30;
const directoryPackage = missingDescriptor.lastIndexOf(Buffer.from('extension/package.json')) - 46;
missingDescriptor.writeUInt16LE(8, localPackage + 6);
missingDescriptor.writeUInt16LE(8, directoryPackage + 8);
assert.throws(() => verifyIdeVsix(missingDescriptor, expected, ide), /VSIX data descriptor/);
// Matching decoded bytes do not admit unused compressed bytes or a second stream.
for (const style of [null, 'signed', 'unsigned']) {
    verifyIdeVsix(zip(entries, style, true), expected, ide);
    for (const suffix of [Buffer.from('unadmitted suffix'), deflateRawSync(Buffer.from('second stream'))]) {
        assert.throws(() => verifyIdeVsix(zip(entries, style, true, suffix), expected, ide), /VSIX/);
    }
}
// Markdown transformations must not bypass exact source identity, including on Windows.
for (const newline of ['\n', '\r\n']) {
    const readme = `# Sovra${newline}[Docs](../../docs/reference/data-host-v3.md)${newline}`;
    const withReadme = [...entries, ['extension/readme.md', readme]];
    const exact = new Map(expected);
    exact.set('extension/readme.md', Buffer.from(readme));
    verifyIdeVsix(zip(withReadme), exact, ide);
    for (const changed of [
        readme.replace('../../docs/', 'https://github.com/peterbwire/Sovra/blob/main/docs/'),
        readme.replaceAll(newline, newline === '\n' ? '\r\n' : '\n'),
    ]) {
        assert.throws(() => verifyIdeVsix(zip([...entries, ['extension/readme.md', changed]]), exact, ide),
            /VSIX differs from current source: extension\/readme\.md/);
    }
}
console.log('VSIX admission: exact source, identity, duplicate/path/missing members, corruption, header/descriptor consistency, complete DEFLATE, size limits and malformed directory passed.');
