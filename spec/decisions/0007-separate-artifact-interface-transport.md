# Decision 0007: separate artifact, interface, and transport

- Status: accepted
- Date: 2026-07-28
- Decision owner: repository owner
- Core source semantics: 0.3.1, unchanged
- Authority release: 0.4.1 development candidate
- Affected rules: PORT-002, MODE-002, WASM-001, ABI-001, SUPPLY-001,
  REPRO-001

The guide named WebAssembly as ANVL's first portable backend but did not
explicitly distinguish an executable format from its interface contract or
the mechanism used to deliver it. Treating all three as “distribution” would
make native applications appear to require a WebAssembly runtime and would
couple package transport to language semantics.

ANVL therefore separates:

- artifacts: source packages, WebAssembly Components, native executables, and
  native libraries;
- interfaces: versioned ANVL package interfaces, Component/WIT ABI, explicit
  C ABI, and target system ABI; and
- transports: ANVL package source, OCI Distribution, platform installers or
  package managers, and direct content-addressed downloads.

WebAssembly Components remain the M2 portable execution artifact for
sandboxing and cross-language composition. Native artifacts remain the normal
path for applications that should not require a WebAssembly runtime. OCI may
transport WebAssembly, native multi-architecture bundles, metadata, and
provenance without changing the contained artifact's semantics or ABI.

LLVM IR and bitcode remain compiler-internal. ANVL will not create a custom
portable bytecode or VM unless measurements demonstrate a requirement that the
reference interpreter, WebAssembly Component path, and native backends cannot
meet. This clarification changes no Core-0 source or runtime semantics and does
not change the backend milestone order.
