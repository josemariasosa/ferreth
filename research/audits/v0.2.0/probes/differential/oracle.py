#!/usr/bin/env python3
"""Independent oracles for the Ferreth v0.2.0 audit.

Reads JSONL produced by the Rust `ferreth-audit-differential` probe and checks
each case against

  (A) an EVM frame model written from the Yellow Paper rules with Python
      big integers (no shared code with Ferreth, alloy-primitives or REVM);
  (B) direct Cancun REVM results (recorded by the Rust probe);
  (C) a from-scratch RV64 interpreter that executes the *compiled image bytes*
      under the ADR-001/002 guest ABI and flags any memory access outside the
      code, metadata or EVM-stack regions.

It reports mismatches between Ferreth/rvemu and each oracle.
"""
import json
import re
import sys
from collections import Counter

M64 = (1 << 64) - 1
M256 = (1 << 256) - 1

CODE_BASE = 0x8000_0000
EXIT_PC = 0x800F_FFFC
META = 0x8010_0000
STACK = 0x8010_1000
STACK_END = 0x8010_9000

COST = {0x01: 3, 0x03: 3, 0x50: 2, 0x5A: 2, 0x60: 3, 0x7F: 3, 0x80: 3}


# ---------------------------------------------------------------- (A) EVM model
def admission(code):
    """Return None if admitted, else (offset, opcode, kind) mirroring Ferreth's
    documented admission: decode every instruction up to the first STOP; the
    execution decoder rejects anything outside STOP/ADD/SUB/POP/GAS/DUP1/PUSH1-32;
    the compiler additionally rejects PUSH2..PUSH31."""
    pc = 0
    first_push_mid = None
    while pc < len(code):
        op = code[pc]
        if op == 0x00:
            break
        if op in (0x01, 0x03, 0x50, 0x5A, 0x80):
            pc += 1
        elif 0x60 <= op <= 0x7F:
            if op not in (0x60, 0x7F) and first_push_mid is None:
                first_push_mid = (pc, op, "compile")
            pc += 1 + (op - 0x5F)
        else:
            return (pc, op, "decode")
    return first_push_mid


def model(code, gas, init):
    stack = [int(w, 16) for w in init]
    remaining = gas
    pc = 0
    while pc < len(code):
        op = code[pc]
        if op == 0x00:
            break
        c = COST[op]
        if remaining < c:
            return ("halt", "OutOfGas", stack, 0, op)
        remaining -= c
        if op == 0x60 or op == 0x7F:
            n = op - 0x5F
            imm = code[pc + 1 : pc + 1 + n]
            imm = imm + bytes(n - len(imm))
            if len(stack) >= 1024:
                return ("halt", "StackOverflow", stack, 0, op)
            stack.append(int.from_bytes(imm, "big"))
            pc += 1 + n
            continue
        if op == 0x5A:
            if len(stack) >= 1024:
                return ("halt", "StackOverflow", stack, 0, op)
            stack.append(remaining)
        elif op == 0x80:
            if len(stack) < 1:
                return ("halt", "StackUnderflow", stack, 0, op)
            if len(stack) >= 1024:
                return ("halt", "StackOverflow", stack, 0, op)
            stack.append(stack[-1])
        elif op == 0x50:
            if len(stack) < 1:
                return ("halt", "StackUnderflow", stack, 0, op)
            stack.pop()
        else:  # ADD / SUB
            if len(stack) < 2:
                return ("halt", "StackUnderflow", stack, 0, op)
            a = stack.pop()
            b = stack.pop()
            stack.append((a + b) & M256 if op == 0x01 else (a - b) & M256)
        pc += 1
    return ("success", None, stack, remaining, None)


# ---------------------------------------------------------------- (C) RV64 model
class Violation(Exception):
    pass


def sext(v, bits):
    v &= (1 << bits) - 1
    return v - (1 << bits) if v >> (bits - 1) else v


class Rv64:
    def __init__(self, image, gas, init):
        self.image = image
        self.mem = {}
        self.x = [0] * 32
        self.pc = CODE_BASE
        self.violations = []
        self.steps = 0
        self.x[8] = STACK
        self.x[9] = STACK + 32 * len(init)
        for i, w in enumerate(init):
            self.mem_write(STACK + 32 * i, int(w, 16).to_bytes(32, "little"), host=True)
        meta = [0, 0, STACK, gas, gas, 0]
        for i, v in enumerate(meta):
            self.mem_write(META + 8 * i, v.to_bytes(8, "little"), host=True)

    def region_ok(self, addr, n, write):
        if META <= addr and addr + n <= META + 0x1000:
            return True
        if STACK <= addr and addr + n <= STACK_END:
            return True
        if not write and CODE_BASE <= addr and addr + n <= CODE_BASE + len(self.image):
            return True
        return False

    def mem_write(self, addr, data, host=False):
        if not host and not self.region_ok(addr, len(data), True):
            self.violations.append(f"store {addr:#x}+{len(data)} at pc {self.pc:#x}")
        for i, b in enumerate(data):
            self.mem[addr + i] = b

    def mem_read(self, addr, n):
        if not self.region_ok(addr, n, False):
            self.violations.append(f"load {addr:#x}+{n} at pc {self.pc:#x}")
        out = bytearray()
        for i in range(n):
            a = addr + i
            if a in self.mem:
                out.append(self.mem[a])
            elif CODE_BASE <= a < CODE_BASE + len(self.image):
                out.append(self.image[a - CODE_BASE])
            else:
                out.append(0)
        return bytes(out)

    def setx(self, r, v):
        if r:
            self.x[r] = v & M64

    def run(self, pubs, limit):
        phase_pubs = set(pubs)
        while True:
            if self.pc == EXIT_PC:
                return
            if self.steps >= limit:
                raise Violation("step limit")
            off = self.pc - CODE_BASE
            if self.pc % 4 or off < 0 or off + 4 > len(self.image):
                raise Violation(f"fetch outside image {self.pc:#x}")
            w = int.from_bytes(self.image[off : off + 4], "little")
            self.step(w)
            self.steps += 1

    def step(self, w):
        op = w & 0x7F
        rd = (w >> 7) & 31
        f3 = (w >> 12) & 7
        rs1 = (w >> 15) & 31
        rs2 = (w >> 20) & 31
        f7 = w >> 25
        x = self.x
        npc = self.pc + 4
        if op == 0x37:  # lui
            self.setx(rd, sext(w & 0xFFFFF000, 32))
        elif op == 0x13:
            imm = sext(w >> 20, 12)
            if f3 == 0:  # addi
                self.setx(rd, x[rs1] + imm)
            elif f3 == 1 and (w >> 26) == 0:  # slli
                self.setx(rd, x[rs1] << ((w >> 20) & 63))
            else:
                raise Violation(f"unmodelled OP-IMM {w:#010x}")
        elif op == 0x33:
            if f3 == 0 and f7 == 0:
                self.setx(rd, x[rs1] + x[rs2])
            elif f3 == 0 and f7 == 0x20:
                self.setx(rd, x[rs1] - x[rs2])
            elif f3 == 3 and f7 == 0:
                self.setx(rd, int(x[rs1] < x[rs2]))
            elif f3 == 6 and f7 == 0:
                self.setx(rd, x[rs1] | x[rs2])
            else:
                raise Violation(f"unmodelled OP {w:#010x}")
        elif op == 0x03 and f3 == 3:  # ld
            addr = (x[rs1] + sext(w >> 20, 12)) & M64
            self.setx(rd, int.from_bytes(self.mem_read(addr, 8), "little"))
        elif op == 0x23 and f3 == 3:  # sd
            imm = sext(((w >> 25) << 5) | ((w >> 7) & 31), 12)
            addr = (x[rs1] + imm) & M64
            self.mem_write(addr, x[rs2].to_bytes(8, "little"))
        elif op == 0x6F:  # jal
            imm = sext(
                ((w >> 31) << 20)
                | (((w >> 12) & 0xFF) << 12)
                | (((w >> 20) & 1) << 11)
                | (((w >> 21) & 0x3FF) << 1),
                21,
            )
            self.setx(rd, self.pc + 4)
            npc = (self.pc + imm) & M64
        elif op == 0x67 and f3 == 0:  # jalr
            target = ((x[rs1] + sext(w >> 20, 12)) & M64) & ~1
            self.setx(rd, self.pc + 4)
            npc = target
        elif op == 0x63 and f3 in (6, 7):
            imm = sext(
                ((w >> 31) << 12)
                | (((w >> 7) & 1) << 11)
                | (((w >> 25) & 0x3F) << 5)
                | (((w >> 8) & 0xF) << 1),
                13,
            )
            a, b = x[rs1], x[rs2]
            if (f3 == 6 and a < b) or (f3 == 7 and a >= b):
                npc = (self.pc + imm) & M64
        else:
            raise Violation(f"unmodelled instruction {w:#010x}")
        self.pc = npc

    def result(self):
        def rd64(a):
            return int.from_bytes(bytes(self.mem.get(a + i, 0) for i in range(8)), "little")

        status, exc, final_s1, limit, live, pub = (rd64(META + 8 * i) for i in range(6))
        depth = (final_s1 - STACK) // 32
        stack = [
            int.from_bytes(bytes(self.mem.get(STACK + 32 * i + j, 0) for j in range(32)), "little")
            for i in range(depth)
        ]
        return status, exc, final_s1, live, pub, stack, self.x[8], self.x[9]


# ---------------------------------------------------------------- comparison
HALT = {1: "StackOverflow", 2: "StackUnderflow", 3: "OutOfGas"}


def main(path):
    n = Counter()
    mismatches = []
    ferreth_outcomes = Counter()
    kinds = Counter()
    diag_notes = Counter()
    max_depth = 0
    for line in open(path):
        c = json.loads(line)
        code = bytes.fromhex(c["bytecode"])
        gas = int(c["gas"])
        init = c["init"]
        f = c["ferreth"]
        r = c["revm"]
        adm = admission(code)
        n["cases"] += 1
        kinds[c["kind"]] += 1

        def bad(tag, detail):
            mismatches.append((c["id"], c["kind"], tag, detail, c["bytecode"][:120], c["gas"]))

        if f.get("err") == "PANIC":
            bad("PANIC", "Ferreth panicked")
            continue
        if adm is not None:
            n["rejected_by_model"] += 1
            if f["ok"] or "Compile" not in f["err"]:
                bad("ADMISSION", f"model rejects {adm}, ferreth={f}")
            else:
                m = re.search(r"offset: (\d+)", f["err"])
                reported = int(m.group(1)) if m else None
                if reported != adm[0]:
                    diag_notes["reported offset != model-first-rejection (error ordering)"] += 1
                n["rejected_agree"] += 1
            continue
        n["admitted"] += 1
        if not f["ok"]:
            bad("FERRETH-ERR", f["err"])
            continue
        # (A) model
        kind, halt, stack, remaining, fail_op = model(code, gas, init)
        fstack = [int(w, 16) for w in f["stack"]]
        max_depth = max(max_depth, len(fstack))
        if f["status"] == "Normal":
            fk, fh = "success", None
        else:
            fk, fh = "halt", HALT.get(f["exc"], f"exc{f['exc']}")
        ferreth_outcomes[(fk, fh)] += 1
        if (fk, fh) != (kind, halt):
            bad("MODEL-CLASS", f"ferreth={(fk, fh)} model={(kind, halt)}")
        if int(f["remaining"]) != remaining:
            bad("MODEL-GAS", f"ferreth={f['remaining']} model={remaining}")
        if fk == "success" and fstack != stack:
            bad("MODEL-STACK", "success stack differs")
        if fk == "halt" and fstack != stack:
            diag_notes["exceptional stack differs from model's pre-failure stack"] += 1
        if int(f["used"]) != gas - int(f["remaining"]):
            bad("GAS-USED", f"used={f['used']} limit={gas} remaining={f['remaining']}")
        # (B) REVM
        if not r["ok"]:
            bad("REVM-ERR", r["err"])
        else:
            rk = "success" if r["result"] in ("Stop", "Return") else "halt"
            rh = None if rk == "success" else r["result"]
            if (rk, rh) != (fk, fh) and fail_op == 0x80 and {rh, fh} == {"StackOverflow", "StackUnderflow"}:
                diag_notes["REVM labels DUP1 underflow as StackOverflow (documented, diagnostic-only)"] += 1
            elif (rk, rh) != (fk, fh):
                bad("REVM-CLASS", f"ferreth={(fk, fh)} revm={(rk, rh)}")
            rrem = int(r["raw_remaining"]) if rk == "success" else 0
            if rrem != int(f["remaining"]):
                bad("REVM-GAS", f"ferreth={f['remaining']} revm={rrem} raw={r['raw_remaining']}")
            if rk == "success" and [int(w, 16) for w in r["stack"]] != fstack:
                bad("REVM-STACK", "success stack differs")
            if rk == "halt":
                if [int(w, 16) for w in r["stack"]] != fstack:
                    diag_notes["exceptional stack differs from REVM raw stack"] += 1
        # (C) independent RV64 execution of the compiled image
        image = bytes.fromhex(c["image"])
        vm = Rv64(image, gas, init)
        try:
            vm.run(c["pubs"], len(image) // 4 * 2)
        except Violation as e:
            bad("RV64-MODEL", str(e))
            continue
        status, exc, s1, live, pub, vstack, s0, reg_s1 = vm.result()
        if vm.violations:
            bad("RV64-MEMORY", "; ".join(vm.violations[:3]))
        vk = "success" if status == 1 else "halt"
        vh = None if status == 1 else HALT.get(exc, f"exc{exc}")
        if (vk, vh) != (fk, fh):
            bad("RV64-CLASS", f"rv64-model={(vk, vh)} ferreth={(fk, fh)}")
        if pub != int(f["remaining"]) or live != pub:
            bad("RV64-GAS", f"model pub={pub} live={live} ferreth={f['remaining']}")
        if vstack != fstack:
            bad("RV64-STACK", "final stack differs")
        if vm.steps != f["steps"]:
            bad("RV64-STEPS", f"model steps={vm.steps} rvemu steps={f['steps']}")
        if reg_s1 != s1:
            bad("RV64-S1", f"register {reg_s1:#x} != published {s1:#x}")
        n["rv64_checked"] += 1

    print(f"input: {path}")
    print(f"cases: {n['cases']}  admitted: {n['admitted']}  rejected-by-model: {n['rejected_by_model']} "
          f"(agree {n['rejected_agree']})  rv64-model-checked: {n['rv64_checked']}")
    print("case kinds:", dict(kinds))
    print("ferreth outcome classes among admitted:")
    for k, v in sorted(ferreth_outcomes.items(), key=lambda kv: -kv[1]):
        print(f"  {k}: {v}")
    print("max final stack depth seen:", max_depth)
    print("diagnostic-only observations:")
    for k, v in diag_notes.items():
        print(f"  {k}: {v}")
    print(f"MISMATCHES: {len(mismatches)}")
    for m in mismatches[:40]:
        print("  ", m)
    return 1 if mismatches else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
