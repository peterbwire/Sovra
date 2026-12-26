import importlib.util
from pathlib import Path
import unittest
import tempfile
import subprocess
import socket
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('acceptance', Path(__file__).resolve().parents[1] / 'test-https-local-interface.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class TopologyAdmission(unittest.TestCase):
    def test_distinct_link_route(self):
        module.validate_client_route('net:[1]', 'net:[2]', '192.0.2.2',
                                     [dict(dev='veth0', prefsrc='192.0.2.1')])

    def test_same_namespace_refuses(self):
        with self.assertRaises(ValueError):
            module.validate_client_route('net:[1]', 'net:[1]', '192.0.2.2', [dict(dev='veth0')])

    def test_local_missing_ambiguous_and_unreachable_routes_refuse(self):
        for routes in [[], [{}, {}], [{}], [dict(dev='lo')],
                       [dict(dev='eth0', type='local')], [dict(dev='eth0', type='unreachable')],
                       [dict(dev='eth0', prefsrc='192.0.2.2')]]:
            with self.subTest(routes=routes), self.assertRaises(ValueError):
                module.validate_client_route('net:[1]', 'net:[2]', '192.0.2.2', routes)

    def test_namespace_name_refuses_before_privileged_command(self):
        for name in ['', '../x', 'a b', 'a;id', 'a'*65]:
            with self.subTest(name=name), self.assertRaises(ValueError):
                module.client_context(name, '192.0.2.2')


class NativeEvidence(unittest.TestCase):
    def test_output_and_status_are_both_required(self):
        for status, stdout, stderr in [(1, '', ''), (0, 'unexpected\n', ''), (0, '', 'warning')]:
            with self.subTest(status=status, stdout=stdout, stderr=stderr):
                with tempfile.TemporaryDirectory() as directory:
                    root = Path(directory)
                    completed = subprocess.CompletedProcess([], status, stdout, stderr)
                    with patch.object(module.subprocess, 'run', return_value=completed):
                        with self.assertRaises(RuntimeError):
                            module.run_native_case(root / 'client', [], {}, 'reject', root)
                    self.assertEqual((root / 'reject.log').read_text(), stdout + stderr)

    def test_environment_is_cleared_after_namespace_entry(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            completed = subprocess.CompletedProcess([], 0, '', '')
            with patch.object(module.subprocess, 'run', return_value=completed) as run:
                result = module.run_native_case(root / 'client', ['namespace-entry'], {},
                                                'denied', root)
            self.assertTrue(result['output_matches'])
            self.assertEqual(run.call_args.args[0], ['namespace-entry', '/usr/bin/env', '-i',
                'PATH=/nonexistent', str(root / 'client'), '--host-policy', str(root / 'policy.json')])
            self.assertEqual(run.call_args.kwargs['cwd'], root)

    def test_build_failure_cannot_reach_launch(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with patch.object(module.subprocess, 'run', return_value=subprocess.CompletedProcess([], 1)):
                with self.assertRaisesRegex(RuntimeError, 'native build failed'):
                    module.prepare_native(Path('/compiler'), root, root, 'reject', 'error:tls')
            self.assertTrue((root / 'native-source-reject/main.svr').exists())


class NeighborObservation(unittest.TestCase):
    def test_neighbor_option_requires_distinct_address_and_isolation(self):
        for args in [
                ['--address', '192.0.2.2', '--neighbor-address', '192.0.2.3'],
                ['--address', '192.0.2.2', '--isolation', '--neighbor-address', '192.0.2.2']]:
            with self.subTest(args=args), patch.object(module.sys, 'argv', ['runner'] + args):
                with patch.object(module.subprocess, 'check_output') as query:
                    with patch.object(module.sys, 'stderr'), self.assertRaises(SystemExit) as error:
                        module.main()
                    self.assertEqual(error.exception.code, 2)
                    query.assert_not_called()

    def test_quiet_listener_passes(self):
        with socket.socket() as listener:
            listener.bind(('127.0.0.1', 0))
            listener.listen()
            module.assert_no_connections(listener)

    def test_actual_unexpected_connection_fails(self):
        with socket.socket() as listener:
            listener.bind(('127.0.0.1', 0))
            listener.listen()
            with socket.create_connection(listener.getsockname(), timeout=3):
                with self.assertRaisesRegex(RuntimeError, 'isolation violation'):
                    module.assert_no_connections(listener)

    def test_reachability_probe_is_consumed(self):
        with socket.socket() as listener:
            listener.bind(('127.0.0.1', 0))
            listener.listen()
            module.probe_neighbor([], listener)
            module.assert_no_connections(listener)
            module.probe_neighbor([], listener)

    def test_failed_probe_is_not_a_pass(self):
        with socket.socket() as listener:
            listener.bind(('127.0.0.1', 0))
            listener.listen()
            with patch.object(module.subprocess, 'run', side_effect=subprocess.CalledProcessError(1, [])):
                with self.assertRaises(subprocess.CalledProcessError):
                    module.probe_neighbor([], listener)
