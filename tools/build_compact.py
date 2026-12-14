"""Build the standalone parent first, then embed its bytes in the native CLI."""
import argparse
import json
import os
from pathlib import Path
import subprocess


def build(binary, profile, features, env):
    result = subprocess.run(
        ["cargo", "build", "--locked", "--profile", profile, "-p", "anvl-elaborate",
         "--features", features, "--bin", binary, "--message-format=json-render-diagnostics"],
        cwd=Path(__file__).resolve().parents[1], env=env, stdout=subprocess.PIPE, check=True,
    )
    sdk = False
    for line in result.stdout.splitlines():
        message = json.loads(line)
        if message["reason"] == "build-script-executed" and "anvl_native_sdk" in message["cfgs"]:
            sdk = True
        if (message["reason"] == "compiler-artifact" and message["target"]["name"] == binary
                and message["executable"]):
            # Interpreter-only builds intentionally produce a diagnostic stub.
            if not sdk:
                raise SystemExit("Compact builds require the pinned Linux or Windows x64 SDK")
            return Path(message["executable"]).resolve(strict=True)
    raise SystemExit(f"Cargo did not produce {binary}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native-arm64", action="store_true", help="also enable ARM64 object export")
    options = parser.parse_args()
    env = os.environ.copy()
    env.pop("ANVL_RELEASE_LAUNCHER", None)
    env.pop("ANVL_SESSION_TEMPLATE", None)
    parent = build("anvl-launcher", "native-launcher", "cli", env)
    env["ANVL_RELEASE_LAUNCHER"] = str(parent)
    print(build("anvl", "release", "native-arm64" if options.native_arm64 else "cli", env))


if __name__ == "__main__":
    main()
