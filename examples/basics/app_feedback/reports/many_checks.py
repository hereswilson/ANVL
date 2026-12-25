"""Write a function with COUNT checked additions in a row.

    python many_checks.py 5000 > many.anvl    # anvl run prints 5001

255 additions used to fail with Verification(Incomplete(PathWork)).
"""
import sys

count = int(sys.argv[1])
print("module main;\n\nfn sum(x: i64) -> i64 !{panic} {\n    let v0 = x + 1_i64;")
for i in range(1, count):
    print(f"    let v{i} = v{i - 1} + x;")
print(f"    v{count - 1}\n}}\n\nfn main() -> i64 !{{panic}} {{ sum(1_i64) }}")
