# Decision 0016: preserve a layered module and package design frontier

- Status: accepted; package-instance tuple approved, later syntax and package
  choices remain separately gated
- Date: 2026-08-09
- Scope: post-M1B-001 validation of source modules, package identity, package
  orchestration, public interfaces, hermetic builds, and agent-facing context
- Core source semantics changed: no
- Experiment: `module-system-001`

## Question and boundary

M1B-001 used Rust and Go as its main module-resolution precedents. That was
enough to implement a small deterministic resolver, but not enough to claim
that Rust supplies ANVL's best long-term module and package architecture.
Modules must serve at least four different jobs that should not be conflated:

1. source namespace and visibility;
2. separately checkable public interface and implementation substitution;
3. exact package selection, authorization, and supply-chain identity; and
4. hermetic build execution and artifact provenance.

This dossier compares those jobs across primary specifications, applies a
pre-registered experiment, and identifies a migration-safe frontier. It does
not promote new syntax, package behavior, module signatures, multiple-file
modules, or a solver algorithm. Those remain governed semantic or toolchain
tasks with owner approval and executable evidence.

## Fixed evaluation

The experiment manifest was fixed before scoring. It names the current
selected-symbol baseline, qualified-only imports, a qualified-default hybrid,
signature-centric modules, and open/glob namespaces. A malformed manifest was
first rejected by the repository schema gate because its required human gate
was absent; the same gate passed after `human_gate: required` was supplied.

Hard constraints reject ambient discovery, alias-dependent identity, silent
rebinding after export growth, unbounded resolution, unauthorized visibility,
non-auditable dependency substitution, or a non-migratable M1B-001 transition.
Convenience cannot compensate for one of those failures. The experiment uses a
Pareto frontier rather than an opaque weighted total.

- Manifest: `sha256:6771a74233c37c8c2cd43fe866e90f9ec9210d7d57caed4005c4ef97b81eecec`
- Visible frozen holdouts: `sha256:545e5ba5a14e8bd98ff9289a084b3bc944e2f0004ae1306f17b0205dc393352c`
- Static proxy output: `sha256:ce57e19c8dd9981359337bbc7cb7737500ffeb436542dc4a4288328b0c0e6600`

The holdouts were fixed before result scoring, but they are visible in the
repository and are not represented as an independent human or model study.

## Primary-source comparison

| Precedent | Strongest evidence | Limit or warning | ANVL lesson |
| --- | --- | --- | --- |
| Rust | Logical module tree, private-by-default items, explicit aliases and selective imports, `pub use`, and alias-independent canonical item paths. Cargo records exact selected versions in `Cargo.lock`. | Filesystem module rules are language-visible; Cargo can retain duplicate versions and unifies dependency features in ways that can surprise public type identity. | Retain explicit bindings, re-exports, privacy, and stable declaration identity; do not copy filesystem discovery or make Cargo's feature model the language model. [Rust modules](https://doc.rust-lang.org/stable/reference/items/modules.html), [use declarations](https://doc.rust-lang.org/stable/reference/items/use-declarations.html), [Cargo resolution](https://doc.rust-lang.org/cargo/reference/resolver.html) |
| Go | Package-qualified use is simple and locally legible. Packages, modules, and versions are distinct. Minimal version selection, `go.sum`, vendoring, and the checksum transparency log make many dependency decisions inspectable. | Imports are file-scoped, package cycles are forbidden, normal commands can resolve or download, and a root module path also acts as a network locator. | Prefer qualified provenance and simple package/module separation; preserve explicit frozen/offline modes and avoid binding language identity directly to a network location. [Go specification](https://go.dev/ref/spec), [Go modules](https://go.dev/ref/mod) |
| Gleam | One file maps clearly to one module; module-qualified calls are normal, selective unqualified imports are explicit, aliases are concise, and package-internal modules are recognizable. A committed manifest locks a root project's exact versions. | The root lock is ignored when the project is consumed as a dependency, and source layout remains filesystem conventional. | Qualified-by-default with explicit selective escape hatches is the strongest source-usability candidate. [Gleam modules](https://tour.gleam.run/basics/modules/), [Gleam project and package guide](https://gleam.run/writing-gleam/) |
| Haskell and Backpack | Haskell has explicit export lists, qualified/as/selective imports, abstract exports, order-independent imports, and a language model for recursive modules. Backpack shows that explicit interfaces can typecheck packages independently of implementations. | The Haskell Report leaves important separate-compilation details to implementations; Backpack adds substantial type, linking, and ecosystem complexity. | Preserve explicit APIs and the possibility of separately checked contracts, but do not require signature-centric source for ordinary Core modules. [Haskell 2010 modules](https://www.haskell.org/onlinereport/haskell2010/haskellch5.html), [Backpack paper](https://plv.mpi-sws.org/backpack/) |
| OCaml and Dune | Structures, signatures, abstract types, nested modules, functors, and compilation units provide the richest reviewed module abstraction. Dune separates solving/locking from building and records source and build metadata in a reviewable lock directory. | Functors and signatures have high teaching, type-checking, and tooling cost. Dune package management remains non-final and its package builds are not yet fully OS-sandboxed. | Generated canonical interfaces should arrive early; source signatures and parameterized modules remain a later experiment. Lock metadata should be complete and reviewable, while ANVL must enforce a stronger sandbox. [OCaml modules](https://ocaml.org/manual/5.5/moduleexamples.html), [Dune package management](https://dune.readthedocs.io/en/stable/explanation/package-management.html) |
| Swift | Modules, packages, and files are distinct. Public, package, internal, file-private, private, and open access make distribution boundaries explicit. SwiftPM records root resolution in `Package.resolved`. | Six access levels and executable package manifests add conceptual surface; dependency locks do not pin a library when another package consumes it. | Keep package and module boundaries distinct and consider package visibility only after proof applications; do not reproduce every access level. [Swift access control](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/accesscontrol/), [SwiftPM resolution](https://docs.swift.org/swiftpm/documentation/packagemanagerdocs/resolvingpackageversions/) |
| Zig | A build supplies an explicit graph of named modules; a module has a root source and imports injected dependencies by local name. Build logic, target selection, caching, generated files, and cross-compilation share one graph. | The ecosystem and package surface are still pre-1.0 and build programs can become a broad execution authority. | Adopt build-injected local aliases and explicit module roots, but keep build actions capability-sandboxed and outside compiler name resolution. [Zig compilation model](https://ziglang.org/documentation/0.15.2/#Compilation-Model), [Zig build system](https://ziglang.org/learn/build-system/) |
| Java | JPMS separates packages from modules and explicitly models `requires`, transitive API dependencies, exports, reflection opens, and service providers. | Resolution starts from a host-defined observable module set, version selection is external, and the classpath/automatic-module compatibility layers create substantial complexity. | Record API dependency exposure and service contracts, but avoid host-observable lookup, automatic modules, and compile/runtime/reflection namespace duplication. [Java packages and modules](https://docs.oracle.com/javase/specs/jls/se25/html/jls-7.html) |
| Bazel and Nix | Bazel treats tools as inputs, isolates actions, hashes registry inputs, and even records negative registry lookup facts. Nix derivations give content-addressed dependency references and sandboxed builds. | Hermeticity does not by itself remove timestamp, tool, or action nondeterminism; arbitrary extensions still need explicit inputs and sandbox policy. | The package lock must describe the complete authorized build closure, not only versions. Fetch, verify, build, and compiler resolution must remain separate phases. [Bazel hermeticity](https://bazel.build/concepts/hermeticity), [Bazel lockfile](https://bazel.build/external/lockfile), [Nix reproducible builds](https://reproducible.nixos.org/) |

SLSA 1.2 independently supports verifiable build provenance, while the
already-adopted TUF direction protects repository update metadata, rollback,
freeze, and delegated trust. Neither replaces exact content hashes, a lock
closure, or sandboxed execution. [SLSA 1.2](https://slsa.dev/spec/v1.2/)

The 2025 Stack Overflow survey reports Rust as the most admired language at
72%, followed by Gleam at 70%, Elixir at 66%, and Zig at 64%. That is a useful
adoption signal, not evidence that any one module system wins this comparison.
[2025 survey](https://survey.stackoverflow.co/2025/technology/)

## Competing-design experiment

Two source proxies use identical provider relationships. Counts use the
source-proxy dossier's fixed language-neutral tokenizer. `origin` is the number of
external reference sites whose module alias is visible at the site.

| Candidate | Collision proxy bytes/tokens/origin | Dense-type proxy bytes/tokens/origin | Result |
| --- | ---: | ---: | --- |
| Current explicit selected symbols | 339 / 78 / 0 of 6 | 286 / 55 / 0 of 9 | Retain: implemented, concise for dense types, collision-stable |
| Qualified module only | 309 / 76 / 6 of 6 | 306 / 63 / 9 of 9 | Pareto: strongest local provenance, modest dense-type repetition |
| Qualified default plus explicit selective | 336 / 83 / 3 of 6 | 286 / 55 / 0 of 9 | Recommended source frontier: provenance where useful, deliberate concision where dense |
| Signature-centric | 487 / 113 / 6 of 6 | 431 / 83 / 9 of 9 | Preserve experimentally: strongest substitution, largest unproven cost |
| Open/glob namespaces | 235 / 64 / 0 of 6 | 244 / 45 / 0 of 9 | Reject: shortest source fails collision stability and provenance |

The open/glob candidate failed the original collision case and the export-growth
holdout: a provider can make previously valid consumer text ambiguous or change
its binding set without a consumer edit. Its smaller proxy cannot compensate
for that hard failure.

The dependency-relocation holdout exposed that M1B-001 has no source-local
package alias layer. The implementation-substitution holdout showed that
ordinary qualified or selective imports still require rechecking consumers;
explicit or generated interfaces are needed for independent checking. The
hostile-registry holdout is orthogonal to import spelling and requires the
shared frozen package layer below.

## Proposed architecture frontier

### Source modules

1. Retain M1B-001's pure finite resolver, private-by-default declarations,
   explicit selected-symbol `use`, explicit `pub use`, stable target identity,
   deterministic diagnostics, and absence of wildcard imports.
2. Experiment later with an additive module-binding form that is qualified by
   default. Illustratively, not normatively:

   ```anvl
   import http_dep::client as http;
   use http_dep::client::{Request, Response};
   ```

   `http_dep` would be a source-local dependency alias. `http::send` exposes
   origin at the use site; the selected types are an intentional concise local
   vocabulary. Formatter and lint policy would make qualified usage the normal
   form without outlawing the selected imports already implemented.
3. Keep one build-accepted source per logical Core-0 module. Go/Swift-style
   fragments add file-local import, initialization, edit-invalidation, and
   hidden cross-file dependency questions without current proof-program need.
4. Generate a canonical content-hashed public interface from checked modules.
   M1B-002 type representations must not prevent independent interface hashing
   and comparison. Explicit source signatures, functors, or first-class modules
   remain a later candidate only if component and substitution programs justify
   them.

### Identity and addressing

ANVL needs three identities with different purposes:

| Identity | Meaning | May appear in source? |
| --- | --- | --- |
| Package lineage | Publisher/trust namespace, package name, and incompatible-version line used for human policy and compatibility | Through a manifest declaration, not as declaration identity |
| Package instance ID | Exact immutable selected content and semantic configuration used by the compiler and lock closure | No |
| Local dependency alias | Short consumer-chosen name mapped by the authorized graph to one instance | Yes |

The M1B-001 graph currently requires `module_path` to be globally unique even
though every entry also has `package_id` and TSG-005 hashes both fields. That
does not scale cleanly: unrelated or side-by-side package instances commonly
contain the same package-local module path, while using a consumer alias or
registry coordinate inside the canonical module path would make identity depend
on relocation.

Before cross-package resolution is frozen, the graph key should therefore be
the pair `(package_instance_id, package_local_module_path)`. A source alias is
resolved to that key by package orchestration and never enters symbol identity.
The opaque TSG-005 `package_id` should be defined as the exact immutable package
instance ID. Package lineage, compatibility, and migration use separate records
and public-interface fingerprints.

This is the one M1B-001 finding recommended for correction before its current
API is treated as a cross-package foundation. It preserves all single-package
accepted programs and symbol encodings while allowing two packages to own the
same local module path.

### Package and build layers

1. `resolve/update` consumes manifests, repository snapshots, policy, and an
   explicit network capability and emits a proposed lock change.
2. `fetch` retrieves only locked content into a content-addressed cache and
   verifies hashes, update metadata, signatures, and provenance.
3. `build` consumes the frozen closure. In frozen CI/release mode it neither
   solves, fetches, nor mutates manifests or locks; missing input fails closed.
4. Compiler name resolution receives only authorized package instances, local
   aliases, package-local module paths, and checked source/interface inputs.
5. The committed lock closure records direct and transitive package instances,
   source content, repository snapshot and relevant negative lookup facts,
   toolchain and target, semantic configuration, build actions, declared
   capabilities, integrity, provenance, licenses, advisory policy, and solver
   policy version.
6. Side-by-side versions require explicit aliases. A package sees only declared
   dependencies, not ambient or transitive packages. Public interfaces identify
   dependencies whose types escape, making API exposure mechanically auditable.
7. Build scripts and generators are untrusted, capability-bearing actions with
   declared inputs/outputs, bounded resources, sandboxing, and no ambient
   network or host-tool lookup.
8. Go-style minimal version selection and Cargo/Dune-style constraint solving
   remain candidates. M7 must compare them on a frozen real package corpus,
   including conflicts, security fixes, yanks, multiple versions, explanation
   quality, solver cost, and lock churn, before selecting a default.

### Human and agent use

Human source and agents use the same imports and package aliases. Tools expose a
canonical module graph, public interface, dependency reasons, identities,
capability grants, and lock/provenance state as versioned machine records.
Qualified use sites improve local provenance; semantic slices eliminate the
need to infer origin from text alone. Import insertion, alias renaming, and
dependency changes use structured patches with exact preconditions and never
grant package or network authority merely because repository text requests it.

## Compatibility, migration, and rollback

| M1B-001 element | Disposition |
| --- | --- |
| Explicit finite graph and no discovery | Keep unchanged |
| Named imports, aliases, grouped imports, and `pub use` | Keep unchanged |
| No wildcard imports | Keep unchanged |
| Private default and N2001-N2006 behavior | Keep unchanged |
| One source per Core-0 module | Keep until proof evidence justifies fragments |
| TSG-005 package/module/declaration identity encoding | Keep; define `package_id` as exact instance identity |
| Globally unique `module_path` lookup | Revise to unique `(package_instance_id, package_local_module_path)` before cross-package use |
| Qualified module-binding syntax | Additive experiment only; not accepted here |
| Source signatures/functors | Deferred experiment; generated interface first |

The repository owner approved the tuple-key correction while M1B-001 was still
uncommitted, so it has low migration cost. A focused follow-up task must change
the graph key and exact module lookup before M1B-001 is accepted. Until the
future package-orchestration alias layer is approved, existing unambiguous
cross-package imports may remain as a compatibility bridge, but ambiguity may
not silently select an instance and no consumer alias may enter canonical
identity.

## Promotion gates and known limits

- Owner approval granted the resolver-key and exact package-instance identity
  correction described here. Changes to NAM-006/NAM-007, source paths, import
  grammar, source aliases, public interfaces, solver behavior, or other package
  semantics still require their own owner-approved tasks.
- A focused red-green semantic task and portable cross-package conformance cases
  are required for the tuple-key correction.
- Qualified module bindings need formatter, diagnostic, local-context, and
  multiple-agent/human evaluation before promotion.
- Public interfaces need canonical M1B-002 type representation and interface
  fingerprints before claiming separate checking.
- Solver selection needs a frozen package corpus and security/advisory cases;
  no package-manager popularity rank selects it.
- This experiment used static proxies, one research agent, and visible holdouts.
  It makes no measured human-usability or model-efficiency claim.

The result is a layered frontier, not a language winner: keep the small Rust-like
mechanisms that already work, add Gleam/Go-style qualification where evidence
supports it, design interfaces with OCaml/Backpack lessons, and make package
execution at least as explicit and hermetic as the strongest Bazel/Nix/Go
precedents.
