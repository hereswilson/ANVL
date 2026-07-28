# Contributing

Until `M0-000` is complete, changes are limited to repository infrastructure,
authority-bundle import, and validation code. Do not infer language behavior
from the guide or implementation.

Every change must:

1. name its task and affected rule IDs when rules exist;
2. make the smallest independently checkable change;
3. run `./scripts/check.ps1`;
4. avoid network access, new dependencies, and generated files unless the task
   explicitly authorizes them; and
5. record unresolved specification questions instead of choosing silently.

Generated assets must be reproduced from their authority source and reviewed
through that source or generator. Hand-edited generated output is not accepted.

Semantic changes require an independent reviewer or frozen deterministic
evaluator; the implementer cannot be the sole approver.

The repository owner is currently the sole maintainer and has final authority
over non-semantic infrastructure. Semantic promotion remains blocked until the
guide's independent-review requirement can be satisfied.
