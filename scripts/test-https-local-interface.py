"""Opt-in Linux non-loopback local-interface HTTPS evidence; not remote deployment."""
import argparse
import datetime
import importlib.util
import hashlib
import platform
import ipaddress
import json
from pathlib import Path
import selectors
import socket
import subprocess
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--address', required=True, type=local_address)
    parser.add_argument('--compiler', type=Path, default=ROOT / 'target/debug/svr')
    args = parser.parse_args()
    compiler = args.compiler.resolve()
    addresses = json.loads(subprocess.check_output(['ip', '-j', '-4', 'address', 'show'], text=True))
    interfaces = [entry['ifname'] for entry in addresses
                  if 'LOOPBACK' not in entry.get('flags', [])
                  and any(item.get('local') == args.address for item in entry.get('addr_info', []))]
    if not interfaces:
        raise ValueError('address must belong to a local non-loopback interface')
    spec = importlib.util.spec_from_file_location('qualify_g14', ROOT / 'scripts/qualify-g14.py')
    qualifier = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(qualifier)
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')
    output = ROOT / 'target/checked-evidence/https-local-interface' / stamp
    output.mkdir(parents=True, exist_ok=False)
    report = dict(success=False, scope='Linux same-host non-loopback interface; not cross-machine',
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
                command = [str(compiler), 'run', *FLAGS, '--host-policy', str(policy_path), str(app)]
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
            for mode, name, expected in [
                ('http-fixed', 'fixture.test', '{"status":200,"headers":[["Content-Length","NA=="],["X-Binary","/w=="]],"body":"cG9uZw=="}'),
                ('reject', 'wrong.test', 'error:tls'),
                ('http-truncate', 'fixture.test', 'error:io'),
            ]:
                with (output / (mode + '-peer.log')).open('w') as error_log:
                    child = subprocess.Popen(['python3', str(ROOT / 'tests/fixtures/tls-client/peer.py'),
                                              mode, args.address], stdout=subprocess.PIPE,
                                             stderr=error_log, text=True)
                    try:
                        with selectors.DefaultSelector() as selector:
                            selector.register(child.stdout, selectors.EVENT_READ)
                            if not selector.select(10):
                                raise RuntimeError('peer startup timeout')
                            port = int(child.stdout.readline().strip())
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
    print('PASS six local-interface CLI cases; cross-machine/native/full qualification not implied')


if __name__ == '__main__':
    main()
