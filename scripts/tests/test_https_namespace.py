import importlib.util
from pathlib import Path
import unittest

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
