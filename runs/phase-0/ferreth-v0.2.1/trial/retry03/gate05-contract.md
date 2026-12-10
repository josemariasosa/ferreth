# A contract review against ADR-001 and ADR-002

A is 9f1ce58da6756f6837239604384436b64fc99e13. The version preparation
diff against its parent changes package versions, READMEs, and release
notes. Source review on A confirmed the following.

- The symbolic compiler admits exactly STOP, PUSH1, PUSH32, POP, DUP1,
  ADD, SUB and GAS, rejects other decoded PUSH widths, and derives PUSH32
  verification bytes independently from the truncated, right-padded input.
  See crates/ferreth-compiler/src/compiler/symbolic.rs.
- The memory map, 1,024 ascending 32-byte stack slots, little-endian U256
  limbs, 48-byte metadata and 24-byte ABI prefix, and s0 and s1 setup are
  present in rv64/memory.rs and rv64/guest.rs. The publisher emits gas
  settlement and writes terminal status before the sentinel jump.
- The orchestrator compiles before execution, protects the unfetched exit
  slot with EBREAK, uses image words as the total step budget, and debits
  observed body steps before granting the publisher budget. Guest result
  validation enforces equal live and published gas, an unchanged original
  limit, and zero settled gas on guest exceptions.
- Gate 5 observed macOS fmt, workspace build, denied-warning Clippy and
  denied-warning Rustdoc exit 0. The frozen Debian workspace build also
  exited 0. Dedicated runtime conformance and bounds are separate gates.
