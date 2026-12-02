# The First Coin laboratory

[RF-036 research report](../../docs/research/the-first-coin.md)

## Inputs and provenance

- Ferreth baseline is `main` at `0210bcc3b70d1d31829c9fa90053736523e91930`, equal to the local `origin/main`. The starting index and worktree were clean. The research uses the existing pinned REVM 43.0.3 / interpreter 43.0.2 as the prospective reference. The lab itself uses native `solc` and Python 3.9.6 with the standard library.
- OpenZeppelin Contracts v5.4.0 resolves to `c64a1edb67b6e3f4a15cca8909c9482ad33a02b0`. Retrieved 2026-12-01 from the official repository. This stable 5.x tag provides the vanilla implementation, and the ERC20 and Context `^0.8.20` pragmas and lower-bounded interface pragmas all admit the installed compiler. The [manifest](upstream.json) records every raw URL and SHA-256. The [MIT license](vendor/openzeppelin/LICENSE) and five Solidity source files are stored as received. The closure consists of ERC20, IERC20, IERC20Metadata, Context, and the shared draft-IERC6093 file that ERC20 imports for IERC20Errors. IERC20Metadata reimports IERC20. [Official release](https://github.com/OpenZeppelin/openzeppelin-contracts/releases/tag/v5.4.0)
- Native `/opt/homebrew/bin/solc` reported `0.8.39+commit.ce47f2c8.Darwin.appleclang`. The executable used on this machine had SHA-256 `b1fa42c61f286ac7aea203391fcaced1322a44fc947df22bdfc7b5a63488e550`. [Exact version output](captures/solc-version.txt)

## Reproduce offline

Run from the Ferreth root at the recorded production revision with the lab present and the recorded toolchain available. Use an empty output directory to compare against the captures without overwriting them.

```sh
first_coin_run=$(mktemp -d)
python3 -B -m unittest discover -s research/erc20 -v
python3 -B research/erc20/compile.py "$first_coin_run"
python3 -B research/erc20/inventory.py "$first_coin_run"
cargo build --frozen -p ferreth-compiler --bin ferreth-compiler
python3 -B research/erc20/probe_ferreth.py "$first_coin_run" target/debug/ferreth-compiler
diff -r research/erc20/captures "$first_coin_run"
```

Compilation verifies the vendor manifest and embeds source text in each Standard JSON input. `--no-import-callback` makes solc rely on those inputs. The optional Ferreth probe requires the workspace's already cached Rust dependencies. The specimen, compilation, and inventory are independent of the Rust build.

For Cancun opcode definitions, the decoder uses [EELS at the repository's pinned revision](https://github.com/ethereum/execution-specs/blob/d15ecf40062fcfe20d23b7b5ff1c078bcbe251c3/src/ethereum/forks/cancun/vm/instructions/__init__.py). It spells EELS's `KECCAK` as `KECCAK256` and includes the designated `0xfe INVALID` from [EIP-141](https://eips.ethereum.org/EIPS/eip-141). The full table was compared with the Python AST of that pinned EELS `Ops` enum. All 149 assignments matched after those two adjustments.

## Captures

- Each [profile directory](captures/) contains exact `input.json`, `output.json` and `stderr.txt` from the Standard JSON run. `ferrum-token.json` extracts ABI, selectors, storage layout, diagnostics, and both bytecode objects with opcode listings, source maps, sizes and SHA-256 over decoded bytes. Raw compiler output also retains legacy assembly and generated source entries so source-map IDs can be resolved.
- Each `creation.tsv` and `runtime.tsv` lists decimal byte offsets, hexadecimal opcode and raw immediate bytes, nominal and available instruction lengths, and region. `PUSH0` has no operand. An EOF-truncated PUSH would retain its supplied bytes and report both lengths. The Cancun execution value for a truncated PUSH is right-zero-padded.
- The [inventory summary](captures/inventory.json) gives per-region counts, unknown bytes, PUSH truncation offsets, region boundaries and normalized compiler-listing mismatches. The [consolidated Ferreth table](captures/ferreth-opcodes.tsv) gives counts by profile and region, source-reviewed support, and capability notes. The creation counts include constructor code, separator and embedded runtime. Constructor counts exclude the separator and suffix.
- The [Ferreth admission capture](captures/ferreth-admission.json) preserves CLI results for all eight Solidity bytecode inputs and 64 isolated opcode controls. Each uses a 1,000,000 frame-gas budget and an initially empty stack. Stack-consuming controls prepend the required PUSH1 values.

See the report for what the static regions and counts establish about execution.
