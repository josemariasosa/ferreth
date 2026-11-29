#!/usr/bin/env python3
"""Targeted mutation campaign (finding F-006). Operates on a THROWAWAY COPY of the
repository under target/audit-v0.2.0/mutation-ws. Each mutant applies one textual
change to production source, runs the compiler and conformance test suites
(ignored tests excluded), and records whether any test fails ("killed") or the
suite stays green ("SURVIVED"). A mutant that is killed only because the
production verifier rejects the image at compile time is labelled by the number
of failing tests (verifier-caught mutants fail hundreds of tests at once).
"""
import os, re, shutil, subprocess, sys, time

repo = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../../../.."))
ws = os.path.join(repo, "target/audit-v0.2.0/mutation-ws")
tgt = os.path.join(repo, "target/audit-v0.2.0/build-mutation")
out_path = os.path.join(repo, "research/audits/v0.2.0/results/mutation.txt")

C = "crates/ferreth-compiler/src/"
# (id, file, old, new, rationale). `old` must occur; the FIRST occurrence is replaced.
MUTANTS = [
    ("M01", C + "rv64/opcodes/push.rs", "addi t0, zero, {immediate}\\n", "addi t0, zero, 1\\n", "PUSH1 immediate ignored (verifier does not pin PUSH1 constant)"),
    ("M02", C + "rv64/opcodes/push.rs", "sd zero, 8(s1)\\n", "sd zero, 0(s1)\\n", "PUSH1 leaves limb 1 stale / clobbers limb 0"),
    ("M03", C + "rv64/opcodes/dup.rs", "ld t1, -32(s1)", "ld t1, -24(s1)", "DUP1 loads wrong source limb"),
    ("M04", C + "rv64/opcodes/dup.rs", "sd t4, 24(s1)", "sd t3, 24(s1)", "DUP1 stores wrong register to top limb"),
    ("M05", C + "rv64/opcodes/dup.rs", "lui t0, 8\\n", "lui t0, 9\\n", "DUP1 capacity guard allows 1152 slots (memory-safety guard unverified)"),
    ("M06", C + "rv64/opcodes/push.rs", "lui t0, 8\\n", "lui t0, 9\\n", "PUSH1 capacity guard allows 1152 slots (memory-safety guard unverified)"),
    ("M07", C + "rv64/opcodes/pop.rs", "addi s1, s1, -32", "addi s1, s1, -64", "POP retires two words"),
    ("M08", C + "rv64/opcodes/gas.rs", "ld t0, {remaining}(t1)\\n\\\n         \\x20   sd t0, 0(s1)", "ld t0, 24(t1)\\n\\\n         \\x20   sd t0, 0(s1)", "GAS pushes the original limit instead of the live balance"),
    ("M09", C + "rv64/opcodes/arithmetic.rs", "addi a1, s1, -64", "addi a1, s1, -32", "ADD/SUB reads top word twice"),
    ("M10", C + "compiler/publisher.rs", "ld t0, 32(t1)\\n    sd t0, 40(t1)", "ld t0, 24(t1)\\n    sd t0, 40(t1)", "normal publisher reports the original limit as remaining gas"),
    ("M12", C + "rv64/guest.rs", "if self.live_remaining != self.published_remaining {", "if false {", "host stops cross-checking live vs published remaining gas"),
    ("M13", C + "rv64/guest.rs", "if self.gas_limit != original_limit {", "if false {", "host stops checking the metadata gas limit"),
    ("M14", C + "lib.rs", "bytes[immediate_start..immediate_start + available]", "bytes[immediate_start + width - available..immediate_start + width]", "truncated PUSH padding on the left instead of the right (decoder)"),
    ("M15", C + "orchestrator.rs", "let instruction_limit = u64::try_from(machine_code.len() / 4).expect(\"code length fits u64\");", "let instruction_limit = u64::try_from(machine_code.len() / 4).expect(\"code length fits u64\") * 1000;", "host instruction bound loosened 1000x"),
    ("M16", C + "rv64/opcodes/gas.rs", "bgeu t0, t2, {sufficient}", "bltu t0, t2, {sufficient}", "charge compare inverted (verifier + tests expected to catch)"),
]


def sh(cmd, cwd, env=None, timeout=1800):
    e = dict(os.environ)
    e.update(env or {})
    return subprocess.run(cmd, cwd=cwd, shell=True, capture_output=True, text=True, env=e, timeout=timeout)


def prepare():
    if os.path.exists(ws):
        shutil.rmtree(ws)
    shutil.copytree(repo, ws, ignore=shutil.ignore_patterns("target", ".git", "audits"))


def main():
    only = set(sys.argv[1:])
    prepare()
    lines = []
    for mid, rel, old, new, why in MUTANTS:
        if only and mid not in only:
            continue
        path = os.path.join(ws, rel)
        src = open(path).read()
        if old not in src:
            lines.append(f"{mid}\tNOT-APPLICABLE\t{why}\t(anchor missing)")
            print(lines[-1], flush=True)
            continue
        open(path, "w").write(src.replace(old, new, 1))
        t = time.time()
        r = sh(
            "cargo test --offline --no-fail-fast -p ferreth-compiler -p ferreth-conformance 2>&1",
            ws,
            {"CARGO_TARGET_DIR": tgt},
        )
        text = r.stdout
        failed = re.findall(r"^test (\S+) \.\.\. FAILED", text, re.M)
        built = not re.search(r"^error(\[E\d+\])?: ", text, re.M)
        passed = sum(int(x) for x in re.findall(r"(\d+) passed", text))
        verdict = "killed" if failed else ("BUILD-ERROR" if not built else "SURVIVED")
        lines.append(
            f"{mid}\t{verdict}\tfailing_tests={len(failed)}\tpassed={passed}\t{why}\t{round(time.time() - t)}s\t"
            + ",".join(failed[:3])
        )
        print(lines[-1], flush=True)
        open(path, "w").write(src)  # restore
    with open(out_path, "w") as f:
        f.write("id\tverdict\tfailing_tests\tpassed\tdescription\tduration\tfirst_failures\n")
        f.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
