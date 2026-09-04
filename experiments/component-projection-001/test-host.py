"""Fail-first host policy tests, independent of any engine or guest transcript."""
import unittest

from trace_host import CAPABILITY, HostFailure, TraceHost


class HostPolicy(unittest.TestCase):
    def test_grant_is_independent_exact_and_required_before_invocation(self):
        for grants in [[], ['wasi:filesystem'], [CAPABILITY + '#echo']]:
            with self.assertRaises(HostFailure):
                TraceHost(grants).begin()

    def test_order_value_and_invocation_reset(self):
        host = TraceHost([CAPABILITY])
        host.begin()
        for value in [42, 1, 255]:
            self.assertEqual(host.echo(value), value)
        host.finish()
        self.assertEqual([event['ordinal'] for event in host.events()], [0, 1, 2])
        self.assertEqual([event['response']['value'] for event in host.events()], [42, 1, 255])
        self.assertEqual([event['arguments'][0]['value'] for event in host.events()], [42, 1, 255])
        host.begin()
        self.assertEqual(host.events(), [])
        host.finish()

    def test_request_boundary_preserves_prior_effects(self):
        host = TraceHost([CAPABILITY])
        host.begin()
        for value in range(128):
            host.echo(value)
        with self.assertRaisesRegex(HostFailure, 'requests'):
            host.echo(128)
        host.finish()
        self.assertEqual(len(host.events()), 128)

    def test_logical_trace_boundary_is_checked_before_append(self):
        host = TraceHost([CAPABILITY], trace_bytes=TraceHost.RECORD_BYTES)
        host.begin()
        host.echo(7)
        with self.assertRaisesRegex(HostFailure, 'trace'):
            host.echo(8)
        host.finish()
        self.assertEqual(len(host.events()), 1)

    def test_revocation_cancellation_and_deadline_preserve_prefix(self):
        for action in ['revoke', 'cancel', 'expire']:
            host = TraceHost([CAPABILITY])
            host.begin()
            host.echo(42)
            if action == 'expire':
                host.deadline = 0
            else:
                getattr(host, action)()
            with self.assertRaises(HostFailure):
                host.echo(43)
            host.finish()
            self.assertEqual(len(host.events()), 1)
            if action != 'expire':
                with self.assertRaises(HostFailure):
                    host.begin()

    def test_no_reentry_or_invalid_value_coercion(self):
        host = TraceHost([CAPABILITY])
        with self.assertRaises(HostFailure):
            host.echo(1)
        host.begin()
        with self.assertRaises(HostFailure):
            host.begin()
        for value in [-1, 256, True, 1.5, '1', None]:
            with self.assertRaises(HostFailure):
                host.echo(value)
        self.assertEqual(host.events(), [])
        host.finish()

    def test_limits_cannot_expand_approved_budget(self):
        for options in [{'requests': 129}, {'trace_bytes': 16385}, {'requests': -1}, {'trace_bytes': -1}]:
            with self.assertRaises(HostFailure):
                TraceHost([CAPABILITY], **options)


if __name__ == '__main__':
    unittest.main()
