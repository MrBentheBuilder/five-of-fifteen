# Selecting the largest five of fifteen inputs requires 36 comparators

MrBentheBuilder, Independent Researcher · 28 December 2026

This supplement supports a computer-assisted proof of U₅(15) = U₁₀(15) = 36. A comparator sends the lesser value to its first wire and the greater to its second. Indices start at zero. The designated outputs hold the top values in arbitrary order. No pairing, depth or shape restriction is imposed.

Read **FiveOfFifteen.pdf** for the argument and **FiveOfFifteen.tex** for the typesetting source. The key result is the exclusion of 35. The 36-gate witness is from the [fourteen-input supplement](https://doi.org/10.5281/zenodo.25719366). The main lower bound uses [Tomar](https://doi.org/10.5281/zenodo.23801189) and [Oliveira](https://arxiv.org/abs/2612.27521v1), in particular the latter's four-of-fourteen lower bound. No all-width top-four conjecture is assumed.

## Run the checks

Use a fresh extraction. Python 3.10 or later with assertions enabled suffices for the default check and the saved primary ledger. For computations install stable Rust with its usual linker on a 64-bit machine. All code uses standard libraries. No downloads are made during verification. Full searches are CPU-intensive. Allow several GiB for temporary files and ample free memory. Eight threads and 24 cache bits are the defaults. Cache storage alone is 32 times 2 to the power of the bit count in bytes.

    python -B verify.py
    python -B verify.py --ledger --control
    python -B verify.py --counts --exceptions --first
    python -B verify.py --search --threads 18 --bits 25
    python -B verify.py --original --threads 14 --bits 24

Alternatively run everything with one command.

    python -B verify.py --full --threads 14

The driver works on a temporary copy. A nonzero exit, interruption, exhausted memory, lost file or incomplete ledger is inconclusive. A fifteen-input candidate is grounds to stop and inspect the circuit. The default check only verifies the supplied evidence and witnesses. It cannot substitute for rerunning the computation.

| Option | Work performed |
|---|---|
| default | Check hashes, all root terminal masks, 14- and 15-input witnesses, recorded family counts, B coverage and correspondence with the independent first-step ledger |
| --ledger | Recreate A's input and completion streams and cumulative cache digests, validate each saved memo stream and compare all 85 receipts |
| --control | Decode B keys, compare the two positive chains and all raw triples on one chain, rerun the entire four-pair branch in B without caching |
| --counts | Expand the exceptional lists, verify every representative and recount the serial paths, including the symbolic W ≤ 2 exclusion |
| --exceptions | Recompute the unrestricted exceptional extensions and the ten-input disjointness test by forward simulation |
| --first | Rebuild and independently test the 8-to-9 extensions against every block of B |
| --deep | Compare every width of 20 additional blocks reaching fourteen, with both caches disabled |
| --search | Run B with an empty cache over all 1,333,686 starting IDs and check the completed ledger |
| --original | Run A again over all starting IDs as one job without importing negative entries |
| --full | All the preceding checks, including both complete searches |

The decomposition and replay matter more than the exact cache counts. Search A originally used 85 jobs and sampled completed keys between jobs. Search B used a single process with a different encoding, 18 workers and a fresh table. Neither depends on earlier project exclusion flags. In the presence of cache evictions and concurrent workers, the number of repeated visits changes. The complete coverage, width-nine trials and eligible counts, cache-free controls and absence of width-fifteen trials must reproduce. The exact four-pair control is in u15/replica/newenum/control.log and u15/shared/lead/uncached.log.

## Guide to the evidence

* **release/networks.txt** contains the two witness circuits. **u15/C/seeds.txt** contains the two five-of-fourteen controls. Both controls use 32 gates.
* **u15/shared/lead/index.bin** has 1,333,686 rows, numbered from one. In each 44-byte row the first byte is the number of fresh pairs. Byte 1 is an unused historical flag. Bytes 2 through 15 inclusive encode fourteen gates as 8i+j. The remaining 28 bytes are historical graph data. The second search uses only the gates. The graph checker recomputes the number of sources and the selected side.
* **u15/cores/lead** holds 14 compact lists of exceptional cases. The Rust decompressor in u15/replica/expand.rs writes text lists. Exhaustiveness follows from comparing the verified graphs with the independently computed serial counts. Correctness of the original list generator is unnecessary.
* **u15/replica/newboundary** contains the serial recursion and a graph and multiplicity checker. The main replay uses the weaker symbolic projection in mode w. Mode p is a supplementary check. The optional induction in INDUCTION.md independently tests four-selector lower bounds through 13. It is separate from the required checks and does not establish the external bound at 14.
* **u15/replica/newattack** contains the direct lifting tests, full terminal checks, the graph splicing control and block comparison. AUDIT.md explains the controls. The graphs and rows may repeat, so these extension counts are occurrences.
* **u15/shared** contains A, its ordering and key routines, and original logs. Its included Rust modules are in u15/cores/B. Executables are omitted. The archived executable digests identify the original builds. A new build can have a different digest. The original SQLite snapshot is unnecessary for this replay.
* **u15/replica/newenum** contains B, its audit and control code, and the full run log and receipts. **u15/replica/key.rs** encodes exact graphs and **decode.rs** verifies the encoding by a separate graph matching test. Source order ties can reduce cache hits without affecting correctness.
* The technical reports are time-stamped working accounts of separate checks. The article and the top-level driver specify the final argument and required support files. Some low-level commands in the reports expect already expanded lists. To save those lists outside the temporary driver, compile expand.rs with rustc --edition=2021 -O and pass the input graph and output text paths. For d5.graph and d6.graph use raw5.txt and raw6.txt. For the others keep the stem and change the extension to .txt.

## Scope and attribution

The programs were developed and challenged using AI agents in one workspace. They share the problem reductions, scoring convention and underlying data. The review is computational and internal. No human peer review, proof-assistant verification or priority claim is implied. The two complete searches include no evidence of a 35-gate solution. See the paper for the coverage argument needed to turn that observation into a lower bound.

To typeset the manuscript use `tectonic FiveOfFifteen.tex` in a copy. See NOTICE.md and the license files for reuse terms.
