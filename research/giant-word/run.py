"""Compile the standalone probe against artifacts selected by the frozen workspace."""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("constants", "literal", "revm", "layout"))
    args = parser.parse_args()
    out = ROOT / "target" / "giant-word" / "probe"
    out.mkdir(parents=True, exist_ok=True)
    build = subprocess.check_output([
        "cargo", "build", "--frozen", "-p", "ferreth-conformance",
        "-p", "ferreth-linking-spike", "--target-dir", str(out),
        "--message-format=json",
    ], cwd=ROOT, text=True)
    dependencies = {}
    wanted = {"asm_rs", "rvemu", "revm", "ferreth_compiler"}
    for line in build.splitlines():
        artifact = json.loads(line)
        if artifact["reason"] != "compiler-artifact":
            continue
        name = artifact["target"]["name"]
        for filename in artifact["filenames"]:
            if name in wanted and filename.endswith(".rlib"):
                if name in dependencies:
                    raise RuntimeError(f"ambiguous library: {name}")
                dependencies[name] = filename
    if dependencies.keys() != wanted:
        raise RuntimeError(f"missing libraries: {wanted - dependencies.keys()}")
    command = ["rustc", "--edition=2024", "-Dwarnings",
               "-L", f"dependency={out / 'debug/deps'}"]
    for name, filename in sorted(dependencies.items()):
        command.extend(["--extern", f"{name}={filename}"])
    binary = out / "giant-word-probe"
    subprocess.run(command + [str(HERE / "probe.rs"), "-o", str(binary)], cwd=ROOT, check=True)
    subprocess.run([str(binary), args.mode], cwd=ROOT, check=True)


if __name__ == "__main__":
    main()
