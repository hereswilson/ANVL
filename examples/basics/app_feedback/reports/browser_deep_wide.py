"""Write a recursive program whose one function needs about COPIES * 64 locals.

    python browser_deep_wide.py 58 > deep_wide.anvl
    anvl-text deep_wide.anvl deep_wide.wasm

Run the module with an input of 61 characters, so 62 calls to deep are active.
It used to overflow the engine's stack with 58 copies. Now it returns, and a much
deeper call stops at ANVL's own limit.
"""
import sys

copies, fields = int(sys.argv[1]), 32
row = lambda value: "Wide { " + ", ".join(f"a{i}: {value(i)}" for i in range(fields)) + " }"
print("module main;\n\nstruct Wide { " + " ".join(f"a{i}: i64," for i in range(fields)) + " }\n")
print("fn deep(n: usize, x: i64) -> i64 !{panic} {\n    let w0 = " + row(lambda i: "x") + ";")
for j in range(1, copies):
    print(f"    let w{j} = " + row(lambda i: f"w{j - 1}.a{(i + 1) % fields}") + ";")
print(f"    if n == 0_usize {{ return w{copies - 1}.a0; }};\n    let below = deep(n - 1_usize, x);")
print(f"    if below == w{copies - 1}.a3 {{ w{copies // 2}.a5 }} else {{ w0.a1 }}\n}}\n")
print("fn main(src: text) -> i64 !{panic} { deep(text::byte_len(src), 1_i64) }")
