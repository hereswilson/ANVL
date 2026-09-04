# Pre-execution clarifications

Before any candidate execution, inspection of the planned stateless seccomp
filter clarified the initial contract's phrase "initial execve only". The
filter must permit `execve` to start the single read-only executable. It does
not count invocations: that syscall remains permitted after startup. Re-exec
can only see the same isolated executable and retains seccomp, namespace,
wall-time and resource restrictions. No host executable directories are mounted.
Do not claim a call-once `execve` filter or a complete hostile-code sandbox.
Open/socket/fork/mmap remain denied and receive actual negative controls.
The original `scalar-native-contract.json` remains unchanged.

The release-pinned LLVM reference moved from `LangRef.rst` to `LangRef.md`.
The initial `.rst` contents-API request returned HTTP 404 and its error response
is retained in task scratch. The successful Markdown fetch is bound to source
commit `ea7d852a70e8bdfaf601d6626a760f9771b2c4b4`, SHA-256
`d05da7672c07beb53a01d77361b2c1a96f4fbd46aa30893cc40542a8a7c1ab2b`.
