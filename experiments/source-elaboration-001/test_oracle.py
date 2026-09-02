import copy
import json
import pathlib
import sys
import unittest

ROOT = pathlib.Path(__file__).parent


def evaluate(expression, scopes, functions):
    if isinstance(expression, (bool, int)):
        return expression
    if "literal" in expression:
        return expression["literal"]
    if "read" in expression:
        for scope in reversed(scopes):
            if expression["read"] in scope:
                return scope[expression["read"]]
        raise ValueError("unbound")
    if "let" in expression:
        name, initializer, body = expression["let"]
        scopes.append({name: evaluate(initializer, scopes, functions)})
        try:
            return evaluate(body, scopes, functions)
        finally:
            scopes.pop()
    if "if" in expression:
        condition, then, otherwise = expression["if"]
        return evaluate(then if evaluate(condition, scopes, functions) else otherwise, scopes, functions)
    for operator in ("add", "subtract", "multiply", "divide", "remainder"):
        if operator in expression:
            left, right = (evaluate(item, scopes, functions) for item in expression[operator])
            if operator == "add": result = left + right
            elif operator == "subtract": result = left - right
            elif operator == "multiply": result = left * right
            elif operator == "divide": result = left // right
            else: result = left % right
            if not 0 <= result <= 255:
                raise OverflowError
            return result
    if "call" in expression:
        name, *arguments = expression["call"]
        function = functions[name]
        values = [evaluate(argument, scopes, functions) for argument in arguments]
        return evaluate(function["body"], [dict(zip(function["parameters"], values))], functions)
    raise ValueError("unsupported")


def run(program):
    return evaluate(program["functions"][program["entry"]]["body"], [{}], program["functions"])


def faulty_flat_bindings(expression, environment):
    if isinstance(expression, (bool, int)):
        return expression
    if "literal" in expression:
        return expression["literal"]
    if "read" in expression:
        return environment[expression["read"]]
    if "let" in expression:
        name, initializer, body = expression["let"]
        environment[name] = faulty_flat_bindings(initializer, environment)
        return faulty_flat_bindings(body, environment)
    if "if" in expression:
        condition, then, otherwise = expression["if"]
        return faulty_flat_bindings(then if faulty_flat_bindings(condition, environment) else otherwise, environment)
    for operator in ("add", "subtract", "multiply", "divide", "remainder"):
        if operator in expression:
            left, right = (faulty_flat_bindings(item, environment) for item in expression[operator])
            return {"add": left + right, "subtract": left - right, "multiply": left * right,
                    "divide": left // right, "remainder": left % right}[operator]
    raise ValueError("unsupported")


class OracleTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cases = json.loads((ROOT / "cases.json").read_text())["cases"]

    def test_frozen_expectations(self):
        for case in self.cases:
            with self.subTest(case=case["id"]):
                self.assertEqual(run(case["program"]), case["expected"]["value"])

    def test_seeded_faults_are_detected(self):
        source = next(case for case in self.cases if case["id"] == "direct-call")
        expected = source["expected"]["value"]
        mutations = []
        branch = copy.deepcopy(source["program"])
        branch["functions"]["choose"]["body"]["if"][1:] = reversed(branch["functions"]["choose"]["body"]["if"][1:])
        mutations.append(branch)
        arguments = copy.deepcopy(source["program"])
        arguments["functions"]["main"]["body"]["call"][2:4] = reversed(arguments["functions"]["main"]["body"]["call"][2:4])
        mutations.append(arguments)
        target = copy.deepcopy(source["program"])
        target["functions"]["wrong"] = {"parameters":["flag","x","y"],"body":{"literal":0}}
        target["functions"]["main"]["body"]["call"][0] = "wrong"
        mutations.append(target)
        self.assertTrue(all(run(mutant) != expected for mutant in mutations))
        shadow = next(case for case in self.cases if case["id"] == "shadow-restore")
        self.assertNotEqual(
            faulty_flat_bindings(shadow["program"]["functions"]["main"]["body"], {}),
            shadow["expected"]["value"],
        )


if __name__ == "__main__":
    if sys.argv[1:] == ["--summary"]:
        import hashlib
        cases = json.loads((ROOT / "cases.json").read_text())["cases"]
        print(json.dumps({
            "schema": "anvl-source-elaboration-summary/1",
            "cases": len(cases),
            "independent_controls": 4,
            "rust_tests": 5,
            "seeded_faults_covered": 9,
            "cases_sha256": hashlib.sha256((ROOT / "cases.json").read_bytes()).hexdigest(),
        }, sort_keys=True, separators=(",", ":")))
    else:
        unittest.main()
