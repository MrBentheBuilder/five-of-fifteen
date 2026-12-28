# Additional finite lower checks for U₄

The main paper uses prior work for U₄. I also reconstructed the inequalities U₄(n) ≥ 3n−10 for n through thirteen, beginning at eight. These additional checks are supplementary. I have not completed a fresh calculation of U₄(14). The fourteen-input lower bound relies on Oliveira's theorem.

Run the e8 case of count.rs first (included in boundary.py). Then, on a 64-bit machine with Rust edition 2021, run the following in this directory. Replace ./induct.exe with .\induct.exe in Windows PowerShell.

    rustc --edition=2021 -O -Ctarget-cpu=native induct.rs -o induct.exe
    ./induct.exe 9 10 11 12 13

The sources dominate.rs and forest.rs must be in the same directory. Successful evidence requires an empty final layer for each width and a zero exit status. The program contains a memory guard which aborts on unusually large layers. Exceeding it is an inconclusive result. The exact counts of retained states can differ with iteration order.

## Argument

Assume a shortest four-selector of cost at most 3n−11. The result at width n−1 rules out low paths of length three or greater by deleting one input. Hence a line that carries a minimum and has already taken one low exit must become constantly zero on the weight-four slice the next time it is used. Record which lines have not been touched yet and which ones carry such a minimum.

Start from all rows of weight four. Compare each pair with both mixed orientations present, using only one gate orientation because its outputs can be relabeled. All reachable target rows are retained, including their constant columns. Fresh comparisons remain allowed throughout. Reject a low contact if a one-contact minimum survives on a variable output. Apply the usual row-halving and constant-column bounds. When the number of remaining gates equals the number of remaining zeros to be fixed, each comparator must produce a new constant zero.

For a further bound give each wire a symbolic label initially one. Use minimum for OR and sum capped at five for AND. If the low output still occurs on some row of weight four, reduce its label to at most four. Thus a true minimum weight capped at five is bounded above by its symbolic label. The label can be 5 only at a constantly zero output, which is then never used again. A label in 1, 2, 3, 4, 5 contributes 3, 2, 1, 1, 0 to a potential P. Its loss at each gate is at most one, since the larger of the two live labels can at most double and the smaller is retained. Hence W = gates so far + P − 3n is nondecreasing. Its final value is at most one because the four selected outputs contribute at most twelve altogether.

There must be at least three label-one wires throughout. Their number cannot increase, and with fewer than three at the end P would be at most ten, contradicting W ≥ 0. If W reaches one, the four selected terminals must end at label one and every further gate must decrease P. No label 2 or 3 can still be present. The last such label cannot be removed against a nonroot because the high output still has label 2 or 3. Against a root, 2 gives 3, while 3 gives 4 without lowering P. Two roots could not merge in such a tail since this would generate a 2. Thus at W = 1 exactly four label-one wires must remain.

## Why support pruning is valid

I follow the preceding literature on dominance between images, including Oliveira's Proposition 13. Suppose a prefix at a fixed depth has row set J and a successful suffix. Another prefix at that depth with row set K mapping into J under a permutation also has a successful suffix of the same length. Use the permuted suffix of J. Its terminal singleton remains a singleton on the nonempty subset. Since the original successful network was shortest, the replacement must obey the depth and potential conditions on its own history. Accordingly the program may retain only one history for a given row set. It may also discard J when another retained K embeds in J.

There are three reductions. The first merges identical supports after reordering columns by elementary signatures, retaining every distinct support tuple. The second tests direct inclusion via a tree of rare rows. The third searches for inclusions under column permutations. The tree of minimum statistics in forest.rs narrows the possible matches by marginal counts and pair statistics. The search in dominate.rs tries assignments of distinct target columns. It accepts a match only after checking every row under the entire permutation. The budgets inside inclusion tests limit attempts to find a covering witness. If no witness is found the image is retained.

For these three reductions, incomplete symmetry recognition or a weak inclusion test can increase work. Every positive dominance match relies on actual row equality or inclusion. The memory guard on the entire layer has separate semantics and is fatal.

## Result

In induct.log the independent checks reach empty layers at depths 15, 18, 21, 24 and 27 for widths 9, 10, 11, 12 and 13. Each validates the next width's low-path cap. The n=13 lines were taken from a run that continued into an optional fourteen-input experiment. That experiment was stopped after completing depth 14 at width 14. It does not establish the width-fourteen lower bound.
