# EtherSolve: Control-flow recovery from EVM bytecode

**Status:** Paper reading complete — 2026-12-26; external research, architecture pending  
**Checkpoint:** [2026-12-22 bitácora](../../bitacora/2026/12-22.md#ethersolve-research-checkpoint)  
**Scope:** Ferreth / The Labyrinth  
**Primary source:** Contro et al. [1], arXiv:2103.09113v1  
**Reading history:** December 22 covered Sections I–II, III.A–C and the evaluation setup. December 26 completed the remaining sections. [Closure bitácora](../../bitacora/2026/12-26.md).

## 1. Research objective and method

Study how an existing static analysis tool reconstructs control flow from EVM bytecode, especially when jump targets are computed on the operand stack. Determine which insights might inform Ferreth's understanding of The Labyrinth, without treating a recovered CFG as a correctness certificate or committing to an implementation.

The reading proceeds incrementally through the paper's motivation, research questions, background, algorithm, original contribution, evaluation, conclusions and Ferreth intersection. Notes separate the authors' claims from experimental evidence, our examples, and maintainer hypotheses. The December 26 closure reviews the full algorithm and evaluation and records a local FerrumToken experiment below. The original paper benchmark was not reproduced.

Ferreth's baseline, as described by the maintainer, is bounded straight-line EVM-to-RV64 compilation with exact gas metering, an independent final-image verifier and guest-state isolation. The Labyrinth concerns dynamic control flow, target validity, repeated physical PCs and execution bounds. Ferreth does not claim formal verification.

## 2. Motivation and research questions

The paper appeared on 16 March 2021. Its motivation is security analysis of contracts when Solidity source may be unavailable. EVM jump operands reside on the stack, and synthesized internal calls and returns further obscure control-flow recovery [1, §I, pp. 1–2].

The paper's three empirical questions concern (in paraphrase) the tool's operational success across Solidity versions, comparison with other approaches, and the precision of a downstream reentrancy detector [1, §IV, p. 7].

EtherSolve is principally a CFG recovery tool. Its graph may be useful to decompilers and security analyzers, but it does not reconstruct the original Solidity source as its primary objective. The reentrancy detector is an application of the graph, not the core contribution. Nor does the study evaluate which Solidity version produces better static analysis; the range of compiler versions tests the robustness of the tool across code-generation patterns.

The described dataset is a random sample of 1,000 verified contracts from Etherscan, downloaded in June 2020, with unique bytecode hashes [1, §IV.A]. It is not a split between verified and unverified contracts. Source availability, even in this dataset, does not itself supply a complete ground-truth CFG of optimized bytecode.

### Preliminary maintainer hypothesis

EtherSolve may recover common control-flow patterns more accurately than competing tools without guaranteeing exhaustive and exact jump resolution for arbitrary EVM bytecode. The December 26 review supports this interpretation within the limits of the published evaluation and the local compatibility experiment.

## 3. Shared vocabulary

Adopt the following established compiler-theory terms for future Labyrinth discussions. They are not inventions of EtherSolve.

| Term | Meaning |
| --- | --- |
| Basic block | A maximal straight-line sequence with a single entry and no internal normal-control-flow branching. Exceptional halting is considered separately. |
| Control-flow graph (CFG) | Directed graph whose nodes represent basic blocks and whose edges represent potential transfers of control. |
| Indirect control flow | A transfer whose destination is determined by a computed value, rather than solely by an instruction immediate. |
| Data-flow dependency | Dependence of an instruction on values produced by earlier computation. |
| Path sensitivity | Distinguishing analysis states according to the execution paths that produce them. |
| State-space exploration | Exploration of computational states, not merely the locations of instructions. |
| Path explosion | Rapid growth of potentially distinct execution paths as branches accumulate. |

Ferreth's current supported straight-line EVM execution domain is conceptually equivalent to single-basic-block execution. This is a statement about EVM-level flow, not about the absence of RV64 branches in generated gas, stack or memory checks.

The distinction matters: a legal jump destination is not necessarily reachable; a reachable destination is not necessarily reachable from every jump site; and a CFG edge is not proof that a particular execution will traverse it.

### Maintainer's maze analogy

A rat may return to the same intersection yet take a different exit because its preceding history produced a different state. Similarly, the same EVM PC may be reached with different operand stacks. Knowing every preceding step is not inherently necessary if the relevant state can be inferred, but knowing the PC alone does not determine the next transition.

Our example (not a specimen from the paper):

```text
PC  Instruction
00  PUSH1 0x05
02  PUSH1 0x07
04  JUMP
05  JUMPDEST
06  STOP
07  JUMPDEST
08  JUMP
```

Bytecode: `0x60056007565b005b56`.

The first jump consumes `0x07`. The second jump consumes the surviving `0x05` return address. This illustrates how a synthesized internal return can be resolved from stack context, even without a dedicated internal-return opcode.

## 4. Methodology: checkpoint before symbolic execution

The approach has five stages [1, §III.A]. The December 22 checkpoint covered the first two; the December 26 closure addresses the remainder.

1. Parse bytecode and recognize compiler metadata.
2. Identify blocks and resolve straightforward jump edges.
3. Symbolically execute the stack to resolve harder jump edges.
4. Separate static data.
5. Annotate the resulting CFG.

### Parsing and block identification

The first phase resembles Ferreth's decoder conceptually: identify instructions, immediates and original byte offsets. EtherSolve also recognizes and removes compiler metadata; this is an analysis-specific operation whose validity as a transformation of executable EVM bytes must not be assumed.

The second phase identifies basic blocks and constructs a partial graph. The paper distinguishes *pushed jumps*, whose targets can be read from immediately preceding PUSH operands, from *orphan jumps*, which require more stack reasoning [1, §III.B–C, p. 4]. Target validity, exceptional halts, and branch feasibility are separate questions from syntactic target recovery.

Our additional example:

```text
00  PUSH1 0x04
02  JUMP
03  STOP
04  JUMPDEST
05  STOP
```

Bytecode: `0x600456005b00`.

The graph includes an ordinary edge from block `0x00` to block `0x04`; block `0x03` is unreachable from the entry in this example. It has no predecessor here.

### Forward versus backward exploration

The maintainer proposed flooding a maze to explore all paths, and reasoning backwards from possible destinations. These correspond broadly to graph traversal/state-space exploration and backward analysis (including backward slicing), respectively.

A forward traversal of a fixed graph is not the same as recovering that graph from computed destinations. A PC visited once is not necessarily exhausted: a subsequent visit may bring a different stack. Backward reasoning can isolate computations that influence a target, but may itself rely on unresolved control-flow relationships.

For a fixed finite frame-gas bound and fixed input domain, finiteness should not be confused with practical enumerability. Even successive independent binary decisions produce up to 2^n paths before considering other state. We must not infer general impossibility solely from combinatorial growth.

### Symbolic execution and bounded exploration (December 26)

The abstraction retains pushed constants and unknown values. PUSH, DUP, SWAP and POP preserve or rearrange known values; AND can calculate a result from two known operands. Other operations consume and produce entries according to their stack effects, with unknown results. Arithmetic such as ADD can therefore erase a computable jump destination. The return-address example above works because the surviving constant is preserved. A destination calculated via ADD may be lost even though both operands are known.

DFS starts with the entry block and an empty stack. For each state, interpret the block, inspect the destination before consuming a terminal JUMP, and follow that context's recovered target. Conditional successors already in the partial graph are explored without a general feasibility proof. Repeated edges with equivalent abstract stacks are skipped. Comparing only a bounded stack suffix reduces work but can merge contexts that differ in depth or in a buried return address later exposed by POP. [1, §III.D, Table I and Algorithm 1]

At the inspected local revision, the stack implementation uses a 48-entry suffix when necessary, shrinking it for deeper stacks beginning at 300 entries. CFG traversal also has a depth limit of 1,000 and a block-visit limit of 200,000. Unresolved unconditional targets are reported without enumerating every legal destination. Dynamic conditional targets are not generally resolved by the orphan-JUMP pass. These choices can lose edges; following both conditional branches can also introduce infeasible edges. The abstraction does not model complete memory, gas, environment or exceptional behavior. This is a source-derived assessment of the installed tool, not a claim about every release.

### Static data and decoration

The paper uses Solidity's INVALID separator and disconnected-block heuristics to remove suspected data, and compiler patterns to annotate dispatch and fallback blocks and add a synthetic exit. [1, §III.E–G] A Cancun INVALID instruction halts exceptionally if executed. It does not declare the rest of the bytecode non-executable. A later instruction-boundary JUMPDEST can be a valid destination, and CODECOPY and CODESIZE observe the original bytes. Ferreth must preserve these semantics, including metadata and code/data bytes where observable. Compiler conventions may guide research hypotheses but cannot define EVM semantics.

## 5. Evaluation framework and limits of current evidence

An output CFG is not necessarily an accurate one. The review distinguishes:

- **Operational success:** the tool completes and emits a graph.
- **Precision:** recovered edges correspond to feasible transfers in the defined domain.
- **Coverage:** feasible transfers are not omitted.
- **Downstream usefulness:** a subsequent static analysis benefits from the graph.

Relative to a reference set of feasible edges, a graph may be exact, overapproximated, underapproximated or contain both spurious and missing edges. Agreement among multiple tools is evidence, not an independent proof.

Questions for the evaluation: What is the reference or oracle? How are missing and spurious edges distinguished? Is the dataset representative of compiler-generated code, handwritten bytecode or both? Are timeouts and unresolved targets reflected in the reported success metrics? Which claims are supported by experiments, and which require a stronger argument?

In §IV.C–E and Table II, the authors report 997/1,000 contracts analyzed without critical errors (99.7%). Comparison tools produced nonempty graphs or traces for 212 (EthIR), 504 (Octopus), 997 (Mythril), 978 (Vandal) and 951 (Gigahorse) contracts. They compared node/edge counts, inspected selected disagreements and evaluated a reentrancy detector on a separate vulnerability-injection benchmark. Table IV reports 26 detections per sample against 26.86 injected vulnerabilities on average. The authors also report detection of all 42 individual injection snippets. Section IV.F acknowledges missed edges in some complex contracts. Those comparisons support practical usefulness on the sampled compiler-generated inputs. They do not supply an exhaustive feasible-edge oracle. Counts alone cannot establish exactness; even the paper's static-data metric uses EtherSolve's own offsets as a baseline. The evaluation does not establish exhaustive and exact CFG reconstruction for arbitrary EVM bytecode.

The local FerrumToken experiment illustrates that graph emission and even zero reported jump errors can coexist with substantial missing code.

## 6. Ferreth intersection and guardrails

| Insight | Relevance | Guardrail |
| --- | --- | --- |
| CFG and basic blocks | Shared language for the transition beyond straight-line execution. | Terminology adoption is not an implementation decision. |
| Dynamic targets | Stack-dependent EVM control transfers are central to The Labyrinth. | A precomputed edge set must not silently exclude valid behavior. |
| State-space exploration | Repeated visits to an EVM PC may have different states; the corresponding RV64 execution may revisit physical PCs. | The source-level graph alone does not establish a target execution bound. |
| Code/data distinction | Parsing strategies are relevant to decoding and byte offsets. | Compiler heuristics must not change the semantics of arbitrary accepted bytecode. |
| CFG recovery | May help reason about bytecode structure. | Security-analysis usefulness does not establish semantics-preserving compilation. |

The EIP-7979 proposal, created on 17 December 2025, addresses related issues through explicit internal call/return opcodes and a separate protected return stack [2]. It does not remove every dynamic jump. Nearly five years separate the EtherSolve preprint from this proposal. This is a later architectural response to a related problem, not part of the 2021 paper or a dependency of Ferreth.

### Compiler correctness versus secure compilation — independent research thread

Maintainer observation: an RV64 translation could preserve expected EVM behavior for the tested execution context, while introducing target-level security risks outside that context. Two failures must be distinguished:

1. Incorrect translation: the compiled program does not preserve the intended source semantics.
2. Security failure: the compiled program violates a relevant protection under a target-level adversarial context, despite ordinary semantic agreement.

This distinction is conditional on the defined observations, guarantees and threat model. If a correctness specification already includes the security-relevant behaviors and adversarial contexts, the two notions need not be separate.

Examples of relevant properties include guest-state and host-state isolation, memory boundaries, code/data integrity, control-flow integrity and the visibility of target-level observations. Ferreth's existing verifier and guest-state isolation motivate these questions; they do not establish a general secure-compilation guarantee.

**Must-read follow-up:** Abate et al., *Trace-Relating Compiler Correctness and Secure Compilation* [3], first posted in 2019, revised for ESOP 2020. The abstract connects compiler correctness across different observation domains with secure compilation under adversarial linked contexts. Full reading is deferred to a separate session. Do not assert that its formal results have been reviewed.

Ferreth's primary responsibility is semantics-preserving translation of the accepted EVM program, including its existing vulnerable behavior. Correcting vulnerabilities in input programs is a separate security-analysis or source-maintenance task. Dynamic jumps can in principle be compiled by evaluating the original stack destination at runtime and validating it against legal EVM instruction-boundary JUMPDESTs, then mapping it to target code. A complete static destination set is unnecessary for that conceptual approach. The target representation, verifier, gas accounting and execution bounds remain architectural questions. Comparing EVM basic blocks with their RV64 expansions could be a valuable future research exercise, with no architectural requirement implied.

See also the existing [EIP-7979 reading note](../eip-7979.md).

## 7. Open questions and continuation

The December 22 reading questions are addressed in sections 4–5. The Labyrinth still needs to establish how to validate dynamic targets, maintain EVM-to-RV64 PC correspondence, preserve gas and exceptional behavior, and justify bounds when target instructions are revisited. The source/target observation domains and adversarial threat model for secure compilation remain open. No architecture is adopted here.

## 8. FerrumToken runtime CFG experiment — 2026-12-26

**Outcome: SVG emission succeeded; CFG validation failed.** [Raw EtherSolve SVG (incomplete, profile A)](ferrum-token-runtime.svg). This artifact records the tool's behavior on unchanged Cancun bytecode. It is not a reliable control-flow map.

### Specimen and provenance

The existing [FerrumToken.sol](../../../research/erc20/FerrumToken.sol) inherits OpenZeppelin Contracts v5.4.0 (`c64a1edb67b6e3f4a15cca8909c9482ad33a02b0`), sets Ferrum/FER, and mints one million tokens with 18 decimals. It is the pinned capability-driven ERC-20 specimen for [The First Coin (RF-036)](../../research/the-first-coin.md). Its [laboratory](../../../research/erc20/README.md) already bundles offline sources, manifest, compiler settings and captures. Keep this location as the reusable specimen; reference it from subsequent experiments and identify profiles explicitly. No duplicate or relocation is required.

The captures were generated by native `solc 0.8.39+commit.ce47f2c8.Darwin.appleclang` (also observed installed today), with Cancun, `metadata.appendCBOR: false`, `metadata.bytecodeHash: none`. The original report explicitly leaves the canonical compilation profile undecided. Profile A (legacy pipeline, optimizer disabled) is the baseline selected for the single SVG. The other exact captures were checked and tried via JSON, with original settings intact. A/C have optimization disabled and omit runs; B/D enable it with 200 runs. A/B have `viaIR: false`, C/D `viaIR: true`.

SHA-256 values below are over decoded bytes, verified directly from each tracked `ferrum-token.json`. Creation is `evm.bytecode.object` (init code plus embedded runtime); runtime is `evm.deployedBytecode.object` (deployed program). No recompilation was required.

| Profile | Creation size / SHA-256 | Runtime size / SHA-256 | Runtime PUSH0 count |
| --- | --- | --- | ---: |
| [A](../../../research/erc20/captures/A/ferrum-token.json) | 5937 / `1d0a03263981cea8d2c85c0132c2126d4f6fb5ae47600a6970df86c8b4123aa6` | 3500 / `fb13f18151f808b49aa87633781c83646da17811fee5c96902785a91cdac394c` | 104 |
| [B](../../../research/erc20/captures/B/ferrum-token.json) | 2906 / `9b256733bbfa4b996b6e5f48a522225380947536cd2de4ab1e966da268a44755` | 1710 / `13e821704fd2f97fb3b37ab7da8f9f1d4540b6bea6ec605d05e27f30b70abc54` | 50 |
| [C](../../../research/erc20/captures/C/ferrum-token.json) | 5395 / `51fb53ddd2af4f391b25f5063621f488a1e48084e31193e1596033c05fa1791b` | 3256 / `27ef8c97f15718d9997becf4224d720cc44fc653e0777c1c3643fd4aff584a7a` | 68 |
| [D](../../../research/erc20/captures/D/ferrum-token.json) | 2451 / `c4cf1a08c50c4b22154276d773004d3c9fa8d48b681ee86b8805f6208761f5ae` | 1488 / `b7e46e85cb479d7fae713b35cac846973580b822a43336643e045df9092547e8` | 58 |

### Tools and reproduction

EtherSolve CLI version `1.0`, local Git HEAD `59fe4412f7230d9ee1047b25fbcf30b63cb89488` (clean tracked worktree), JAR SHA-256 `77fd261027958953fbaae7406c088e9670faf4ae58a99c684ca8709aea4c6775`. Graphviz 16.1.2 (`20261121.0218`), Homebrew OpenJDK 11.0.33.1. The system Java launcher could not locate a runtime, so the installed Homebrew executable was used directly. Reproduce from the Ferreth root:

```sh
java_bin=/opt/homebrew/opt/openjdk@11/bin/java
jar="$HOME/eth/EtherSolve/artifact/EtherSolve.jar"
git -C "$HOME/eth/EtherSolve" rev-parse HEAD
shasum -a 256 "$jar"
"$java_bin" -jar "$jar" --help
"$java_bin" -jar "$jar" --version
solc --version
dot -V
run_dir=$(mktemp -d)
python3 - "$run_dir" <<'PYCODE'
import json, hashlib, pathlib, sys
out = pathlib.Path(sys.argv[1])
for profile in "ABCD":
    artifact = json.loads(pathlib.Path(f"research/erc20/captures/{profile}/ferrum-token.json").read_text())
    for kind in ("runtime", "creation"):
        obj = artifact[kind]
        data = bytes.fromhex(obj["bytecode"])
        assert len(data) == obj["size_bytes"]
        assert hashlib.sha256(data).hexdigest() == obj["sha256"]
    (out / f"{profile}.hex").write_text(artifact["runtime"]["bytecode"])
PYCODE
cd "$run_dir"
"$java_bin" -jar "$jar" --runtime --svg --output=A.svg A.hex
for profile in A B C D; do
    "$java_bin" -jar "$jar" --runtime --json --output="$profile.json" "$profile.hex"
    echo "$profile exit=$?"
done
python3 - <<'PYCODE'
import json, xml.etree.ElementTree as ET
from pathlib import Path
root = ET.parse("A.svg").getroot()
assert root.tag == "{http://www.w3.org/2000/svg}svg"
for kind in ("node", "edge"):
    print(kind, sum(e.get("class") == kind for e in root.iter()))
for profile in "ABC":
    result = json.loads(Path(f"{profile}.json").read_text())
    cfg = result["runtimeCfg"]
    assert result["binarySource"] == Path(f"{profile}.hex").read_text()
    print(profile, len(cfg["nodes"]), sum(len(s["to"]) for s in cfg["successors"]),
          len(cfg["remainingData"]) // 2, cfg["buildReport"])
PYCODE
```

### Observations and limitations

| Profile | JSON result | Nodes (including synthetic exit) | Edges | Reported remaining bytes | Root warning |
| --- | --- | ---: | ---: | ---: | --- |
| A | emitted | 19 | 30 | 3,353 | 4 roots |
| B | emitted | 21 | 32 | 1,564 | 6 roots |
| C | emitted | 170 | 196 | 2,073 | 78 roots |
| D | exit 1, `The bytecode is not a valid Solidity contract` | — | — | — | — |

A/B/C JSON reports have one multiple-root warning each and zero direct/orphan jump, depth, stack, block-limit and critical errors. The primary A SVG and JSON commands emitted output with empty stdout/stderr. The SVG is well-formed XML with the SVG namespace, 28 rendered node groups and 30 edge groups. The rendered node count differs from the JSON node count. SHA-256 `8352d70df7337791cd38d6e70b7ab0f9afe71837277ac60733e75b5318630186`. XML validity establishes only the format. The A JSON retains the exact input but reports the entire suffix beginning at byte 147 as remaining data (3,353 of 3,500 bytes). At decimal PC 12, its block contains `bytecodeHex: "5f"` and `parsedOpcodes: "12: INVALID"`. The captured Cancun listing identifies PUSH0 there. The graph consequently terminates valid execution paths prematurely.

Source inspection at the pinned EtherSolve revision explains the mismatch. `Core/src/main/java/parseTree/BytecodeParser.java` has no 0x5f (PUSH0) or 0x5e (MCOPY) case; unsupported bytes become `InvalidOpcode`. `InvalidOpcode` reports no stack inputs or outputs, and `CfgBuilder` treats INVALID as a block delimiter. Its remaining-data and orphan-block removal can then discard valid code. All four runtime images use PUSH0 and MCOPY. The D rejection is recorded as a CLI observation; its precise cause was not isolated. The SVG is retained as failure evidence. No EtherSolve patch or compiler-profile change was applied, and no graph completeness, vulnerability detection, Ferreth execution or formal verification was established.

## Bibliography

1. Filippo Contro, Marco Crosara, Mariano Ceccato, and Mila Dalla Preda. *EtherSolve: Computing an Accurate Control-Flow Graph from Ethereum Bytecode*. arXiv:2103.09113v1, 16 March 2021. [Abstract](https://arxiv.org/abs/2103.09113) · [Paper](https://arxiv.org/pdf/2103.09113).
2. Greg Colvin, Martin Holst Swende, Brooklyn Zelenka, and John Max Skaller. *EIP-7979: Call and Return Opcodes for the EVM*. Created 17 December 2025. [Proposal](https://eips.ethereum.org/EIPS/eip-7979). Related context only; a proposal, not an assumed deployed feature.
3. Carmine Abate et al. *Trace-Relating Compiler Correctness and Secure Compilation*. arXiv:1907.05320, 11 July 2019; revised 23 February 2020 (ESOP 2020). [Abstract and paper](https://arxiv.org/abs/1907.05320). **Must read — pending.**
