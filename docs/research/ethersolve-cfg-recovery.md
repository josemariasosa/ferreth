# EtherSolve: Control-flow recovery from EVM bytecode

**Status:** Research draft — reading in progress (not an architectural decision)  
**Checkpoint:** [2026-12-22 bitácora](../bitacora/2026/12-22.md#ethersolve-research-checkpoint)  
**Scope:** Ferreth / The Labyrinth  
**Primary source:** Contro et al. [1], arXiv:2103.09113v1  
**Reading position:** Sections I–II, III.A–C; Section IV's research questions and dataset description; initial orientation to III.D only.

## 1. Research objective and method

Study how an existing static analysis tool reconstructs control flow from EVM bytecode, especially when jump targets are computed on the operand stack. Determine which insights might inform Ferreth's understanding of The Labyrinth, without treating a recovered CFG as a correctness certificate or committing to an implementation.

The reading proceeds incrementally through the paper's motivation, research questions, background, algorithm, original contribution, evaluation, conclusions and Ferreth intersection. Notes separate the authors' claims from experimental evidence, our examples, and maintainer hypotheses. The experimental results and full algorithm have not yet been reviewed. No EtherSolve implementation, experiment or benchmark has been reproduced during this session.

Ferreth's baseline, as described by the maintainer, is bounded straight-line EVM-to-RV64 compilation with exact gas metering, an independent final-image verifier and guest-state isolation. The Labyrinth concerns dynamic control flow, target validity, repeated physical PCs and execution bounds. Ferreth does not claim formal verification.

## 2. Motivation and research questions

The paper appeared on 16 March 2021. Its motivation is security analysis of contracts when Solidity source may be unavailable. EVM jump operands reside on the stack, and synthesized internal calls and returns further obscure control-flow recovery [1, §I, pp. 1–2].

The paper's three empirical questions concern (in paraphrase) the tool's operational success across Solidity versions, comparison with other approaches, and the precision of a downstream reentrancy detector [1, §IV, p. 7].

EtherSolve is principally a CFG recovery tool. Its graph may be useful to decompilers and security analyzers, but it does not reconstruct the original Solidity source as its primary objective. The reentrancy detector is an application of the graph, not the core contribution. Nor does the study evaluate which Solidity version produces better static analysis; the range of compiler versions tests the robustness of the tool across code-generation patterns.

The described dataset is a random sample of 1,000 verified contracts from Etherscan, downloaded in June 2020, with unique bytecode hashes [1, §IV.A]. It is not a split between verified and unverified contracts. Source availability, even in this dataset, does not itself supply a complete ground-truth CFG of optimized bytecode.

### Preliminary maintainer hypothesis

EtherSolve may recover common control-flow patterns more accurately than competing tools without guaranteeing exhaustive and exact jump resolution for arbitrary EVM bytecode. This is a hypothesis to test against the method and evaluation, not a finding.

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

The approach has five stages [1, §III.A]. We reviewed the first two; the remainder is the agenda for the next session.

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

The paper previews a forward DFS using symbolic stack states and repetition limits [1, §III.D]. We have not yet examined the exact transfer rules, equality criterion, handling of unresolved values or termination strategy. Those are the immediate reading tasks.

## 5. Evaluation framework and limits of current evidence

An output CFG is not necessarily an accurate one. Our review will distinguish:

- **Operational success:** the tool completes and emits a graph.
- **Precision:** recovered edges correspond to feasible transfers in the defined domain.
- **Coverage:** feasible transfers are not omitted.
- **Downstream usefulness:** a subsequent static analysis benefits from the graph.

Relative to a reference set of feasible edges, a graph may be exact, overapproximated, underapproximated or contain both spurious and missing edges. Agreement among multiple tools is evidence, not an independent proof.

Questions for the evaluation: What is the reference or oracle? How are missing and spurious edges distinguished? Is the dataset representative of compiler-generated code, handwritten bytecode or both? Are timeouts and unresolved targets reflected in the reported success metrics? Which claims are supported by experiments, and which require a stronger argument?

No numerical results or final judgments are recorded at this checkpoint.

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

## 7. Open questions and continuation

- How does EtherSolve represent symbolic stack values? Which EVM operations retain information, and which lose it?
- What happens when a jump operand remains unknown? Are reachable edges ever omitted?
- How does the algorithm distinguish contexts at a shared block and handle repeated states, loops and termination of the analysis?
- Which behaviors are abstracted away: arithmetic, memory, environmental inputs, branch feasibility, exceptional halts and gas?
- What assumptions depend on Solidity code-generation patterns rather than EVM semantics?
- What are the actual empirical results, limitations and comparison baselines?
- Which observations, if any, could inform Ferreth's design without introducing unsound assumptions?
- Separately: which source/target observations and threat model would be necessary for a defensible security-preservation claim?

**Resume at §III.D (paper PDF pp. 4–6), Figure 2, Table I and Algorithm 1.** Read the symbolic operand-stack rules before proceeding to the remaining methodology, original contribution, evaluation and conclusions. Keep authors' claims, evidence and Ferreth interpretations separately labelled.

## Bibliography

1. Filippo Contro, Marco Crosara, Mariano Ceccato, and Mila Dalla Preda. *EtherSolve: Computing an Accurate Control-Flow Graph from Ethereum Bytecode*. arXiv:2103.09113v1, 16 March 2021. [Abstract](https://arxiv.org/abs/2103.09113) · [Paper](https://arxiv.org/pdf/2103.09113).
2. Greg Colvin, Martin Holst Swende, Brooklyn Zelenka, and John Max Skaller. *EIP-7979: Call and Return Opcodes for the EVM*. Created 17 December 2025. [Proposal](https://eips.ethereum.org/EIPS/eip-7979). Related context only; a proposal, not an assumed deployed feature.
3. Carmine Abate et al. *Trace-Relating Compiler Correctness and Secure Compilation*. arXiv:1907.05320, 11 July 2019; revised 23 February 2020 (ESOP 2020). [Abstract and paper](https://arxiv.org/abs/1907.05320). **Must read — pending.**
