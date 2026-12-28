import importlib.util
from pathlib import Path
import socket
import ssl
import unittest
from unittest.mock import Mock

spec = importlib.util.spec_from_file_location(
    'peer_io', Path(__file__).resolve().parents[2] / 'tests/fixtures/tls-client/peer_io.py')
peer_io = importlib.util.module_from_spec(spec)
spec.loader.exec_module(peer_io)


class ApplicationClose(unittest.TestCase):
    def test_normal_eof_drains_all_pending_bytes(self):
        raw = Mock()
        raw.recv.side_effect = [b'pending', b'more', b'']
        peer_io.wait_for_application_close(raw)
        self.assertEqual(raw.recv.call_count, 3)

    def test_reset_is_not_accepted_by_default(self):
        raw = Mock()
        raw.recv.side_effect = ConnectionResetError('reset')
        with self.assertRaises(ConnectionResetError):
            peer_io.wait_for_application_close(raw)

    def test_explicit_cancellation_accepts_reset_after_pending_bytes(self):
        raw = Mock()
        raw.recv.side_effect = [b'pending', ConnectionResetError('cancelled')]
        peer_io.wait_for_application_close(raw, allow_reset=True)
        self.assertEqual(raw.recv.call_count, 2)

    def test_cancellation_does_not_hide_timeout_tls_or_other_io_errors(self):
        for error in [socket.timeout('timeout'), ssl.SSLError('TLS failure'),
                      BrokenPipeError('broken pipe'), OSError('other failure')]:
            with self.subTest(error=error):
                raw = Mock()
                raw.recv.side_effect = error
                with self.assertRaises(type(error)):
                    peer_io.wait_for_application_close(raw, allow_reset=True)
