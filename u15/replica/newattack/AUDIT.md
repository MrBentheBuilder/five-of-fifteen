# Adversarial verification of the boundary and insertion rules

This verifier was written for the private replication. It uses the supplied concrete graph lists as candidate representatives. The independent serial-count and orbit calculation in newboundary must establish that those lists cover the families in question. The enumeration here checks the extension claims. It cannot establish list coverage on its own.

## Mathematical checks

A gate has two interchangeable entrants and two ordered exits. On the binary weight-t slice every final wire of a selector is constant. Conversely, a common terminal word of weight t suffices by extending smaller inputs to weight t and reducing larger ones to weight t. Monotonicity gives the selected side, and the binary threshold argument extends this to arbitrary totally ordered values. Swapping outgoing labels of a gate and carrying the permutation forward is free. After all comparisons are oriented in increasing order, the sorted test word forces the top positions to be the last t wires.

**Deletion and the three-comparator step.** This is the first-reuse argument of [Oliveira, Theorem 1](https://arxiv.org/abs/2612.27521v1), specialized to five largest. For n ≥ 9 a wire depending on at most four inputs cannot be terminal. Both assignments on its entire support, all zeros and all ones, extend to weight five. Gates preserve unanimous values. Consequently some gate must reuse an operand. At the earliest such gate each entrant depends on at most two inputs. Pick a reused operand. It came from the low or high exit of a fresh pair. Follow either member through that pair and the same type of exit at the reuse. This exit still depends on at most four inputs, hence must be compared again. There is a minimum or maximum path of length at least three.

Setting its origin to zero on a minimum path or one on a maximum path allows every encountered gate to be bypassed. The other operand proceeds unchanged. On the target slice the minimum ends on the unselected side and the maximum on the selected side. Thus U₅(n) ≥ 3 + min(U₅(n−1),U₄(n−1)). In particular the four-output finite lower bounds for 9 through 14 together with U₅(9)=U₄(9) imply U₅(n) ≥ 3n−10 up to n=15. No assumption about a four-output result at width 15 is needed. The caps on each type of trajectory follow by applying the corresponding deletion to each input separately. The special nine-input low cap uses U₅(8) ≥ 13.

**The minimum projection test.** In a projected four-output problem on k inputs, a live wire has weight equal to the fewest input ones that can make it one, with larger weights truncated to five. Let R,L,V count wires of weight at most one, two, four. The potential Φ=R+L+V is initially 3k. A comparison of weights a≤b produces a high weight a and a low weight between b and min(5,a+b). The lower endpoint follows by monotonicity and the upper endpoint by taking the union of two witnesses. Thus the potential drops by zero or one. At the end each unselected wire has weight five and the four selected wires contribute at most twelve. A completed projection of size 3k−10 has W=b′−3k+Φ≤2 at any prefix length b′. In particular the elementary test in the independent serial program suffices. Replacing each low weight by the capped sum and each high by the minimum recursively gives upper bounds on all weights. Their computed potential is a lower bound, safe for rejecting a state if even this exceeds the limit. The unique zero in the fixed-one simulation follows the high trajectory.

For the stronger tests in the earlier code, equality W=2 forces the final four weights to be one and every remaining gate to drop Φ by one. A wire of weight two or three cannot disappear on this tail. When it meets a nonroot, the smaller weight survives on the high exit. When weight two meets a root, the low has weight two or three. A root against weight three cannot drop Φ. A root merger likewise creates weight two if it drops Φ. This proves W≤1 when L≥5. One implementation uses the weaker L≥6. Both cutoffs are valid.

**Path and orbit pruning.** A gate that sees at most one mixed orientation on the target slice is replaceable by fixed wiring on that slice. Such a gate contradicts optimality. Fixed columns can therefore be omitted. On the remaining w columns of constant row weight h one needs w−h losses of possible ones. For c columns pairwise simultaneously one, their high carriers must merge at least c−h times. A merger cannot eliminate a possible one because both carriers can be lit simultaneously. This proves the clique bound r≥w+c−2h for r remaining gates. Its dual follows by complementing.

The positions reached by all minimum paths are tracked via the maximum contact count, and likewise for maximum paths. An extra unit on fresh-pair highs encodes the smaller high cap there. The maxima encode exactly the possible violations on a future contact, including after merging routes. Two histories with identical target rows up to relabeling and identical active path tags admit the same normalized suffixes. A necessary test based on the actual prefix, such as the projection bound, cannot exclude an admissible suffix of another history having that state. The suffix would also complete the tested prefix. This argument requires that both histories match the remaining budget and any normalization constraints relevant to suffix choice.

The orbit multiplicity e m! (n−2m)! / a uses the nonsource topological-order count e and gate automorphism count a. The initial m disjoint pairs are normalized and the order of the two raw operands at a source is immaterial. Every nonsource receiving a singleton input is assigned a remaining raw label. Once the source and nonsource orders and singleton labels are set, orienting every gate with the lower wire first fixes the serial representation. Equality of the serial representations gives an isomorphism matching the gates in order. Conversely an automorphism transports these choices without changing the serialization. A complete gate order has trivial stabilizer. Thus the division is exact. The new checker obtains a graph code from predecessor ports in parallel layers, independently of the original successor traversal.

**Descent.** The exceptional exclusions have to concern unrestricted lifts. A cache recording failure under a canonical-parent condition alone would be inadequate. The program below uses no such restriction. At width ten, if one three-contact minimum deletion leaves a nine-input parent having a fresh three-contact high, its restoration cannot intercept that high. A high path encountering the inserted low follows the high exit back onto the old route, adding one contact. A fourth contact is impossible. The same reasoning protects the initial pair's other member. For a nine-input parent lacking such a high, the alternative-parent test handles every lift. Conversely deleting a disjoint minimum preserves the high and both fresh operands. No common high chosen at width fifteen is needed.

**Canonical rule and caching.** The score is a function of ordered downstream arcs, hence is invariant under renaming and reordering independent gates. Every nonempty eligible set retains all score minima. One admissible descending sequence therefore exists whenever a solution exists. This argument depends on searching every eight-input class. It would be invalid for a claim that an individually pruned branch is impossible without the canonical rule. Downstream admissibility depends only on a child and its added input. The new packed graph code can distinguish different orders inside a source tie. This may lose reuse. Equality still gives an isomorphism, since the nibble count gives the number k of gates and k minus the number of first-visit tags gives the source count. The remaining tags and five-bit repeat targets decode all ordered exits. There are k+m−n repeats, at most 25 at width fourteen. No input can be isolated since its value would vary at a terminal. Exact key comparison and postorder insertion suffice even with concurrent eviction.

## Independent exceptional-family run

The program challenge.rs imports no comparator code. It computes a target word by simulation. For each segment of the old circuit it forces a one there, executes the complete suffix, and records the rows in which a zero changed to one but some unselected wire became lit. On every successful low lift, the added input starts at zero or one. In the first case all old wires are unchanged. In the second it encounters old weight four and changes just the first probed zero to one. Thereafter the added path is zero, leaving the old computation alone. A repeated probe on an uninterrupted old segment can never be the first such change and is redundant in a minimum-size selector.

For each pair of distinct segments, placing the first probe before the second requires the second consumer not to precede or equal the first producer. These pairwise conditions suffice for a totally ordered triple. Execute only the unexecuted prerequisites of each segment successively. None can consume a future segment by the pairwise condition. The actual child is built and simulated on its entire weight-five slice, independently of the successful first-hit test. At ten inputs the alternative-parent routine traces both extreme paths forward from every input. At larger widths all valid lifts are extended recursively, with no cache, canonical choice, or high-saturation filter.

The following figures count occurrences in the supplied lists, including isomorphic presentations. They are not distinct graph counts.

| Nine-input list | Rows | Valid lifts | Fresh high and disjoint low |
|---|---:|---:|---:|
| a9m1 | 485,408 | 4,010,964 | 3,960,152 |
| a9m2 | 4,484,136 | 26,416,082 | 26,125,097 |
| a9m3 | 2,451,395 | 13,452,354 | 12,914,323 |
| a9m4 | 45,337 | 726,334 | 593,236 |
| All | 7,466,276 | 44,605,734 | 43,592,808 |

No valid lift had a fresh high of length three without a disjoint minimum of length three.

| Starting family | Width 10 | Width 11 | Width 12 | Width 13 | Width 14 |
|---|---:|---:|---:|---:|---:|
| n10m4 | 7,068 | 18,138 | 100,692 | 0 | 0 |
| n10m5 | 1,552 | 3,296 | 230,094 | 0 | 0 |
| n11m4 | | 72 | 0 | 0 | 0 |
| raw5 | | | 116,456 | 0 | 0 |
| raw6 | | | 313,328 | 0 | 0 |
| a10m1 | 11,551 | 2,370 | 0 | 0 | 0 |
| a10m2 | 33,818 | 29,546 | 126,168 | 0 | 0 |
| a10m3 | 78,200 | 222,728 | 1,375,366 | 7,340 | 0 |
| a10m4 | 161,750 | 1,430,782 | 1,278,494 | 0 | 0 |
| a10m5 | 1,552 | 0 | 0 | 0 | 0 |

The first five families have no three-contact minimum. The last five have no fresh three-contact maximum. Columns start at the listed family width. Families may intersect. The only one reaching width thirteen produced 7,340 occurrences, all dead at the next step.

## Other independent controls

The script terminals.py checks the exact output mask 240 on all 70 target inputs of every starting class. Its scalar compare-and-swap loop checks each binary input of the fourteen- and fifteen-wire upper witnesses.

The program fresh.rs independently checks every fresh high insertion from every eight-wire record. It computes forced-zero suffixes, explicitly splices three new comparator vertices into the port graph, and tests acyclicity by Kahn's algorithm. It simulates all 126 target words of every valid child. It derives eligibility from source gates and high-successor lengths. This gives 262,515,327 feasible and 175,133,534 retained occurrences. The script cross.py requires equality with the second engine separately on each of 20,839 consecutive input blocks. Aggregate agreement alone would be insufficient for this check.

The additional brute.py and brute.rs control checks one reversible chain descending from the fourteen-wire witness. An instrumented temporary build of the second engine records its candidate triples before canonical choice. The reference constructs every ordered triple including repeated taps, resolves segment identifiers directly, and topologically schedules gates by repeated scans. Every acyclic candidate is tested by direct simulation of weight-five words until a violation or success. At width eight there are 374 successful high triples in this fixture, 244 beginning at raw inputs. Only the latter are in the required domain. At widths nine through fourteen the direct low successes number 17, 6, 23, 18, 26 and 0. The entire triple sets match. These seven parent fixtures are controls, separate from the global search.

## Replay

Use the supplement's verification entry point for expanded input lists and the full logs. The individual commands below assume expanded lists in the indicated directory and a stable Rust compiler and Python with assertions enabled. Working directory is u15/replica/newattack.

    python -B terminals.py
    rustc --edition=2021 -O -Ctarget-cpu=native challenge.rs -o challenge.exe
    ./challenge.exe ../../cores/lead
    rustc --edition=2021 -O -Ctarget-cpu=native fresh.rs -o fresh.exe
    ./fresh.exe
    python -B cross.py
    python -B brute.py

The automated review does not substitute for human peer review or a formal proof. The implementations share the mathematical reductions and inputs. I found no mathematical counterexample or result-changing program defect in the reviewed tests.
