// Adapt the compiler's private, import-free text ABI to JavaScript. The
// WebAssembly module validates UTF-8, executes the program and writes i64 cells.
function readText(view, ptr) {
  const base = Number(ptr);
  if (base < 65536 || base > view.byteLength - 8 || base % 4) throw new Error("Invalid text address");
  const bytes = view.getUint32(base, true);
  const count = view.getUint32(base + 4, true);
  if (count * 4 > view.byteLength - base - 8 || bytes < count || bytes > count * 4) {
    throw new Error("Invalid text length");
  }
  // Bound argument counts even for text well beyond the 64 KiB input page.
  // Work with Unicode scalars directly so a leading BOM and NUL survive.
  let text = "", size = 0;
  const chunk = [];
  for (let i = 0; i < count; i++) {
    const cp = view.getUint32(base + 8 + 4 * i, true);
    if (cp > 0x10ffff || (cp >= 0xd800 && cp <= 0xdfff)) throw new Error("Invalid text scalar");
    size += cp < 0x80 ? 1 : cp < 0x800 ? 2 : cp < 0x10000 ? 3 : 4;
    chunk.push(cp);
    if (chunk.length === 2048) {
      text += String.fromCodePoint(...chunk);
      chunk.length = 0;
    }
  }
  if (size !== bytes) throw new Error("Invalid UTF-8 byte count");
  return text + String.fromCodePoint(...chunk);
}

function quoted(value, quote) {
  const escapes = { "\\": "\\\\", [quote]: "\\" + quote, "\n": "\\n", "\r": "\\r", "\t": "\\t", "\0": "\\0" };
  return quote + value.replace(/["'\\\p{Cc}\u061c\u200e\u200f\u2028-\u202e\u2066-\u2069]/gu,
    ch => escapes[ch] ?? (ch === "'" || ch === '"' ? ch : "\\u{" + ch.codePointAt(0).toString(16) + "}")) + quote;
}

export function load(bytes) {
  const module = new WebAssembly.Module(bytes);
  const [metadata] = WebAssembly.Module.customSections(module, "anvl.text.result.v1");
  const result = JSON.parse(new TextDecoder().decode(metadata));
  const { memory, run, status } = new WebAssembly.Instance(module).exports;
  const input = new Uint8Array(memory.buffer, 0, 65536);
  const view = new DataView(memory.buffer);
  const encoder = new TextEncoder();
  return value => {
    let length;
    if (typeof value === "string") {
      const { read, written } = encoder.encodeInto(value, input);
      if (read !== value.length) throw new Error("Input exceeds 65536 bytes");
      length = written;
    } else {
      if (!(value instanceof Uint8Array)) throw new TypeError("Expected text or UTF-8 bytes");
      if (value.length > input.length) throw new Error("Input exceeds 65536 bytes");
      input.set(value);
      length = value.length;
    }
    let offset;
    try {
      offset = run(length);
    } catch (error) {
      const message = [null, "program panicked: Overflow", "program panicked: DivideByZero",
        "Invalid UTF-8 input", "Execution limit exceeded", "Arena storage limit exceeded",
        "program panicked: Explicit", "program panicked: AssertionFailed"][status()];
      if (!message) throw error;
      throw new Error(message);
    }
    function word() {
      const n = view.getBigInt64(offset, true);
      offset += 8;
      return n;
    }
    function render(shape, nested = false, unwrap = false) {
      if (typeof shape === "string") {
        const n = word();
        if (shape === "Bool") return String(n !== 0n);
        if (shape === "Unit") return "()";
        if (shape === "U64") return BigInt.asUintN(64, n).toString();
        if (shape === "Char" || shape === "Text") {
          const text = shape === "Text" ? readText(view, n) : String.fromCodePoint(Number(n));
          return nested ? quoted(text, shape === "Char" ? "'" : '"') : text;
        }
        return n.toString();
      }
      if (shape.tuple || shape.args) {
        const items = (shape.tuple ?? shape.args).map(type => render(type, true)).join(", ");
        if (shape.args) return items;
        return "(" + items + (shape.tuple.length === 1 ? "," : "") + ")";
      }
      if (shape.fields) {
        const fields = shape.fields.map(([name, type]) => name + ": " + render(type, true));
        return shape.name + " { " + fields.join(", ") + " }";
      }
      const end = offset + shape.words * 8;
      const [variant, type] = shape.cases[Number(word())];
      const unwrapped = unwrap && shape.name === "Result";
      const payload = type === null ? "" : render(type, !unwrapped);
      offset = end;
      if (unwrapped) {
        if (variant === "Err") throw new Error(payload);
        return payload;
      }
      return shape.name + "::" + variant + (type === null ? "" : "(" + payload + ")");
    }
    return render(result, false, true);
  };
}
