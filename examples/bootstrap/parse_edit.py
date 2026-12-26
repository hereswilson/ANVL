"""Fresh parser comparison across a same-path edit. Run from the repository root."""
import argparse
import hashlib
from pathlib import Path
import re
import subprocess
import tempfile


# Hand-derived postorder for two nullary functions. The projection omits
# spellings, so execute the unchanged caller as a separate value witness.
SIGNATURE = "identifier identifier path primary_type type"
TAIL = ("postfix unary multiplicative additive shift bit_and bit_xor "
        "bit_or comparison equality logical_and logical_or expression")
EXPR = f"primary {TAIL}"
END = "block function_decl item"
NUMBER = f"integer_literal literal {EXPR}"
GROUP = f"tuple_or_group {EXPR}"
CALL = f"identifier path path_primary primary call_suffix {TAIL}"


def postorder(body, effects=""):
    words = (f"identifier path module_decl {SIGNATURE} {body} {END} "
             f"{SIGNATURE} {effects} {CALL} {END} source_file")
    return b"\n".join(words.encode("ascii").split())


def invoke(command, code=0, diagnostic=b"", compared=None):
    result = subprocess.run(command, capture_output=True, timeout=120)
    stderr = result.stderr
    if compared:
        stderr = re.sub(rb"\A(?:generic copies: [a-z_]+: [0-9]+\n)+", b"", stderr)
        diagnostic = f"{compared}: matched\n".encode()
    if result.returncode != code or stderr != diagnostic or (code and result.stdout):
        raise RuntimeError(f"{command}: exit {result.returncode}, "
                           f"stdout={result.stdout[:120]!r}, stderr={result.stderr[-500:]!r}")
    return result.stdout


def compare(stage, actual, expected):
    if actual != expected:
        raise ValueError(f"{stage}: got {actual!r}, expected {expected!r}")


def exercise(cli, rust, folder):
    parser = folder / "parser.anvl"
    src = folder / "input.anvl"
    parser.write_bytes(invoke([rust, "parse"]))
    prefix = "module main;\n// π\nfn helper() -> u8 {\n    ".encode("utf-8")
    caller = b"\n}\nfn main() -> u8 { helper() }\n"
    repaired = f"{NUMBER} {GROUP} {GROUP}"
    # Same width and same caller through repair. The last case separately
    # changes only the entry's effect, which the parser must accept.
    cases = (
        ("original", b"41_u8", postorder(NUMBER), b"41\n"),
        ("edit", b"(42_u8)", postorder(f"{NUMBER} {GROUP}"), b"42\n"),
        ("invalid", b"let = 0_u8;", None, None),
        ("repair", b"((43_u8))", postorder(repaired), b"43\n"),
        ("io", b"((43_u8))", postorder(repaired, "effect_name effect_clause"), None),
    )
    for stage, body, nodes, answer in cases:
        suffix = caller.replace(b"u8 {", b"u8 !{io} {") if stage == "io" else caller
        src.write_bytes(prefix + body.ljust(11) + suffix)
        rust_parse = [rust, "parse", src]
        if stage == "invalid":
            invoke(rust_parse, 1, f"no accepted Rust projection for {src}\n".encode())
            # '=' ends at UTF-8 byte 48 (exclusive). CLI uses its start.
            expected = b"error 48\n"
        else:
            raw = invoke(rust_parse)
            compare(stage + " Rust postorder", raw, nodes)
            expected = raw + b"\n"
        parsed = invoke([cli, "run", parser, "--std", "--compare-ssa", "--input", src],
                        compared="ssa")
        compare(stage + " ANVL parse", parsed, expected)
        run = [cli, "run", src, "--compare-lowered"]
        if answer is not None:
            compare(stage + " caller", invoke(run, compared="lowered"), answer)
        else:
            reason = ("4:9: P1101: Expected a name or `_`, found `=`." if stage == "invalid" else
                      "6:4: CLI0001: signature is not yet supported by source execution.")
            invoke(run, 1, f"anvl: source admission failed: {src}:{reason}\n".encode())
        print(stage, hashlib.sha256(src.read_bytes()).hexdigest(), "matched")
    recovery(cli, rust, src, prefix, caller)


def recovery(cli, rust, src, prefix, caller):
    parser = src.with_name("recover.anvl")
    parser.write_bytes(invoke([rust, "recover"]))
    parse = [cli, "run", parser, "--std", "--compare-ssa", "--input", src]
    reference = [rust, "recover", src]
    raw = prefix + b"let = 0_u8;" + caller
    for stage, data, keyword, start in (
        ("let", raw, "let", 47),
        ("crlf", raw.replace(b"\n", b"\r\n"), "let", 50),
        ("comment", raw.replace(b"let =", "let /*é*/ =".encode()), "let", 54),
        ("var", raw.replace(b"let", b"var"), "var", 47),
    ):
        src.write_bytes(data)
        compare(stage + " token", data[start:start+1], b"=")
        header = f"P1101 {start} {start} expected underscore found assign {start} {start+1}\n"
        expected = header.encode() + postorder(f"pattern {NUMBER} {keyword}_statement statement")
        compare(stage + " Rust recovery", invoke(reference), expected)
        compare(stage + " ANVL recovery", invoke(parse, compared="ssa"), expected + b"\n")
        print(stage, header.strip(), "and full postorder matched")

    for stage, data in (("eof", prefix + b"let ="), ("bad suffix", raw + b"fn")):
        src.write_bytes(data)
        invoke(reference, 1, f"no accepted Rust projection for {src}\n".encode())
        compare(stage, invoke(parse, compared="ssa"), f"error {len(data)}\n".encode())
        print(stage, "rejected")

    src.write_bytes(prefix + b"((43_u8))".ljust(11) + caller)
    expected = postorder(f"{NUMBER} {GROUP} {GROUP}")
    compare("Rust repair", invoke(reference), expected)
    compare("ANVL repair", invoke(parse, compared="ssa"), expected + b"\n")
    compare("repaired caller", invoke([cli, "run", src, "--compare-lowered"], compared="lowered"), b"43\n")
    print("repair: clean tree and caller 43 matched")
    const_edit(cli, rust, src, parse, reference)


def const_edit(cli, rust, src, recover, reference):
    strict = [cli, "run", src.with_name("parser.anvl"), "--std", "--compare-ssa", "--input", src]
    run = [cli, "run", src, "--compare-lowered"]
    # The earlier caller reads the final declaration. Repair only its terminator.
    body = b"module main;\nfn main() -> u8 { x001 }\nconst x001: u8 = 43_u8"
    words = (f"identifier path module_decl {SIGNATURE} identifier path path_primary {EXPR} "
             f"{END} {SIGNATURE} {NUMBER} const_decl item source_file")
    tree = b"\n".join(words.encode("ascii").split())
    for suffix, at, location in [(b"", 60, "3:23"), (" /*é*/\r\n".encode(), 69, "4:1")]:
        src.write_bytes(body + suffix)
        compare("const EOF", src.stat().st_size, at)
        diagnostic = f"P1101 {at} {at} expected semicolon found eof {at} {at}\n".encode()
        invoke([rust, "parse", src], 1, f"no accepted Rust projection for {src}\n".encode())
        compare("strict omission", invoke(strict, compared="ssa"), f"error {at}\n".encode())
        compare("Rust insertion", invoke(reference), diagnostic + tree)
        compare("ANVL insertion", invoke(recover, compared="ssa"), diagnostic + tree + b"\n")
        invoke(run, 1, f"anvl: source admission failed: {src}:{location}: P1101: Expected `;` before the end of the file.\n".encode())
        src.write_bytes(body + b";" + suffix)
        for mode, command in (("parse", strict), ("recover", recover)):
            compare(mode + " Rust repair", invoke([rust, mode, src]), tree)
            compare(mode + " ANVL repair", invoke(command, compared="ssa"), tree + b"\n")
        compare("repaired const caller", invoke(run, compared="lowered"), b"43\n")
        print("const", diagnostic.decode().strip(), "rejected; repaired caller 43 matched")


def main():
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--anvl", type=Path, required=True)
    args.add_argument("--rust", type=Path, required=True)
    options = args.parse_args()
    tools = [path.resolve(strict=True) for path in (options.anvl, options.rust)]
    pins = [hashlib.sha256(path.read_bytes()).hexdigest() for path in tools]
    with tempfile.TemporaryDirectory(prefix="parse-edit-") as folder:
        exercise(*tools, Path(folder))
    compare("tool identities", [hashlib.sha256(path.read_bytes()).hexdigest() for path in tools], pins)
    print("5 strict, 7 binding and 2 const omit/repair pairs passed", *pins)


if __name__ == "__main__":
    main()
