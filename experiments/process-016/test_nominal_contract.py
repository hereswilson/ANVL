"""Design probes only: these do not qualify the ANVL runtime or its encoder."""
import unittest
from nominal_contract_model import admit, reachable


class ContractTests(unittest.TestCase):
    def test_generic_witness_distinguishes_identical_payloads(self):
        first = ("Marker", ("u8",))
        second = ("Marker", ("bool",))
        payload = ()  # T has no stored occurrence.
        self.assertEqual(payload, ())
        self.assertEqual(admit(first, first, payload, "ctx", "ctx", 1, 1), "accepted")
        self.assertEqual(admit(second, first, payload, "ctx", "ctx", 1, 1), "type_mismatch")
        self.assertEqual(admit(first, first, payload, "old", "ctx", 1, 1), "context_mismatch")

    def test_budget_and_error_precedence(self):
        ty = ("Marker", ("u8",))
        for budget in (0, 1, 2):
            self.assertEqual(admit(ty, ty, (), "ctx", "ctx", budget, 2),
                             "accepted" if budget == 2 else "limit")
        self.assertEqual(admit(ty, ty, (), "old", "ctx", 0, 2), "context_mismatch")
        self.assertEqual(admit("wrong", ty, (), "ctx", "ctx", 0, 2), "limit")
        self.assertEqual(admit("wrong", ty, (), "ctx", "ctx", 2, 2), "type_mismatch")

    def test_direct_edges_preserve_reachability(self):
        for bits in range(1 << 9):  # Every directed graph on three vertices, loops included.
            edges = {i: {j for j in range(3) if bits & (1 << (3*i+j))} for i in range(3)}
            # Independent matrix closure oracle, not the worklist under test.
            matrix = [[j in edges[i] for j in range(3)] for i in range(3)]
            for k in range(3):
                for i in range(3):
                    for j in range(3):
                        matrix[i][j] = matrix[i][j] or (matrix[i][k] and matrix[k][j])
            closure = {i: {j for j in range(3) if matrix[i][j]} for i in range(3)}
            for i in range(3):
                self.assertEqual(reachable(edges, i), closure[i])
                self.assertEqual(reachable(edges, i), reachable(closure, i))
        chain = {i: {i+1} if i < 63 else set() for i in range(64)}
        self.assertEqual(sum(map(len, chain.values())), 63)
        self.assertEqual(sum(len(reachable(chain, i)) for i in chain), 2016)


if __name__ == "__main__":
    unittest.main()
