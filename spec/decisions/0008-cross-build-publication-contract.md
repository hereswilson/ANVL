# Decision 0008: define the cross-build and publication contract

- Status: accepted
- Date: 2026-07-28
- Decision owner: repository owner
- Core source semantics: 0.3.1, unchanged
- Authority release: 0.4.1 development candidate
- Affected rules: PORT-001, PORT-002, MODE-002, TOOL-002, REPRO-001,
  LEAN-010, DOMAIN-003, SUPPLY-001, ADOPT-003

Decision 0007 separated artifacts, interfaces, and transports but left the
user-facing cross-build and publication behavior implicit. ANVL will expose
four orthogonal selections: artifact kind, transport, runtime closure, and
versioned target descriptor. OCI remains a transport rather than an executable
format, and freestanding remains a target/profile property rather than a
publication alias.

Native cross-builds use versioned, content-addressed target SDK bundles. A
bundle manifest pins compiler compatibility, target descriptor, sysroot,
linker and object tools, runtime libraries, ABI metadata, licenses, component
hashes, and provenance. Builds resolve SDKs from declared project/toolchain
state, vendored inputs, or the local toolchain store; they do not discover
undeclared tools through the ambient environment. Platform licensing or vendor
constraints may require an external SDK and restrict supported build hosts,
which target documentation must state instead of claiming universal
cross-compilation.

Once declared SDKs are installed, supported targets use the same
`anvl build --target <target>` workflow. Missing SDK parts, unsupported
host/target pairs, unavailable runtime closure, and missing platform capability
implementations fail deterministically before publication. A successful
publication emits one deterministic release manifest covering hashes, entry
points, resources, target and SDK identities, semantic configuration,
interfaces and ABI, runtime closure, non-secret configuration requirements,
debug/provenance sidecars, and signing references.

M2 implements Component publication, M3 implements native target SDK and
cross-build behavior, and M7 implements source/OCI publication, installers,
registry behavior, and release-bundle policy. This decision adds no custom VM,
does not require every vendor SDK to be redistributed, and changes no Core-0
source or runtime semantics.
