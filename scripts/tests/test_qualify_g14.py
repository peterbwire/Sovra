"""Qualification must reject command failures, source drift and silent target skips."""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

SCRIPT = Path(__file__).resolve().parents[1] / 'qualify-g14.py'
SPEC = importlib.util.spec_from_file_location('qualify_g14', SCRIPT)
Q = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(Q)


class QualificationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        subprocess.run(['git', 'init', '-q', str(self.root)], check=True)
        (self.root / 'source.svr').write_text('original')
        (self.root / '.gitignore').write_text('evidence/\n')
        self.out = self.root / 'evidence' / 'run'

    def run_case(self, commands, timeout=10):
        report = Q.qualify(self.root, self.out, commands, dict(os.environ), timeout)
        self.assertEqual(report, json.loads((self.out / 'verification.json').read_text()))
        return report

    def test_success_retains_output_and_frozen_source(self):
        report = self.run_case([('probe', [sys.executable, '-c', 'print("evidence")'])])
        self.assertTrue(report['success'])
        self.assertEqual(report['source_sha256'], report['source_sha256_end'])
        self.assertIn('evidence', (self.out / 'probe.log').read_text())
        with self.assertRaises(FileExistsError):
            Q.qualify(self.root, self.out, [], dict(os.environ))

    def test_failure_stops_and_retains_exit_code(self):
        report = self.run_case([('bad', [sys.executable, '-c', 'raise SystemExit(7)']),
                                ('never', [sys.executable, '-c', 'print("unexpected")'])])
        self.assertFalse(report['success'])
        self.assertEqual(report['runs'][0]['exit_code'], 7)
        self.assertFalse((self.out / 'never.log').exists())

    def test_library_zero_exit_without_tests_cannot_qualify(self):
        report = self.run_case([
            ('http-library-test', [sys.executable, '-c', 'print("0 passed; 0 failed; 0 total")']),
            ('never', [sys.executable, '-c', 'print("unexpected")']),
        ])
        self.assertFalse(report['success'])
        self.assertFalse(report['runs'][0]['coverage_valid'])
        self.assertIn('HTTP library test evidence', report['failure'])
        self.assertFalse((self.out / 'never.log').exists())

    def test_response_package_zero_exit_without_tests_cannot_qualify(self):
        report = self.run_case([
            ('http-response-test', [sys.executable, '-c', 'print("0 passed; 0 failed; 0 total")']),
            ('never', [sys.executable, '-c', 'print("unexpected")']),
        ])
        self.assertFalse(report['success'])
        self.assertFalse(report['runs'][0]['coverage_valid'])
        self.assertFalse((self.out / 'never.log').exists())

    def test_routing_package_requires_positive_execution_evidence(self):
        report = self.run_case([
            ('http-routing-test', [sys.executable, '-c', 'print("0 passed; 0 failed; 0 total")']),
        ])
        self.assertFalse(report['success'])
        self.assertFalse(report['runs'][0]['coverage_valid'])

    def test_response_package_retains_named_execution_evidence(self):
        output = 'PASS test_response\n1 passed; 0 failed; 1 total'
        report = self.run_case([('http-response-test', [sys.executable, '-c', f'print({output!r})'])])
        self.assertTrue(report['success'])
        self.assertEqual(report['runs'][0]['library_tests']['tests'], ['test_response'])

    def test_library_evidence_retains_names_and_positive_counts(self):
        output = 'PASS test_empty\nPASS test_unicode\n2 passed; 0 failed; 2 total'
        report = self.run_case([('http-library-test', [sys.executable, '-c', f'print({output!r})'])])
        self.assertTrue(report['success'])
        record = report['runs'][0]
        self.assertTrue(record['coverage_valid'])
        self.assertEqual(record['library_tests'], dict(
            passed=2, failed=0, total=2, tests=['test_empty', 'test_unicode']))

    def test_library_parser_refuses_missing_duplicate_failed_and_inconsistent_evidence(self):
        valid = 'PASS test_one\n1 passed; 0 failed; 1 total'
        for output in ['', '1 passed; 0 failed; 1 total',
                       'PASS test_one', valid + '\n' + valid,
                       'PASS test_one\nPASS test_one\n2 passed; 0 failed; 2 total',
                       'PASS test_one\n1 passed; 1 failed; 2 total',
                       'PASS test_one\n2 passed; 0 failed; 2 total',
                       'PASS test_one\n1 passed; 0 failed; 2 total',
                       valid + '\nSKIP test_two', valid + '\nPASS test_two']:
            with self.subTest(output=output), self.assertRaises(ValueError):
                Q.library_results(output)

    def test_missing_command_is_retained(self):
        report = self.run_case([('missing', [str(self.root / 'not-a-command')])])
        self.assertFalse(report['success'])
        self.assertEqual(report['runs'][0]['exit_code'], 127)

    def test_source_edit_during_command_invalidates_success(self):
        report = self.run_case([('edit', [sys.executable, '-c', 'from pathlib import Path;Path("source.svr").write_text("changed")'])])
        self.assertFalse(report['success'])
        self.assertIn('source changed', report['failure'])

    def test_new_nonignored_inputs_change_fingerprint(self):
        original = Q.fingerprint(self.root)
        (self.root / 'new.svr').write_text('new input')
        self.assertNotEqual(original, Q.fingerprint(self.root))

    def test_linked_source_is_refused_with_a_persistent_report(self):
        outside = self.root.parent / (self.root.name + '-outside')
        outside.write_text('external source')
        self.addCleanup(outside.unlink)
        (self.root / 'linked.svr').symlink_to(outside)
        report = self.run_case([('never', [sys.executable, '-c', 'print("unexpected")'])])
        self.assertFalse(report['success'])
        self.assertEqual(report['runs'], [])
        self.assertIn('source capture failed', report['failure'])

    def test_missing_tracked_source_is_refused_before_commands(self):
        subprocess.run(['git', 'add', 'source.svr'], cwd=self.root, check=True)
        (self.root / 'source.svr').unlink()
        report = self.run_case([('never', [sys.executable, '-c', 'print("unexpected")'])])
        self.assertFalse(report['success'])
        self.assertEqual(report['runs'], [])

    def test_parent_directory_links_are_refused(self):
        (self.root / 'actual').mkdir()
        (self.root / 'actual/input.svr').write_text('input')
        (self.root / 'parent').mkdir()
        (self.root / 'parent/input.svr').write_text('input')
        subprocess.run(['git', 'add', 'parent/input.svr'], cwd=self.root, check=True)
        (self.root / 'parent/input.svr').unlink()
        (self.root / 'parent').rmdir()
        (self.root / 'parent').symlink_to(self.root / 'actual', target_is_directory=True)
        report = self.run_case([])
        self.assertFalse(report['success'])
        self.assertIn('source capture failed', report['failure'])

    def test_fifo_input_refuses_without_opening_or_waiting_for_a_writer(self):
        subprocess.run(['git', 'add', 'source.svr'], cwd=self.root, check=True)
        (self.root / 'source.svr').unlink()
        os.mkfifo(self.root / 'source.svr')
        report = self.run_case([])
        self.assertFalse(report['success'])
        self.assertEqual(report['runs'], [])

    def test_directory_substitution_refuses_before_commands(self):
        subprocess.run(['git', 'add', 'source.svr'], cwd=self.root, check=True)
        (self.root / 'source.svr').unlink()
        (self.root / 'source.svr').mkdir()
        report = self.run_case([])
        self.assertFalse(report['success'])

    def test_absent_git_checkout_retains_initial_failure_report(self):
        plain = self.root / 'not-a-checkout'
        plain.mkdir()
        # Block Git discovery in the containing checkout using a separate empty Git dir.
        with mock.patch.dict(os.environ, {'GIT_DIR': str(plain / 'missing-git')}):
            report = self.run_case([])
        self.assertFalse(report['success'])
        self.assertIsNone(report['source_sha256'])

    def test_source_deletion_during_stage_retains_completed_command(self):
        report = self.run_case([('delete', [sys.executable, '-c', 'from pathlib import Path;Path("source.svr").unlink()'])])
        self.assertFalse(report['success'])
        self.assertEqual(report['runs'][0]['exit_code'], 0)

    def test_file_growth_during_capture_invalidates_snapshot(self):
        actual_stat = Q.os.fstat
        wanted = (self.root / 'source.svr').stat().st_ino
        mutated = False
        def change_after_stat(fd):
            nonlocal mutated
            info = actual_stat(fd)
            if info.st_ino == wanted and not mutated:
                mutated = True
                (self.root / 'source.svr').write_text('grown during capture')
            return info
        with mock.patch.object(Q.os, 'fstat', side_effect=change_after_stat):
            with self.assertRaises(Q.SourceInputError):
                Q.fingerprint(self.root)
        self.assertTrue(mutated)

    def test_same_content_identity_replacement_refuses(self):
        actual_open = Q._open_source
        opened = 0
        def replace_before_recheck(fd, name):
            nonlocal opened
            if name == b'source.svr':
                opened += 1
                if opened == 2:
                    replacement = self.root / 'replacement'
                    replacement.write_text('original')
                    replacement.replace(self.root / 'source.svr')
            return actual_open(fd, name)
        with mock.patch.object(Q, '_open_source', side_effect=replace_before_recheck):
            with self.assertRaises(Q.SourceInputError):
                Q.fingerprint(self.root)
        self.assertEqual(opened, 2)

    def test_manifest_file_count_and_byte_limits_are_enforced(self):
        for setting in ['MAX_SOURCE_MANIFEST_BYTES', 'MAX_SOURCE_FILES', 'MAX_SOURCE_FILE_BYTES', 'MAX_SOURCE_BYTES']:
            with self.subTest(setting=setting), mock.patch.object(Q, setting, 1):
                with self.assertRaises(Q.SourceInputError):
                    Q.fingerprint(self.root)

    def test_rust_timeout_override_is_recorded_and_does_not_change_other_stages(self):
        def execute(command, log, cwd, env, timeout):
            log.write_text('')
            return dict(command=command, exit_code=124 if command == ['rust'] else 0,
                        error='timeout' if command == ['rust'] else None, seconds=0)
        with mock.patch.object(Q, 'execute', side_effect=execute) as runner:
            report = Q.qualify(self.root, self.out, [('probe', ['probe']), ('rust', ['rust'])],
                               dict(os.environ), stage_timeouts={'rust': 7200})
        self.assertEqual([call.args[-1] for call in runner.call_args_list], [1200, 7200])
        self.assertEqual([row['timeout_seconds'] for row in report['runs']], [1200, 7200])
        self.assertFalse(report['success'])
        self.assertEqual(report['runs'][-1]['exit_code'], 124)

    def test_rust_timeout_cli_setting_is_finite_and_bounded(self):
        import argparse
        for value in ['1', '1200', '7200', '14400']:
            self.assertEqual(Q.rust_timeout(value), int(value))
        for value in ['0', '-1', '14401', '1.5', 'nan', 'inf', '']:
            with self.subTest(value=value), self.assertRaises(argparse.ArgumentTypeError):
                Q.rust_timeout(value)

    def test_timeout_retains_failure(self):
        report = self.run_case([('timeout', [sys.executable, '-c', 'import time;time.sleep(2)'])], timeout=.05)
        self.assertFalse(report['success'])
        self.assertEqual(report['runs'][0]['exit_code'], 124)
        self.assertEqual(report['runs'][0]['error'], 'timeout')

    def test_rust_target_coverage_rejects_empty_skipped_or_missing(self):
        rows = {name: dict(passed=1, failed=0, ignored=0, filtered=0) for name in ['lib', *Q.TARGETS]}
        self.assertTrue(Q.validate_rust(rows))
        for key in ['passed', 'ignored', 'filtered', 'failed']:
            changed = {name: dict(row) for name, row in rows.items()}
            changed['http_server_v4'][key] = 0 if key == 'passed' else 1
            self.assertFalse(Q.validate_rust(changed))
        del rows['http_server_v4']
        self.assertFalse(Q.validate_rust(rows))

    def test_rust_parser_counts_targets_including_failures_and_rejects_duplicates(self):
        text = 'Running unittests src/lib.rs (target/test)\ntest result: ok. 600 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\nRunning tests/http_server_v4.rs (target/test)\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n'
        parsed = Q.rust_results(text)
        self.assertEqual(parsed['lib']['passed'], 600)
        self.assertEqual(parsed['http_server_v4']['failed'], 1)
        with self.assertRaises(ValueError):
            Q.rust_results(text + text)
        report = self.run_case([('rust', [sys.executable, '-c', 'print("test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out")'])])
        self.assertFalse(report['success'])


if __name__ == '__main__':
    unittest.main()
