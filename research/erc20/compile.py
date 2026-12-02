"""Compile the pinned specimen offline and retain native solc's exact I/O."""

import argparse
import hashlib
import json
import shutil
import subprocess
from pathlib import Path

LAB = Path(__file__).resolve().parent
VERSION = "0.8.39+commit.ce47f2c8.Darwin.appleclang"
PROFILES = {"A": (False, False), "B": (True, False),
            "C": (False, True), "D": (True, True)}
SOURCE = "FerrumToken.sol"


def write_json(path, value):
    path.write_bytes((json.dumps(value, indent=2, sort_keys=True) + "\n").encode())


def digest(data):
    return hashlib.sha256(data).hexdigest()


def load_sources():
    manifest = json.loads((LAB / "upstream.json").read_bytes())
    sources = {SOURCE: {"content": (LAB / SOURCE).read_bytes().decode("utf-8")}}
    vendor = LAB / "vendor/openzeppelin"
    actual = {p.relative_to(vendor).as_posix() for p in vendor.rglob("*") if p.is_file()}
    if actual != manifest["files"].keys():
        raise ValueError("Vendor files differ from the upstream manifest")
    for name, record in manifest["files"].items():
        path = vendor / name
        data = path.read_bytes()
        if digest(data) != record["sha256"]:
            raise ValueError(f"Upstream SHA-256 mismatch: {name}")
        if path.suffix == ".sol":
            sources[path.relative_to(LAB).as_posix()] = {"content": data.decode("utf-8")}
    return sources


def compile_profile(solc, output, sources, optimized, via_ir):
    output.mkdir(parents=True, exist_ok=True)
    optimizer = {"enabled": optimized}
    if optimized:
        optimizer["runs"] = 200
    selection = ["abi", "storageLayout", "evm.methodIdentifiers", "evm.legacyAssembly"]
    for name in ("bytecode", "deployedBytecode"):
        selection.extend(f"evm.{name}.{field}" for field in
                         ("object", "opcodes", "sourceMap", "generatedSources"))
    input_path = output / "input.json"
    write_json(input_path, {
        "language": "Solidity",
        "sources": sources,
        "settings": {
            "evmVersion": "cancun", "viaIR": via_ir, "optimizer": optimizer,
            "metadata": {"appendCBOR": False, "bytecodeHash": "none"},
            "outputSelection": {SOURCE: {"FerrumToken": selection}},
        },
    })
    result = subprocess.run([solc, "--standard-json", "--no-import-callback"],
                            input=input_path.read_bytes(), capture_output=True, cwd=LAB)
    (output / "output.json").write_bytes(result.stdout)
    (output / "stderr.txt").write_bytes(result.stderr)
    try:
        parsed = json.loads(result.stdout)
    except (json.JSONDecodeError, UnicodeDecodeError) as error:
        write_json(output / "ferrum-token.json", {
            "diagnostics": [], "solc_exit_code": result.returncode,
            "output_parse_error": str(error),
        })
        return False
    diagnostics = parsed.get("errors", [])
    artifact = {"diagnostics": diagnostics, "solc_exit_code": result.returncode}
    contract = parsed.get("contracts", {}).get(SOURCE, {}).get("FerrumToken")
    success = (result.returncode == 0 and contract is not None
               and all(item["severity"] != "error" for item in diagnostics))
    if success:
        evm = contract["evm"]
        artifact.update(abi=contract["abi"], storage_layout=contract["storageLayout"],
                        function_selectors=evm["methodIdentifiers"])
        for label, field in (("creation", "bytecode"), ("runtime", "deployedBytecode")):
            obj = evm[field]
            payload = bytes.fromhex(obj["object"])
            artifact[label] = {
                "bytecode": obj["object"], "compiler_opcodes": obj["opcodes"].strip(),
                "source_map": obj["sourceMap"], "size_bytes": len(payload),
                "sha256": digest(payload),
            }
    write_json(output / "ferrum-token.json", artifact)
    return success


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--solc", default="solc")
    args = parser.parse_args()
    executable = shutil.which(args.solc)
    if executable is None:
        raise SystemExit(f"Cannot find solc executable: {args.solc}")
    solc = str(Path(executable).absolute())
    version = subprocess.check_output([solc, "--version"])
    if f"Version: {VERSION}" not in version.decode().splitlines():
        raise SystemExit(f"Expected solc {VERSION}, got {version.decode().strip()}")
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "solc-version.txt").write_bytes(version)
    sources = load_sources()
    results = {}
    for profile, (optimized, via_ir) in PROFILES.items():
        results[profile] = compile_profile(solc, args.output / profile, sources,
                                           optimized, via_ir)
        print(f"{profile}: {'compiled' if results[profile] else 'failed; see capture'}")
    return 0 if all(results.values()) else 1


if __name__ == "__main__":
    raise SystemExit(main())
