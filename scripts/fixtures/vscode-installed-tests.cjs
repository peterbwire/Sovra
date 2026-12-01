const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const path = require('node:path');
const vscode = require('vscode');

exports.run = async function run() {
    const extension = vscode.extensions.getExtension('sovra-local.sovra-language');
    assert.ok(extension, 'Installed Sovra extension is missing');
    const extensions = await fs.realpath(process.env.SOVRA_TEST_EXTENSIONS);
    assert.equal(path.dirname(await fs.realpath(extension.extensionPath)), extensions);
    await require(process.env.SOVRA_TEST_HOST_FIXTURE).run();
    if (!vscode.workspace.isTrusted) {
        const file = vscode.Uri.joinPath(vscode.workspace.workspaceFolders[0].uri, 'main.svr');
        await vscode.workspace.fs.writeFile(file, Buffer.from('fn main() {}'));
        await vscode.window.showTextDocument(await vscode.workspace.openTextDocument(file));
        const started = [];
        const listener = vscode.tasks.onDidStartTask(event => {
            if (event.execution.task.definition.type === 'sovra') started.push(event.execution.task.name);
        });
        try {
            // Restricted commands show a nonmodal trust warning until dismissed.
            void vscode.commands.executeCommand('sovra.run');
            await new Promise(done => setTimeout(done, 1500));
            assert.deepEqual(started, []);
        } finally { listener.dispose(); }
    }
    const mode = vscode.workspace.isTrusted ? 'trusted' : 'restricted';
    await fs.writeFile(process.env.SOVRA_TEST_HOST_REPORT,
        JSON.stringify({ mode, host: vscode.version, version: extension.packageJSON.version,
            sha256: process.env.SOVRA_TEST_VSIX_SHA256 }, null, 2));
};
