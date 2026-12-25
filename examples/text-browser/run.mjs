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

// The shortest digits that read back as the same number, written the way the
// command line writes them: 0.25, 3.0 or 1e21, whichever form is shorter.
function float(value, single) {
  if (!Number.isFinite(value)) return Number.isNaN(value) ? "NaN" : value < 0 ? "-inf" : "inf";
  let short = value.toExponential();
  for (let digits = 0; single && digits < 9; digits++) {
    short = value.toExponential(digits);
    if (Math.fround(Number(short)) === value) break;
  }
  let [, digits, exponent] = /^-?([\d.]+)e([+-]\d+)$/.exec(short);
  const sign = value < 0 || Object.is(value, -0) ? "-" : "";
  const scientific = `${sign}${digits}e${Number(exponent)}`;
  digits = digits.replace(".", "");
  const point = Number(exponent) + 1;
  const decimal = sign + (point <= 0 ? "0." + "0".repeat(-point) + digits
    : digits.length <= point ? digits.padEnd(point, "0") + ".0"
    : digits.slice(0, point) + "." + digits.slice(point));
  return scientific.length < decimal.length ? scientific : decimal;
}

// `work` bounds the blocks a call may run and the characters it may compare,
// up to 4294967295. Leave it out for the default of two million.
export function load(bytes, { work = 0 } = {}) {
  const module = new WebAssembly.Module(bytes);
  const [result, functions] = ["result", "functions"].map(name => {
    const [section] = WebAssembly.Module.customSections(module, `anvl.text.${name}.v1`);
    return JSON.parse(new TextDecoder().decode(section));
  });
  const { memory, run, status, where } = new WebAssembly.Instance(module).exports;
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
      offset = run(length, work);
    } catch (error) {
      const code = status();
      const message = [null, "program panicked: Overflow", "program panicked: DivideByZero",
        "Invalid UTF-8 input", "Execution limit exceeded", "Arena storage limit exceeded",
        "program panicked: Explicit", "program panicked: AssertionFailed",
        "Call depth limit exceeded", "program panicked: Bounds",
        "program panicked: ContractViolation"][code];
      if (!message) throw error;
      const name = [4, 5, 8].includes(code) && functions[where() - 1];
      throw new Error(name ? `${message} in ${name}` : message);
    }
    if (result === "Text") {
      const utf8 = new Uint8Array(memory.buffer, offset + 4, view.getUint32(offset, true));
      return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(utf8);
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
        if (shape === "I128") return (word() << 64n | BigInt.asUintN(64, n)).toString();
        if (shape === "U128") return (BigInt.asUintN(64, word()) << 64n | BigInt.asUintN(64, n)).toString();
        if (shape === "F32") return float(view.getFloat32(offset - 8, true), true);
        if (shape === "F64") return float(view.getFloat64(offset - 8, true), false);
        if (shape === "Char" || shape === "Text") {
          const text = shape === "Text" ? readText(view, n) : String.fromCodePoint(Number(n));
          return nested ? quoted(text, shape === "Char" ? "'" : '"') : text;
        }
        return n.toString();
      }
      if (shape.array) {
        return "[" + Array.from({ length: shape.length }, () => render(shape.array, true)).join(", ") + "]";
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
      // Named fields bring their own braces, as in Shape::Box { w: 2, h: 3 }.
      return shape.name + "::" + variant + (type === null || type.name === "" ? payload : "(" + payload + ")");
    }
    return render(result, false, true);
  };
}
