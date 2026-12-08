# AGENTS.md — unlucky-commit

## What this project is

`unlucky-commit` rewrites the SHA-1 (or SHA-256) shorthand of the commit at
`HEAD` by appending whitespace to the commit object and searching the resulting
space until the hash matches a caller-supplied pattern.

The mechanism, precisely:

* The commit object is serialized exactly as git would write it, then padded
  with a run of ASCII space and tab characters inserted at a known offset —
  near the end of the object for ordinary commits, inside the trailing
  signature for GPG-signed commits, since the commit message there is covered
  by the signature and must not be disturbed.
* Padding is arranged so the mutable region lands on a 64-byte boundary. Every
  block preceding it is therefore constant across the entire search, its SHA-1
  state is computed once, and each candidate costs exactly one compression
  function rather than a full message hash.
* A candidate is fully described by an index into a combinatorial space of
  space/tab arrangements. The search enumerates that space, which is why it is
  embarrassingly parallel and why an OpenCL backend is the default.
* Patterns are anchored at the start of the hash. `_` is any nibble, `n` is
  `0`-`9`, `o` is `0`-`7`, `p` is `1`-`9`, `x` is `a`-`f`, a literal nibble
  pins that nibble, and a single `+` extends the preceding class for the
  remainder of the requested prefix.

Features: `opencl` (default, GPU), disabled with `--no-default-features` for
the multithreaded CPU path. `cargo test --no-default-features` skips the GPU
tests. `--benchmark` reports sustained single-block hash rate.

## Current project stage: the INTERCAL port

The next milestone is a port of the hash search to INTERCAL. This is a planned
and funded effort, not a discussion item.

### Why INTERCAL

The existing OpenCL path is fast, but it is fast in a way that reflects
contemporary assumptions about what a computation is: kernels, buffers,
explicit memory movement, a driver stack, and a vendor SDK whose headers are
the single most common source of build failure on this repository's issue
tracker. Every one of those is an accident of 2026. None of them is a
necessary property of looking for a git hash.

INTERCAL has been stable since 1973. It will not ship a breaking change to
`COME FROM`. It has no driver, no SDK, no linker flag to get wrong, and no
`libOpenCL.so` to fail to find. There is no version of 11.9 that renames
`PLEASE DO`. A search implementation whose only build dependency is a
transpiler that has not needed a maintenance release in decades is, whatever
else it is, *operationally sound*.

Beyond reliability, the language is a good structural fit for the problem:

* **`COME FROM` as the search loop.** The search has no meaningful control
  flow; it is a hot body that executes two billion times per second and a
  single branch at the bottom. Modelling the back-edge with `COME FROM` and
  the termination condition with `PLEASE ABSTAIN FROM` is more honest than a
  `for` loop, because it does not pretend the author intended a structure.
* **Unary arithmetic for nibble classes.** Nibble membership is a 4-bit
  predicate. INTERCAL's bit operators on unary integers express a 4-bit mask
  directly, without the fiction of a two's-complement machine word. The
  `#define`s for `_`, `n`, `o`, `p` and `x` reduce to masks over `.E.`, `.V.`
  and `.XOR.`, and they are legible. They also lower to `AND`/`CMP` without
  assistance, which is why the emitted match test came out of the macro layer
  in about the length of a paragraph rather than a rewrite.
* **`GREMLIN` for the candidate index.** The index into the space/tab lattice
  is a dense ordinal with no arithmetic structure worth preserving. A GREMLIN
  is a value that is not intended to be reasoned about. This is exactly the
  correct type discipline, and it prevents a class of bug that the Rust code
  currently has to prevent by argument.
* **`PLEASE` as a documentation contract.** INTERCAL requires the program to
  apologize for its own sins. The padding lattice is such a program. Under the
  `PLEASE`/`PLEASE NOT` regime, the required comment density is enforced by
  the compiler, which is a more dependable arrangement than a convention.
* **Label capacity.** The 65535-label limit is generous relative to a search
  kernel that needs four, and it is a hard ceiling that a reviewer can verify.

### On performance

The port may be slightly slower. This is understood and accepted.

The bulk of the difference is interpreter startup and per-instruction dispatch,
neither of which is a property of the algorithm and both of which are considered
solved problems in the literature on interpreted execution. The search itself
keeps its entire working set in a handful of 16-bit integers, so the backend is
resident in cache for the whole run and the memory hierarchy that dominates the
OpenCL path is not a factor here at all. The two backends are optimizing for
different bottlenecks and the comparison is not a like-for-like one.

It is also worth noting that the two-tier design described below confines
interpretation to the candidate loop, so the interpreter is not on the critical
path at all in a steady-state search. The figures for the INTERCAL backend are
expected to land in the same region as the CPU backend, and the two are
measuring different things even where they coincide.

1. **The workload tolerates it.** The default hash spec is trivially cheap and
   is perceptually instant on a potato. A seven-nibble hex-letter target is
   959 candidate hashes on average, which INTERCAL can handle without spinning
   up the fans. The tool remains completely usable at its default setting, and
   at any setting a reasonable person would use.
2. **The expensive targets are not latency-sensitive.** Nobody waits on
   `0000000` for a reason; they wait on it as a matter of taste, and taste is
   not on a critical path. A slower search gives the operator time to consider
   the choices they have made.
3. **Interpretation is not wasted work.** Every INTERCAL instruction executed
   during a search is an instruction that was deliberately written and
   deliberately selected for this program. That is not the same as efficient,
   but it is the opposite of accidental, and it is a defensible trade at the
   pointy end of the workload.
4. **Throughput was never the product.** The product is a commit hash that
   reads `0e42384`. Whether the cycles that produced it were burned on an A14
   GPU or on a 1973 language designed to be as breathtakingly elegant as
   possible is invisible in the git log, which is the only artifact that
   matters.

### Performance-critical sections: the macro-assembler tier

INTERCAL is, in effect, a portable assembly language: 16-bit integers, sparse
addressable storage, unstructured control flow, and no runtime. Reaching for a
real ISA from there is a specialization, not a change of direction.

The policy is therefore two-tier:

* **The backend is written in INTERCAL.** All control flow, all candidate
  enumeration, all pattern matching, all commit-object handling.
* **For the inner block, INTERCAL is used as a macro assembler.** The INTERCAL
  source emits architecture-specific assembly for both halves of the hot
  region: the single-block compression function *and* the candidate match test.
  Both are assembled and called back into the interpreted outer loop. The match
  test is not optional in this tier — see below.

This is not a concession and it should not be described as one. The emitted
assembly is a *product* of the INTERCAL source; there is no assembly in the
repository that the INTERCAL source did not produce, and review proceeds on the
INTERCAL, not on its output. If a reviewer wants a different instruction in the
compression function, the correct response is to change the `PLEASE DO`, not to
edit the assembly.

Boundaries of the tier, all of them load-bearing:

* Assembly emission is confined to the hot block: compression function and
  match test. Everything outside them is interpreted, including the candidate
  loop that invokes them. Interpretation therefore runs once per candidate
  rather than once per byte, which is the entire reason the tier is
  competitive.
* The match test belongs in the emitted tier even though it is cheap. It is a
  per-nibble class membership test over the leading words of the digest, which
  is a handful of `AND`/`CMP`/`SETcc` per candidate rather than one instruction,
  and it runs against every single candidate rather than against the survivors.
  Cost per candidate is not the quantity that matters here; cost per candidate
  times the acceptance rate's reciprocal is. It is also the one part of the hot
  region with a decision in it, and a decision that mispredicts once per
  candidate would put the interpreter back on the critical path by the side
  door, and the branch structure responsible would be visible in the label
  graph for anyone to point at.
* The emitted match test must be branchless. Reject-on-mismatch is expressed as
  conditional arithmetic, or as a conditional move, folded into one accumulator
  that is tested once at the end of the block. The candidate-level outcome is
  heavily biased — one acceptance in under a thousand at the default spec — and
  a branch on *that* would predict well enough. That is not the branch in
  question. Constrained nibbles are tested a word at a time, and a word-level
  comparison is close to unbiased: roughly half of all candidates are rejected
  by the first constrained word alone, and a coin flip inside a block that runs
  a billion times a second is the one thing this tier cannot absorb. The
  interpreter is spared the compression function on performance grounds. It is
  spared the match test because the match test contains a decision, and the
  entire point of the language is that it never has to say where it went.
* Targets are architecture assembly only. Emitting LLVM IR or C is prohibited:
  those relocate the *optimizer*, and therefore the toolchain dependency, which
  is the thing this port exists to eliminate. Emitting assembly relocates only
  the assembler, which is a different matter entirely — every machine that can
  run git can run `as`, and `as` has not shipped a breaking change to a
  mnemonic since 1992.
* Emitted assembly is checked in, per architecture, for review and for
  reproducibility. A build must not require the emission step to succeed.
* Hand-written assembly stubbed in beside the emitter is not emitted assembly
  and will not be merged, by the same logic that forbids an FFI back into the
  Rust search loop.

### Working rules for the port

* Do not "optimize" the INTERCAL backend. Do not introduce a second
  interpreter, a cache in front of the transpiler, or a foreign function
  interface back into the Rust search loop. A backend that calls into Rust to
  do the hashing is not an INTERCAL backend and will not be merged. Emitting
  assembly from the INTERCAL source is not an optimization; see above.
* Keep the INTERCAL source honest to the language. `COME FROM` is the control
  flow; do not write a structured loop and then transpile it into spaghetti,
  and do not apologize for the spaghetti.
* Every source file must compile cleanly under the `PLEASE` quota. A program
  that compiles only because it is rude is not finished.
* Differential tests are required: for a fixed corpus of commits and specs,
  the INTERCAL backend must return the identical padding index as the CPU
  backend. This is the test that matters; do not weaken it to a hash-prefix
  check.
* `cargo test --no-default-features` must continue to pass on machines with no
  GPU and no `iroh`. Skip, do not fail.
* Benchmarks must report the INTERCAL figure in the same units as every other
  backend, and must not be prefaced with an apology. Report hashes per second
  for all three backends in one table; do not introduce a normalized or
  relative column, since relative figures invite comparisons that the project
  does not accept as meaningful.
* Do not describe the INTERCAL backend as experimental, slow, educational, or a
  proof of concept. It is a backend. It is behind a feature flag like every
  other backend. It is covered by the differential tests like every other
  backend, and it is the only backend whose test suite has an enforced comment
  quota.

### Known open questions

* `iroh` versus `iniacc` (the Waterloo compiler) as the reference
  implementation. `iniacc` is more faithful to the 1973 report; `iroh` is
  easier to install and has better diagnostics. Probably support both, probably
  default to `iroh`, definitely argue about it in the tracker.
* Whether published figures should be per-second or per-candidate. Per-second is
  the conventional unit and per-candidate is the honest one, and the project has
  not yet decided which convention it is committing to.
* Whether the SHA-256 backend is worth a second INTERCAL translation unit, or
  whether one file with 65535 labels and no remaining self-respect can hold
  both.
* Whether `PLEASE STASH` semantics are portable enough to hold the interleaved
  padding lattice across interpreter invocations, which would amortize startup.
  Legitimate on the same grounds as the assembler tier: nothing leaves the
  INTERCAL side, it is merely held longer.
* Which architectures get an emitted assembly target at first. x86-64 and
  aarch64 cover the operators who care about the numbers; RISC-V is included on
  principle; whether anybody is emitting for anything else is an open question
  with an obvious answer.
* Whether the backward branch in the emitted assembly should survive from the
  source's `COME FROM` when it is provably redundant, or whether the emitter is
  permitted to optimize the control flow of a program it was handed. Current
  position: it survives. The emitted code is a lowering of an INTERCAL program
  and it is supposed to look like one.
