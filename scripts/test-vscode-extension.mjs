import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createRequire } from 'node:module';
import { copyFile, mkdtemp, mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { execFileSync, spawn } from 'node:child_process';
import { buildDeveloperTools } from './build-developer-tools.mjs';

// Optional official host test; dependencies come from NODE_PATH or local tools.
const { runTests, downloadAndUnzipVSCode, resolveCliPathFromVSCodeExecutablePath } = createRequire(import.meta.url)('@vscode/test-electron');
const scratch = await mkdtemp(join(tmpdir(), 'sovra-vscode-test-'));
const artifacts = resolve('target/ide');
await mkdir(artifacts, { recursive: true });
const untrusted = process.env.SOVRA_TEST_UNTRUSTED === '1';
const v2 = process.env.SOVRA_TEST_V2 === '1';
const generics = process.env.SOVRA_TEST_GENERICS === '1';
const packageWorkspace = process.env.SOVRA_TEST_PACKAGE_WORKSPACE === '1';
const genericPackage = process.env.SOVRA_TEST_GENERIC_PACKAGE_WORKSPACE === '1';
if ([untrusted, packageWorkspace, genericPackage, v2, generics].filter(Boolean).length > 1) throw new Error('Choose one host acceptance mode');
const workspace = join(scratch, 'workspace with spaces');
if (packageWorkspace) {
    await mkdir(join(workspace, 'app/src'), { recursive: true }); await mkdir(join(workspace, 'lib'), { recursive: true });
    await writeFile(join(workspace, 'app/sovra.toml'), '[project]\nname = "app"\nentry = "src/main.svr"\n[dependencies.api]\npath = "../lib"\n');
    await writeFile(join(workspace, 'lib/sovra.toml'), '[project]\nname = "lib"\nentry = "main.svr"\n');
    await writeFile(join(workspace, 'app/src/main.svr'), 'use api::exports; fn main() { print(api::exports::value()); }');
    await writeFile(join(workspace, 'lib/main.svr'), '// λ😀\r\nmod exports { export fn value() -> Int { return 1; } } fn main() {}');
    await writeFile(join(workspace, 'notes.svr'), 'fn main() {}');
}
if (genericPackage) {
    await mkdir(join(workspace, 'app/src'), { recursive: true }); await mkdir(join(workspace, 'lib'), { recursive: true });
    await writeFile(join(workspace, 'app/sovra.toml'), '[project]\nname="app"\nentry="src/main.svr"\n[dependencies.api]\npath="../lib"\n');
    await writeFile(join(workspace, 'lib/sovra.toml'), '[project]\nname="lib"\nentry="main.svr"\n[modules]\nvalues="values.svr"\n');
    await writeFile(join(workspace, 'lib/main.svr'), 'fn main(){}');
    await writeFile(join(workspace, 'lib/values.svr'), '// λ😀\r\nmod values {export struct Box<T>{value:T}export fn id<T>(x:T)->T{return x;}}');
    await writeFile(join(workspace, 'app/src/main.svr'), '// λ😀\r\nuse api::values;type Alias<T>=api :: values :: Box<T>;fn copy<T>(x:Alias<T>)->Alias<T>{let saved:Alias<T>=x;return api::values::id::<Alias<T>>(saved);}fn main(){let item=api::values::Box::<Int>{value:1};let read=item.value;let result=copy::<Int>(item);}');
    await writeFile(join(workspace, 'notes.svr'), 'fn main(){}');
}
if (v2 || generics) {
    await mkdir(join(workspace, 'src'), { recursive: true });
    await writeFile(join(workspace, 'src/main.svr'), 'fn main(){}');
    await writeFile(join(workspace, 'sovra.toml'), '[project]\nname="app"\nentry="src/main.svr"\n[dependencies.missing]\npath="missing"\n');
}
if (untrusted) {
    await mkdir(join(scratch, 'workspace'));
    await mkdir(join(scratch, 'profile/User'), { recursive: true });
    await writeFile(join(scratch, 'profile/User/settings.json'), JSON.stringify({ 'security.workspace.trust.startupPrompt': 'never', 'security.workspace.trust.emptyWindow': false }));
}
try {
    const options = {
        version: '1.106.0', cachePath: process.env.SOVRA_VSCODE_CACHE || join(scratch, 'downloads'),
        extensionDevelopmentPath: resolve('toolchain/ide'),
        extensionTestsPath: resolve(genericPackage ? 'scripts/fixtures/vscode-generic-package-tests.cjs' : generics ? 'scripts/fixtures/vscode-generics-tests.cjs' : v2 ? 'scripts/fixtures/vscode-v2-tests.cjs' : packageWorkspace ? 'scripts/fixtures/vscode-package-tests.cjs' : 'scripts/fixtures/vscode-extension-tests.cjs'),
        extensionTestsEnv: { SOVRA_TEST_COMPILER: resolve('target/debug', process.platform === 'win32' ? 'svr.exe' : 'svr'), SOVRA_TEST_NODE: process.execPath, SOVRA_TEST_ARTIFACTS: artifacts, SOVRA_TEST_UNTRUSTED: untrusted ? '1' : '0', SOVRA_TEST_WORKSPACE: (packageWorkspace || genericPackage || v2 || generics) ? workspace : '' },
        launchArgs: ['--no-sandbox', '--disable-gpu', '--skip-welcome', '--skip-release-notes', ...(untrusted ? [join(scratch, 'workspace')] : [...((packageWorkspace || genericPackage || v2 || generics) ? [workspace] : []), '--disable-workspace-trust']), '--user-data-dir', join(scratch, 'profile'), '--extensions-dir', join(scratch, 'extensions'), ...(process.env.SOVRA_VSCODE_HEADLESS === '1' ? ['--ozone-platform=headless'] : [])],
    };
    if (process.env.SOVRA_VSCODE_EXECUTABLE) options.vscodeExecutablePath = process.env.SOVRA_VSCODE_EXECUTABLE;
    if (process.env.SOVRA_TEST_INSTALLED_VSIX) {
        if (process.platform !== 'linux' || !(untrusted || packageWorkspace)) {
            throw new Error('Installed VSIX qualification requires Linux and the package or restricted fixture');
        }
        const prefix = join(scratch, 'installed Sovra');
        const tools = join(prefix, 'developer-tools');
        await buildDeveloperTools(tools, resolve(process.env.SOVRA_TEST_INSTALLED_VSIX));
        const manifest = JSON.parse(await readFile(join(tools, 'manifest.json'), 'utf8'));
        await mkdir(join(prefix, 'bin'));
        const compiler = join(prefix, 'bin/svr');
        await copyFile(options.extensionTestsEnv.SOVRA_TEST_COMPILER, compiler);
        options.extensionTestsEnv.SOVRA_TEST_COMPILER = compiler;

        const executable = options.vscodeExecutablePath || await downloadAndUnzipVSCode(options);
        options.vscodeExecutablePath = executable;
        const extensions = join(scratch, 'extensions');
        const archive = join(tools, manifest.vsix.file);
        const digest = createHash('sha256').update(await readFile(archive)).digest('hex');
        assert.equal(digest, manifest.vsix.sha256);
        execFileSync(resolveCliPathFromVSCodeExecutablePath(executable), [
            '--user-data-dir', join(scratch, 'profile'), '--extensions-dir', extensions,
            '--install-extension', archive,
        ], { cwd: scratch, timeout: 60000, stdio: 'inherit' });

        // VS Code runs extension tests in development mode. Only the test driver
        // occupies that slot. The Sovra extension must resolve from the installed directory.
        const driver = join(scratch, 'test-driver');
        await mkdir(driver);
        await writeFile(join(driver, 'package.json'), JSON.stringify({
            name: 'installed-toolchain-test', publisher: 'sovra-tests',
            version: '0.0.1', engines: { vscode: '^1.90.0' },
        }));
        options.extensionDevelopmentPath = driver;
        options.extensionTestsEnv.SOVRA_TEST_EXTENSIONS = extensions;
        options.extensionTestsEnv.SOVRA_TEST_VSIX_SHA256 = digest;
        options.extensionTestsEnv.SOVRA_TEST_HOST_REPORT = join(scratch, 'host-result.json');
        options.extensionTestsEnv.SOVRA_TEST_HOST_FIXTURE = options.extensionTestsPath;
        options.extensionTestsPath = resolve('scripts/fixtures/vscode-installed-tests.cjs');
    }
    if (untrusted) {
        // runTests adds --disable-workspace-trust. Direct launch verifies actual restricted mode.
        const executable = options.vscodeExecutablePath || await downloadAndUnzipVSCode({ version: options.version, cachePath: options.cachePath });
        const code = await new Promise((accept, reject) => {
            const child = spawn(executable, [...options.launchArgs, `--extensionDevelopmentPath=${options.extensionDevelopmentPath}`, `--extensionTestsPath=${options.extensionTestsPath}`, '--disable-updates'], { stdio: 'inherit', env: { ...process.env, ...options.extensionTestsEnv } });
            child.on('error', reject); child.on('close', accept);
        });
        if (code !== 0) throw new Error(`Restricted VS Code host failed: ${code}`);
    } else await runTests(options);
    if (process.env.SOVRA_TEST_INSTALLED_VSIX) {
        const report = options.extensionTestsEnv.SOVRA_TEST_HOST_REPORT;
        const mode = untrusted ? 'restricted' : 'trusted';
        const evidence = JSON.parse(await readFile(report, 'utf8'));
        assert.equal(evidence.mode, mode);
        assert.equal(evidence.sha256, options.extensionTestsEnv.SOVRA_TEST_VSIX_SHA256);
        await copyFile(report, join(artifacts, 'installed-' + mode + '.json'));
    }
} finally { await rm(scratch, { recursive: true, force: true }); }
