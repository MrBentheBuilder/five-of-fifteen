# Independent check of the finite reduction

I tested the prerequisites of the global network search. These checks cover the serial counts, the exact files used as inputs for lifting, and the exclusions for networks with only short minimum paths. The actual lifting tests have separate implementations. I used the earlier proof notes and input data. The two programs here do not call earlier implementations or load previously computed counts during enumeration.

## Running the checks

Run in this directory with Python 3.10+ (assertions enabled), stable Rust edition 2021, and a 64-bit machine. Use a fresh extraction. Regenerate the exceptional text lists from the compact graph data first, unless the lists are already present. The usual input locations are ../../cores/lead and ../../shared/lead/index.bin.

    python -B boundary.py
    python -B boundary.py --elementary
    python -B boundary.py --verify-logs --elementary

The first command recreates the main counts and family checks. The second repeats them with an additional, more expensive cross-check using only the weaker potential inequality. Both overwrite working logs and recompile the Rust programs. The third reads existing logs instead. Optional arguments --inputs DIR and --index PATH let the user supply another directory of exceptional text files and a file named index.bin. The recorded elementary.log was obtained in a separate run of the same search before removing an unused pilot mode and formatting the source.

## Serial counts from first principles

The program count.rs fixes the number m of disjoint initial comparisons. Comparisons of two previously untouched inputs can all be moved first. The remaining schedule has no further such comparison. Relabel each pair in its order of execution. At every later step one orientation suffices by renaming the two outputs and all later references to them. A comparison that never sees one of the mixed orientations is a fixed permutation or identity on the target slice and contradicts optimality.

The search retains distinct binary words of the target weight with constant columns suppressed. It uses the original positions while expanding each state. For purposes of lookup it permutes the columns by their trajectory labels, population counts and indices. A complete key contains the remaining comparator budget, the active width, all reordered trajectory labels and the sorted words in the new coordinates. Exact equality of this key gives identical continuation counts. A change of orientation merely renames exits and gives the corresponding continuation at the new labeling. This argument does not require a unique canonical labeling of the support.

At each comparison the two maxima of the low and high path lengths are updated independently. A path that has reached its allowed length must exit on a constant column. An untouched wire has both initial labels. To prohibit a three-contact maximum at a fresh pair, I charge the initial high of each such pair one extra virtual contact. There is no need to track which individual origin within a merged path incurred it.

Every active column must become constant. A gate can fix at most one new one and at most one new zero, or merge at most two rows into one. For an additional bound, start with any family of c columns every pair of which is simultaneously one somewhere. Follow their high trajectories. At least c−h mergers are needed when h final ones remain among w active wires. At a merger both inputs are simultaneously one on some row by persistence along high trajectories. It cannot give a fixed zero, so at least w−h other gates are needed. The dual case uses co-occurring zeros.

The resulting counts use the following run modes.

| Mode | Target and budget | Additional restriction |
|---|---|---|
| e8 | Four of eight, 14 | None |
| b8 | Five of eight, 12 | None |
| f9, f10 | Five of n, 3n−10 | No three-contact maximum beginning with two raw inputs |
| s10 to s13 | Five of n, 3n−10 | All minimum paths have at most two contacts |
| p10 to p15 | As in s | Also use symbolic projected weights |
| w10 to w15 | As in s | Use only the weaker symbolic inequality |
| r10 to r15 | Five of n, 3n−11 | Both extremes have at most two contacts |

The r cases are consequences of lower bounds at the preceding width, so they require the four-selector bounds by induction. Duality identifies five of nine with four of nine. All r searches terminate at the initial matching, consistent with the first reuse argument.

## Direct symbolic projection

Fix a raw input x to one. In the remaining four-selector problem, use a symbolic weight 0 on its carrier, and start all other weights at 1. At each gate set the high weight to the smaller incoming weight and the low weight to the sum capped at 5. An incoming zero moves up and leaves the other weight unchanged on the low exit. Positive weights are upper bounds on the actual minimum number of other ones needed to light a wire, truncated at 5. This follows by taking a union of witnesses for the AND exit. Witness overlap only makes the true weight smaller. This recurrence uses no earlier projected-weight data or conditioned truth tables.

Give symbolic weights 1, 2, 3, 4 and 5 the respective potential 3, 2, 1, 1 and 0. Omit the carrier. Adding the smaller of two positive weights to the larger can cross at most one threshold. Thus each non-bypassed gate lowers total potential P by at most one. For k=n−1 remaining inputs and b non-bypassed gates so far, W=b−3k+P never decreases. All unselected terminals have true and hence symbolic weight 5, since they are zero on all four-one inputs. Final potential is at most 12. If the high path of x ends at three contacts the projected budget is 3k−10, forcing W≤2 throughout. This test applies already when a carrier has reached two contacts and remains variable on the target slice.

The p runs use one more observation. At W=2 the final four selected outputs must all have weight one and every remaining gate must decrease potential. The last weight 2 or 3 could not disappear in that tail. With another nonroot its high exit still has weight 2 or 3. Against a root, 2 becomes 3 and 3 becomes 4 without decreasing the potential in the latter case. Two roots would generate a 2. So while six or more positive weights are at most 2, W=2 is impossible. The w runs omit this additional observation entirely.

Memoization does not store these symbolic weights. Any valid continuation of another prefix with the same rows and trajectory labels would complete this prefix as well, with the same path restrictions. A necessary test for the current representative therefore cannot erase such a continuation.

## Validating graph families independently

The second program, families.rs, checks each concrete graph on all binary inputs of the target weight. It checks the actual terminal mask 240 for every eight-input root. It recomputes the initial matching size, low and high depth bounds and fresh-pair restrictions directly on the gates.

For graph comparison I used a predecessor code. A source is a gate with two raw operands. Sort sources by an invariant reverse score, testing all orders within a tie. Rank the remaining gates in parallel levels, each level one above its latest predecessor. In each level sort by the unordered pair of predecessor ports, where raw inputs have code zero and a previous gate has distinct low and high port numbers. Two nonsources cannot tie because at least one port is nonzero and each is used only once. This code reconstructs the graph. Taking the least code over the tied source orders counts a graph once. The number of orders attaining the least code equals the number of gate automorphisms because the source ordering forces every later label. A collision of reverse scores only creates more orders to try.

For each graph a separate recurrence counts the linear extensions e after its m source gates. It updates a set of ready comparisons as gates are removed. A lookup tests the completed set exactly. Label the sources and the n−2m remaining raw wires. Two assignments with the same serialized network differ by a gate automorphism, with raw input swaps within a source already suppressed. The action on total orders is free. The number of normalized serial schedules from that graph is e m! (n−2m)! divided by its gate automorphism count. The program checks divisibility and performs checked addition of the schedule counts.

## Results

| Initial pairs | Index records | Distinct classes | Serial schedules |
|---:|---:|---:|---:|
| 1 | 44,015 | 44,015 | 1,655,049,600 |
| 2 | 611,723 | 611,723 | 2,252,972,112 |
| 3 | 653,535 | 653,535 | 354,786,816 |
| 4 | 24,413 | 24,413 | 22,842,312 |
| Total | 1,333,686 | 1,333,686 | 4,285,650,840 |

Every nonzero serial count, including all exceptional families, matched the sum over distinct verified graph classes in its input file. The matching was performed separately for every m. There were no other nonzero cases. The unprojected all-short search at thirteen inputs returned zero. The two symbolic projection searches both excluded the all-short cases at fourteen and fifteen, and both matched every positive and negative unprojected control at ten through thirteen. See counts.log, families.log, projected.log and elementary.log.

These are replicated finite prerequisites. The correctness of other parts of the proof, in particular unrestricted lifting from the exceptional files and the global augmentation search, is a separate question. This is an AI-assisted computational check performed in the same workspace.
