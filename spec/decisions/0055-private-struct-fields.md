# Decision 0055: private struct fields stay inside their module

- Status: accepted and implemented
- Date: 2026-12-24
- Owner: Wilson (hereswilson)
- Clarifies: NAM-003 and NAM-008
- Scope: source visibility of struct fields between modules

Owner approval: asked on 2026-12-24 to approve "a rule to the ANVL spec and
compiler that only a struct's own file can read, set, build or match on its
private fields", Wilson replied "yes, approve the private field rule and do
the rest".

## Context

The grammar already accepts `pub` on a struct field, but no rule said what an
unmarked field restricts. [Visibility probes](../../examples/basics/visibility/README.md#open-questions-for-the-owner)
recorded that as an open question in October. It had no effect while a
program was one file. Once `--module` let programs span files, another file
could build a value it should only receive. A `Verified` struct meant to come
from a `check` function could be written out by hand, skipping the check.

## Evidence

| Language | Rule for a field another module cannot see |
| --- | --- |
| [Rust](https://doc.rust-lang.org/reference/expressions/struct-expr.html) | A struct expression needs every field visible. [Reading one is an error](https://doc.rust-lang.org/stable/error_codes/E0616.html). |
| [Go](https://go.dev/ref/spec#Exported_identifiers) | Another package cannot name an unexported field, though it can make a zero value. |
| [Gleam](https://tour.gleam.run/everything/) | An opaque type cannot be built or matched outside its module. |
| [Blood](https://github.com/anomalyco/blood/blob/6a4a7e64b1c3b8b6b662204bef9d84f6a72b4d40/docs/guide/language.md) | A `priv` field can be read in its package. Only its namespace can set it, or build or unpack the struct. |

All four stop other modules from choosing a private field's value. Blood
alone lets nearby code read it.
[CWE-766](https://cwe.mitre.org/data/definitions/766.html) describes the
integrity and confidentiality risk of exposing data that should be private.

## Alternatives

| Choice | Result | Reason |
| --- | --- | --- |
| Leave private fields open | Rejected | `pub` on a field would mean nothing, and no type could protect its own rules. |
| Let the whole package read, as Blood does | Rejected for now | ANVL has no packages, so every file in a program could read a private key. Allowing more later breaks no program. |
| Block building and writing but not reading | Rejected | It protects integrity, not confidentiality, and adds a second visibility rule. |
| Block every use outside the module | Selected | One rule matches private declarations and is the easiest to relax. |

## Contract

1. A struct field without `pub` is private to the module that declares the
   struct. The same applies through an import alias, a re-export or a generic
   instance, because the declaring module does not change.
2. Outside that module, reading, assigning or passing the field as `inout`,
   or naming it in a record pattern, emits N2005 at the field.
3. Outside that module, a record initializer for a struct with any private
   field emits N2005, in functions and constants, whichever fields it names.
4. Outside that module, a record pattern may bind public fields and must end
   with `..` when any field is private. Omitting `..` emits N2005.
5. Enum variants and their fields have the enum's visibility. Marking a
   variant's field `pub` changes nothing.
6. The declaring module keeps full access to its own fields.

This is a compile-time rule for ANVL source. It is not a sandbox and grants
no host authority. Reports for people, such as the value `anvl run` prints,
still show every field.

## Consequences

The guide records this beside NAM-003 and NAM-008 as an approved
clarification, as Decision 0054 did for LIFE-003. The rule text and rule-set
hash stay the same, because no accepted program changes meaning. A trial that
edited the rule text moved every semantic identity. That reordered functions
in the native stream controllers, whose reviewed host sites are recorded by
function position, so it would have needed a new review for no change in
behavior.

A module can now guarantee that its values were made by its own functions.
Programs in one file are unaffected. Multi-file programs written before this
rule must mark shared fields `pub` or add functions. A package-level
visibility needs its own decision after packages exist.

[Tests](../../crates/anvl-elaborate/tests/cli_modules.rs) cover each blocked
use, the public uses beside them and the exact error position.
