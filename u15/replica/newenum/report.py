"""Capture a manifest, verify the receipts and prepare the original run record."""
from pathlib import Path
import os,sys,subprocess
import audit
os.chdir(Path(__file__).resolve().parent)
assert sys.flags.optimize==0
if not __debug__:raise RuntimeError("enable assertions")
paths='alt.rs ../key.rs alt.exe ../../shared/lead/index.bin control.tsv control.log full.tsv full.log crosscheck.py crosscheck.log cross.log audit.py report.py'.split()
assert audit.digest("alt.rs")=="93444607dfd153e1ae74e351a3b2859f74afbe50382ba4e9d20ce7993ac4a11e"
assert audit.digest("../key.rs")=="2479cecea3247d1e02ca5a708c1481c8792fcd6d95d82a3e9a29d16562a1ec0c"
assert audit.digest("alt.exe")=="7aea5509ffe1aa9232fb6085f9110484b8b1a889270133bc83e7ad3b48652db9"
assert Path("crosscheck.log").read_text().strip().endswith("PASS")
assert Path("cross.log").read_text().strip().endswith("PASS")
Path("original.sha256").write_text("".join(audit.digest(p)+"  "+p+"\n" for p in paths))
result=subprocess.check_output([sys.executable,"-B","audit.py"],text=True)
print(result)
Path("audit.log").write_text(result)
seconds=float(Path("full.log").read_text().splitlines()[-1].split()[-1])
entries=result.splitlines()[3:11]
assert len(entries)==8 and entries[-1].startswith("total ")
table="\n".join("| "+" | ".join([l.split()[0]]+[f"{int(z):,}" for z in l.split()[1:]])+" |" for l in entries)
note="""# Independent replication of the upward search

Verification supplement. This note covers the search starting at eight inputs. The exceptional families, initial graph list and lower-bound dependencies require their own checks.

## Calculation

I reimplemented the upward search in Rust using the mathematical definitions and shared invariant score. The exact-key encoder in ../key.rs was written separately by the lead. I used the 44-byte index records as the shared starting data. I read only their 14 gate bytes at offsets 2 through 15. No prior completion flags, exclusions, graph keys or saved states were imported. This is an independent implementation of a specified reduction. It shares the reduction and base representatives with the earlier calculation.

The run covered IDs 1 through 1,333,686 once each in 20,839 blocks using 18 workers and a newly allocated cache with 2²⁵ slots. The measured worker interval was @TIME@ seconds. It found zero feasible insertions from fourteen to fifteen, with a trap set before testing canonical eligibility at fifteen. Both the completion log and the per-block receipt ledger passed audit.py. Entries count visits and can include repeated graphs.

| Inputs | Feasible | Canonical | Expanded | Cache hits |
|---:|---:|---:|---:|---:|
@TABLE@

At width nine, the complete feasible and canonical counts are independent of scheduling. The separate program in ../newattack/fresh.rs obtained identical totals and ../newattack/cross.py confirmed agreement on every single block. At later widths, the order of cache fills and evictions affects the multiplicity of visits. Equality of the deeper counts between different runs is not required. Every feasible insertion reaching fifteen would stop the run even if the last added input was ineligible for canonical deletion.

## Implementation

At width eight I complement every bit, swap the two exits at each comparator and work on the 56 rows of weight three. The target is now the four wires numbered zero through three. With one extra low trajectory in these complemented coordinates, the added input must hit a zero and put one in the correct position. Undoing complementation in the emitted circuit gives the required original high trajectory. I restrict its first probe to a raw input. At each later width the tested rows have weight four, and the targets are wires four through eight. The other value of the added input passes straight through the old problem.

I number the segments starting at the raw inputs, followed by two departures per old gate. Each stores a wire number, incoming dependency mask and consumer bit. A tap executes all outstanding prerequisites in topological order. The only ordering obstruction is that its consumer has already run. With no such obstruction, putting its missing prerequisites immediately before each tap always constructs a valid schedule. A repeated tap on the same segment cannot change any row that passed its earlier occurrence. A putative optimum cannot require such a redundant tap.

Each segment carries a bit vector P of rows on which the probe would pass. A second vector G indicates rows where forcing a zero to one at that segment reaches the desired output side. Compute the latter by propagating terminal labels backward through the gate. An extra one travels to the high exit if the other operand is zero, and the low exit otherwise. This holds because all comparators conserve the number of ones and are monotone. Then intersect G with the complement of P. A correct triple a,b,c must satisfy

* P(a) union G(a) covers the whole slice.
* P(b) union G(b) covers P(a).
* G(c) covers P(a) intersect P(b).

These conditions suffice because after a successful hit the new low bit is zero and has no further effect. If two probes suffice, the code aborts on the unintended shorter solution. A segment with empty G cannot supply a useful hit. In the ordinary low step, the sum of the longest incoming high length and remaining high length excludes any segment carrying a high path already at length three. A low insertion would add another high contact there. The program applies no analogous low-length filter.

The score is evaluated on actual child gates. Two raw positions with the same first gate identify a fresh pair. For nine and ten inputs the program stores full gate masks of both routes, and at ten it checks for a disjoint fresh three-contact high. For eleven through fourteen it only needs low lengths. Eligible ties remain accepted.

## Cache safety

A key consists of one nonzero nibble per gate plus a stream of five-bit repeated successor IDs. Within the nibble, the low and high exits are distinguished. Each exit terminates, discovers a new gate, or points to a gate discovered previously. The count of nonzero nibbles gives the gate count k, and k minus the number of discovery tags gives the number of sources. Initialize the list with those sources, then scan exits in order, appending each newly discovered gate. The stream reconstructs the graph exactly, with raw inputs filling missing predecessor slots. For n input wires and m sources, there are 2k−n internal arcs, k−m discovery tags and k−n+m repeats. Since n≤14, k=3n−10 and m≤floor(n/2), there are at most 25 repeats. The representation therefore fits. The compressor asserts the bounds.

Source ordering uses a downstream score with arbitrary tie order. This can give different keys for isomorphic circuits, increasing work. Equal keys always decode to the same graph. A table hash chooses a location, full key equality is required for a hit, and a negative entry is only installed once its recursive search is complete. The table starts empty and every recursive call increases the width. Independent schedules and wire names preserve all future eligibility conditions.

## Adversarial checks and a rejected pilot

The first experimental build attempted to cap the original minimum-prefix length at every low probe. That failed the cache-free four-pair test. It generated just 14,166,724 width-ten insertions instead of 14,244,678. An earlier probe may already have intercepted origins that used to reach a later tap on a low route. I discarded that build and removed every low-prefix filter. The final source was compiled again. The final cache-free control processed all 24,413 four-pair roots, matching the original uncached run at every width, in both feasible and retained counts. The full run started from scratch afterward with the corrected executable. No pilot result entered the global search.

The class counts in control.log compare the same policy with caching disabled, independently of table ordering. The four-pair family produces no fourteen-input states, so this control by itself cannot test the last lift. I therefore used both known 32-gate five-of-fourteen witnesses in ../../C/seeds.txt. The Python script crosscheck.py descends each by a permissible sequence and tests reconstruction. It compiles a temporary observer using the original Rust extension routine, which emits each child before recursion. A separate Python implementation forces each probe directly, simulates the complete remaining suffix with AND and OR, and detects ordering obstructions by forward reachability. It uses neither the reverse derivative nor the saturated-high filter. The two methods agreed on all 771 valid probe triples and their 340 canonical admissions over the 14 parent tests. Every emitted child was also checked directly on the target slice. Each witness was recovered through all six canonical ascents and neither admitted a fifteen-input extension.

These are internal computational checks. They do not constitute a proof-assistant certificate, external peer review, or an independent derivation of all the mathematical prerequisites.

## Replay

Run in u15/replica/newenum using Python with assertions enabled, Rust edition 2021 and a 64-bit host. Preserve line endings in the original files. The executable digest in original.sha256 records the original build, which can differ from a fresh local build. Executables are omitted from the source bundle. The original compiler was rustc 1.100.1. The original executable was built using the flags below and named alt.exe. The stem arguments control the receipt file names. The program creates new files and refuses to overwrite existing receipts.

    python -B audit.py
    python -B crosscheck.py
    rustc --edition=2021 -O -Ctarget-cpu=native -Cpanic=abort alt.rs -o replay.exe
    ./replay.exe 1309274 1333686 18 0 mycontrol > mycontrol.log
    ./replay.exe 1 1333686 18 25 myfull > myfull.log
    python -B audit.py myfull mycontrol
    python -B ../newattack/cross.py myfull.tsv

Use a shell that writes plain ASCII or UTF-8 logs. The original logs were captured using PowerShell 7 Tee-Object. The full run requires roughly one GiB for table storage plus worker and input memory. The receipts contain first and last IDs, elapsed seconds, then seven triples of feasible, canonical and expanded counts in width order. The control's feasible and canonical counts are deterministic. In the main run only the width-nine pair, zero width-fifteen totals, and exact ID coverage are required to agree across replays. The initial records must match the digest checked in audit.py.
"""
Path("REPORT.md").write_text(note.replace("@TIME@",f"{seconds:,.3f}").replace("@TABLE@",table),encoding="utf-8")


