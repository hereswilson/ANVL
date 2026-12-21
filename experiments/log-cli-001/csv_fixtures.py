"""A0/R07 byte fixtures for the CSV converter in plan.md, not a converter or a CLI.

Use bytes even for valid UTF-8: chunk boundaries can split a code point, quote
pair or CRLF. Failure labels identify the rule, not a diagnostic spelling.
"""

HEADER = b"name,value\n"
API = b'{"name":"api","value":2}\n'

# (case, input, exact stdout). Success means exit 0 with empty stderr.
VALID = (
    ("header only", HEADER, b""),
    ("ordinary", HEADER + b"api,2\n", API),
    ("quoted comma", HEADER + b'"a,b",0\n', b'{"name":"a,b","value":0}\n'),
    ("CRLF, duplicates, quote pair, u32 max, no final LF",
     b'name,value\r\n"\xc3\xa9""x","4294967295"\r\n"\xc3\xa9""x",0',
     b'{"name":"\xc3\xa9\\"x","value":4294967295}\n{"name":"\xc3\xa9\\"x","value":0}\n'),
    ("controls, slash, backslash", HEADER + b'a\x08\x0c\t\x00\x0b\x1f/\\,9\n',
     b'{"name":"a\\b\\f\\t\\u0000\\u000b\\u001f/\\\\","value":9}\n'),
    ("256 decoded UTF-8 bytes", HEADER + b"\xc3\xa9" * 128 + b",1\n",
     b'{"name":"' + b"\xc3\xa9" * 128 + b'","value":1}\n'),
    ("256 decoded quotes", HEADER + b'"' * 514 + b",0\n",
     b'{"name":"' + b'\\"' * 256 + b'","value":0}\n'),
)

# (case, input, exit, physical line, first failing rule). No row emitted.
# Each paired error differs in which validation step must win.
REJECT = (
    ("empty input", b"", 2, 1, "header"),
    ("wrong header", b"value,name\n", 2, 1, "header"),
    ("BOM", b"\xef\xbb\xbf" + HEADER, 2, 1, "encoding"),
    ("bare CR", HEADER + b"a,1\rb,2\n", 2, 2, "framing"),
    ("blank row", HEADER + b"\n", 2, 2, "structure"),
    ("missing column", HEADER + b"a\n", 2, 2, "structure"),
    ("extra column", HEADER + b"a,2,3\n", 2, 2, "structure"),
    ("unfinished quote", HEADER + b'"a,2', 2, 2, "structure"),
    ("physical LF inside quotes", HEADER + b'"a\nb",1\n', 2, 2, "structure"),
    ("bare quote", HEADER + b'a"b,0\n', 2, 2, "structure"),
    ("space after quote", HEADER + b'"a" ,1\n', 2, 2, "structure"),
    ("empty name", HEADER + b'"",1\n', 2, 2, "name"),
    ("257 bytes before bad number", HEADER + b"\xc3\xa9" * 128 + b"x,-1\n", 5, 2, "name limit"),
    ("structure before name limit", HEADER + b"a" * 257 + b",1,2\n", 2, 2, "structure"),
    ("UTF-8 before structure", HEADER + b"\xff,1,2\n", 2, 2, "encoding"),
    ("truncated UTF-8", HEADER + b"a,\xe2\x82", 2, 2, "encoding"),
    # 65,534 + comma + digit = 65,536 bytes, excluding the terminator.
    ("exact line, oversized name", HEADER + b"a" * 65534 + b",0\r\n", 5, 2, "name limit"),
    ("over line, oversized name", HEADER + b"a" * 65535 + b",0\r\n", 5, 2, "line limit"),
    ("exact line, bad UTF-8", HEADER + b"a" * 65535 + b"\xff\n", 2, 2, "encoding"),
    ("over line before UTF-8", HEADER + b"a" * 65536 + b"\xff\n", 5, 2, "line limit"),
    *(("number " + repr(field), HEADER + b"a," + field + b"\n", 2, 2, "number")
      for field in (b"", b"01", b'"01"', b"-1", b"+1", b" 1", b"1 ", b"1.0", b"1e0", b"4294967296")),
)

# Scripted failures: require these observations only after the specified bytes
# were accepted. No automatic replay, no repeated prefix or later output.
LATE_DATA_ERROR = (HEADER + b"api,2\nbad,4294967296\nlater,3\n", API, 2, 3, "number")
WRITE_FAILURE = (HEADER + b"api,2\n", b'{"name":', 4, "io")


# (frozen case, input cuts, stdout cuts). Cuts are byte offsets from the
# stream start. Feed all chunks in order and acknowledge output only up to
# the next cut. The frozen case supplies the exact outcome for every cut.
VALID_SPLITS = (
    (VALID[2], (13, 14, 16, 18), (10, 11, 24)),  # quoted comma, delimiter, LF
    (VALID[3], (11, 14, 16, 19, 30, 33, 36, 38), (10, 12, 35, 46, 48, 62)),
    (VALID[4], (16, 20, 22), (11, 17, 20, 36, 49)),  # short and long escapes
)

# (frozen case, input cuts). Keep the first failing rule and empty stdout.
REJECT_SPLITS = (
    (REJECT[3], (15,)),  # CR followed by a non-LF byte
    (REJECT[12], (266, 267, 268)),  # UTF-8 and name limit before number
    (REJECT[13], (269, 271)),  # structure before name limit
    (REJECT[14], (12, 14)),  # encoding before structure
    (REJECT[15], (14,)),  # incomplete UTF-8 carried to EOF
    (REJECT[18], (65546, 65547)),  # exact line ceiling, then encoding error
    (REJECT[19], (65547, 65548)),  # crossing line ceiling before encoding
    (REJECT[29], (22, 23)),  # u32 max plus one, split before the last digit
)

# Acknowledge the first row completely before reading past input offset 17.
LATE_DATA_ERROR_SPLIT = (LATE_DATA_ERROR, (16, 17, 30, 32), (24,))
# After the input cuts, acknowledge these successive byte counts on stdout,
# then fail the next write permanently. The prefix is already frozen above.
WRITE_FAILURE_SPLIT = (WRITE_FAILURE, (16,), (3, 5))
