"""Opt-in Linux non-loopback local-interface HTTPS evidence; not remote deployment."""
import argparse
import datetime
import importlib.util
import hashlib
import platform
import os
import pwd
import re
import ipaddress
import json
from pathlib import Path
import selectors
import shutil
import socket
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
FLAGS = ['--experimental-generics', '--experimental-data']


def local_address(text):
    address = ipaddress.IPv4Address(text)
    if str(address) != text or address.is_loopback or address.is_unspecified or address.is_multicast:
        raise ValueError('require a canonical non-loopback IPv4 interface address')
    if address.is_link_local or int(address) >= int(ipaddress.IPv4Address('240.0.0.0')) or address.packed[0] == 0:
        raise ValueError('address outside approved TLS policy')
    return text


def validate_client_route(server_namespace, client_namespace, address, routes):
    if server_namespace == client_namespace:
        raise ValueError('client and peer must use different network namespaces')
    if len(routes) != 1:
        raise ValueError('require one explicit client route')
    route = routes[0]
    if (route.get('type', 'unicast') != 'unicast' or not route.get('dev')
            or route['dev'] == 'lo' or route.get('prefsrc') == address):
        raise ValueError('client route must leave its namespace through a non-local link')


def client_context(name, address):
    if not re.fullmatch(r'[A-Za-z0-9_-]{1,64}', name):
        raise ValueError('invalid client namespace name')
    if os.getuid() == 0:
        raise ValueError('run the acceptance runner as an unprivileged user')
    user = pwd.getpwuid(os.getuid()).pw_name
    prefix = ['sudo', '-n', 'ip', 'netns', 'exec', name, 'runuser', '-u', user, '--']
    client_namespace = subprocess.check_output(prefix + ['readlink', '/proc/self/ns/net'], text=True, timeout=10).strip()
    routes = json.loads(subprocess.check_output(prefix + ['ip', '-j', '-4', 'route', 'get', address], text=True, timeout=10))
    server_namespace = os.readlink('/proc/self/ns/net')
    validate_client_route(server_namespace, client_namespace, address, routes)
    return prefix, dict(server_namespace=server_namespace, client_namespace=client_namespace, client_routes=routes)


def prepare_native(compiler, directory, output, name, expected):
    """Build once; retain only the executable and external trust at launch."""
    project = directory / ('native-source-' + name)
    distribution = directory / ('native-distribution-' + name)
    project.mkdir()
    distribution.mkdir()
    (project / 'sovra.toml').write_text('[project]\nname="https-native"\nentry="main.svr"\n')
    (project / 'main.svr').write_text('''fn fetch()->std::Result<String,std::Error>{
 let request=std::json_parse("{\\"version\\":4,\\"op\\":\\"https.get\\",\\"endpoint\\":\\"api\\",\\"target\\":\\"/status?x=1\\"}")?;
 let response=std::host_call(request)?;
 return std::json_stringify(response);
}
fn main(){
 let result=fetch();
 let mut actual="";
 match result {
  std::Result::Ok(value)=>{actual=value;},
  std::Result::Err(error)=>{actual="error:"+error.code;}
 }
 if (actual!=EXPECTED) {let failed=1/0;}
}
'''.replace("EXPECTED", json.dumps(expected)))
    executable = distribution / 'https-client'
    environment = dict(os.environ, CARGO_NET_OFFLINE='true', CARGO_BUILD_JOBS='1')
    # sudo/runuser may reset PATH; rustup's normal per-user installation is explicit.
    environment['PATH'] = str(Path(pwd.getpwuid(os.getuid()).pw_dir) / '.cargo/bin') + os.pathsep + environment.get('PATH', '')
    with (output / ('native-' + name + '-build.log')).open('w') as log:
        built = subprocess.run([str(compiler), 'build', *FLAGS, '--emit', 'exe',
                                '--output', str(executable), str(project)],
                               stdout=log, stderr=subprocess.STDOUT, env=environment, timeout=900)
    if built.returncode:
        raise RuntimeError('native build failed: ' + name + '; see build log')
    shutil.copyfile(ROOT / 'tests/fixtures/tls-client/root.der', distribution / 'root.der')
    shutil.rmtree(project)
    return executable


def run_native_case(executable, prefix, policy, name, output):
    policy_path = executable.parent / 'policy.json'
    policy_path.write_text(json.dumps(policy))
    # Clear the application environment after namespace entry and privilege drop.
    command = prefix + ['/usr/bin/env', '-i', 'PATH=/nonexistent', str(executable),
                        '--host-policy', str(policy_path)]
    completed = subprocess.run(command, cwd=executable.parent, capture_output=True,
                               text=True, timeout=15)
    (output / (name + '.log')).write_text(completed.stdout + completed.stderr)
    result = dict(name=name, exit_code=completed.returncode,
                  output_matches=not completed.stdout and not completed.stderr)
    if completed.returncode or not result['output_matches']:
        raise RuntimeError(name + ' failed; see retained log')
    return result



def assert_no_connections(listener):
    listener.setblocking(False)
    try:
        accepted, _ = listener.accept()
    except BlockingIOError:
        return
    accepted.close()
    raise RuntimeError('isolation violation: neighboring listener received a connection')


def probe_neighbor(prefix, listener):
    address, port = listener.getsockname()
    subprocess.run(prefix + [sys.executable, '-c',
        'import socket,sys; socket.create_connection((sys.argv[1],int(sys.argv[2])),timeout=3).close()',
        address, str(port)], check=True, capture_output=True, text=True, timeout=10)
    listener.settimeout(3)
    accepted, _ = listener.accept()
    accepted.close()
    assert_no_connections(listener)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--address', required=True, type=local_address)
    parser.add_argument('--compiler', type=Path, default=ROOT / 'target/debug/svr')
    parser.add_argument('--client-netns', help='opt-in distinct client namespace; requires passwordless sudo for ip netns exec')
    parser.add_argument('--native', action='store_true', help='also build and execute standalone HTTPS cases')
    parser.add_argument('--isolation', action='store_true', help='verify no fallback to a watched neighboring port')
    parser.add_argument('--neighbor-address', type=local_address, help='with --isolation, also verify a distinct assigned peer address')
    args = parser.parse_args()
    if args.neighbor_address and (not args.isolation or args.neighbor_address == args.address):
        parser.error('--neighbor-address requires --isolation and a different address')
    compiler = args.compiler.resolve()
    addresses = json.loads(subprocess.check_output(['ip', '-j', '-4', 'address', 'show'], text=True))
    interfaces = [entry['ifname'] for entry in addresses
                  if 'LOOPBACK' not in entry.get('flags', [])
                  and any(item.get('local') == args.address for item in entry.get('addr_info', []))]
    if not interfaces:
        raise ValueError('address must belong to a local non-loopback interface')
    if args.neighbor_address and not any(
            'LOOPBACK' not in entry.get('flags', []) and any(
                item.get('local') == args.neighbor_address for item in entry.get('addr_info', []))
            for entry in addresses):
        raise ValueError('neighbor address must belong to a local non-loopback interface')
    prefix, topology = client_context(args.client_netns, args.address) if args.client_netns else ([], {})
    if args.neighbor_address and args.client_netns:
        _, topology['neighbor'] = client_context(args.client_netns, args.neighbor_address)
    spec = importlib.util.spec_from_file_location('qualify_g14', ROOT / 'scripts/qualify-g14.py')
    qualifier = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(qualifier)
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')
    output = ROOT / 'target/checked-evidence/https-local-interface' / stamp
    output.mkdir(parents=True, exist_ok=False)
    scope = 'Linux separate network namespaces over a private link; CLI only' if args.client_netns else 'Linux same-host non-loopback interface; not cross-machine'
    if args.native:
        scope = scope.replace('CLI only', 'CLI and native') + '; native source removed, environment cleared'
    report = dict(success=False, scope=scope, topology=topology,
                  address=args.address, interfaces=interfaces, source_sha256=qualifier.fingerprint(),
                  started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  compiler_sha256=hashlib.sha256(compiler.read_bytes()).hexdigest(),
                  python_version=platform.python_version(), platform=platform.platform(),
                  cases=[], routes=json.loads(subprocess.check_output(
                      ['ip', '-j', '-4', 'route', 'show', 'table', 'local'], text=True)))
    print(output, flush=True)
    try:
        with tempfile.TemporaryDirectory(prefix='svr-interface-https-') as directory:
            app = Path(directory)
            peer_cases = [
                ('http-fixed', 'fixture.test', '{"status":200,"headers":[["Content-Length","NA=="],["X-Binary","/w=="]],"body":"cG9uZw=="}'),
                ('reject', 'wrong.test', 'error:tls'),
                ('http-truncate', 'fixture.test', 'error:io'),
            ]
            executables = {}
            if args.native:
                for mode, _, expected in peer_cases + [('missing-grant', '', 'error:authority')]:
                    executables[mode] = prepare_native(compiler, app, output, mode, expected)
                report['native'] = dict(
                    executables={name: hashlib.sha256(exe.read_bytes()).hexdigest()
                                 for name, exe in executables.items()},
                    source_removed=not any(app.glob('native-source-*')),
                    environment='empty except PATH=/nonexistent')
            (app / 'sovra.toml').write_text('[project]\nname="https-interface"\nentry="main.svr"\n')
            policy_path = app / 'policy.json'

            def run_case(name, request, policy, expected):
                policy_path.write_text(json.dumps(policy))
                # JSON encoding produces valid Sovra string literals for these ASCII requests.
                source = '''fn fetch()->std::Result<String,std::Error>{
 let request=std::json_parse(REQUEST)?;
 let response=std::host_call(request)?;
 return std::json_stringify(response);
}
fn main(){
 let result=fetch();
 let mut actual="";
 match result {
  std::Result::Ok(value)=>{actual=value;},
  std::Result::Err(error)=>{actual="error:"+error.code;}
 }
 if (actual!=EXPECTED) {let failed=1/0;}
}
'''.replace('REQUEST', json.dumps(json.dumps(request))).replace('EXPECTED', json.dumps(expected))
                (app / 'main.svr').write_text(source)
                command = prefix + [str(compiler), 'run', *FLAGS, '--host-policy', str(policy_path), str(app)]
                completed = subprocess.run(command, capture_output=True, text=True, timeout=15)
                (output / (name + '.log')).write_text(completed.stdout + completed.stderr)
                report['cases'].append(dict(name=name, exit_code=completed.returncode))
                if completed.returncode:
                    raise RuntimeError(name + ' failed; see retained log')

            def policy(port, name='fixture.test'):
                return dict(version=4, remote_tls_clients=[dict(alias='api', address=args.address,
                    port=port, server_name=name, trust_file=str(ROOT / 'tests/fixtures/tls-client/root.der'),
                    connect_ms=250)])

            request = dict(version=4, op='https.get', endpoint='api', target='/status?x=1')
            for native in ([False, True] if executables else [False]):
                for mode, name, expected in peer_cases:
                    case_name = ('native-' if native else '') + mode
                    with (output / (case_name + '-peer.log')).open('w') as error_log:
                        child = subprocess.Popen(['python3', str(ROOT / 'tests/fixtures/tls-client/peer.py'),
                                                  mode, args.address], stdout=subprocess.PIPE,
                                                 stderr=error_log, text=True)
                        try:
                            with selectors.DefaultSelector() as selector:
                                selector.register(child.stdout, selectors.EVENT_READ)
                                if not selector.select(10):
                                    raise RuntimeError('peer startup timeout')
                                port = int(child.stdout.readline().strip())
                            if native:
                                executable = executables[mode]
                                grants = policy(port, name)
                                grants['remote_tls_clients'][0]['trust_file'] = str(executable.parent / 'root.der')
                                report['cases'].append(run_native_case(executable, prefix, grants, case_name, output))
                            else:
                                run_case(mode, request, policy(port, name), expected)
                            remainder, _ = child.communicate(timeout=10)
                            error_log.write(remainder)
                            if child.returncode:
                                raise RuntimeError('independent peer failed: ' + mode)
                        finally:
                            if child.poll() is None:
                                child.kill()
                            child.communicate(timeout=5)
            with socket.socket() as neighbor:
                neighbor.bind((args.address, 0))
                neighbor.listen()
                neighbor.setblocking(False)
                port = neighbor.getsockname()[1]
                run_case('missing-grant', request, dict(version=4), 'error:authority')
                if executables:
                    report['cases'].append(run_native_case(executables['missing-grant'], prefix,
                        dict(version=4), 'native-missing-grant', output))
                run_case('destination-override', dict(request, address=args.address, port=port),
                         policy(port), 'error:input')
                run_case('plaintext-not-inherited', dict(version=4, op='net.connect', port=port),
                         policy(port), 'error:authority')
                try:
                    accepted, _ = neighbor.accept()
                except BlockingIOError:
                    pass
                else:
                    accepted.close()
                    raise RuntimeError('refused requests opened a socket')
            if args.isolation:
                report['isolation'] = []
                for kind, neighbor_address in [('port', args.address)] + (
                        [('address', args.neighbor_address)] if args.neighbor_address else []):
                    # Bound but not listening: the granted tuple stays reserved and refuses TCP.
                    with socket.socket() as reserved, socket.socket() as watched:
                        reserved.bind((args.address, 0))
                        granted_port = reserved.getsockname()[1]
                        watched.bind((neighbor_address, granted_port if kind == 'address' else 0))
                        watched.listen()
                        observation = dict(kind=kind, granted=[args.address, granted_port],
                                           neighbor=list(watched.getsockname()), cases=[],
                                           probe_before=False, probe_after=False)
                        report['isolation'].append(observation)
                        probe_neighbor(prefix, watched)
                        observation['probe_before'] = True
                        for native in ([False, True] if executables else [False]):
                            for missing_alias in [False, True]:
                                case_name = ('native-' if native else '') + 'isolation-' + kind + (
                                    '-missing-alias' if missing_alias else '-no-fallback')
                                grants = policy(granted_port)
                                neighbor_grant = dict(grants['remote_tls_clients'][0], alias='neighbor',
                                                      address=neighbor_address, port=watched.getsockname()[1])
                                grants['remote_tls_clients'] = ([neighbor_grant] if missing_alias else
                                                               grants['remote_tls_clients'] + [neighbor_grant])
                                if native:
                                    executable = executables['missing-grant' if missing_alias else 'http-truncate']
                                    for grant in grants['remote_tls_clients']:
                                        grant['trust_file'] = str(executable.parent / 'root.der')
                                    report['cases'].append(run_native_case(executable, prefix, grants, case_name, output))
                                else:
                                    run_case(case_name, request, grants,
                                             'error:authority' if missing_alias else 'error:io')
                                assert_no_connections(watched)
                                observation['cases'].append(dict(name=case_name, unexpected_connections=0))
                        probe_neighbor(prefix, watched)
                        observation['probe_after'] = True
            report['source_sha256_end'] = qualifier.fingerprint()
            if report['source_sha256_end'] != report['source_sha256']:
                raise RuntimeError('source changed during acceptance')
            report['success'] = True
    except Exception as error:
        report['error'] = str(error)
        raise
    finally:
        report['finished_utc'] = datetime.datetime.now(datetime.timezone.utc).isoformat()
        (output / 'verification.json').write_text(json.dumps(report, indent=2) + '\n')
    print('PASS', len(report['cases']), 'HTTPS cases:', scope, '; full qualification not implied')


if __name__ == '__main__':
    main()
