# Retrieval competition

This original, deterministic toy separates symbolic candidate construction from numerical retrieval. It is inspired by ACT-R 4, not an ACT-R interpreter or a fit to human data. Each candidate has one or more strictly positive, small integer ages since practice and a nonnegative count of mismatched cue features. Inputs are built-in fixtures, not an arbitrary input format.

The base term is the natural log of the sum of inverse square roots of practice ages. Each mismatch subtracts 0.5 from that term. Largest score wins, with exact ties going to the first candidate. If the best score is below threshold, nothing is retrieved; equality succeeds. Relative successful latency is exp(−score), with unit scale. There is no noise, contextual spreading activation, semantic similarity matrix, production cycle, or failure latency.

The candidate with ages 1 and 4 scores ln(1.5) − 0.5. The exact-match candidate with ages 4 and 9 scores ln(5/6). The former wins: its more recent practice outweighs one mismatch. Increase the penalty or age its practice history to reverse the outcome. Raising the threshold instead may make both fail.

From the repository root:

```sh
python3 labs/activation.py
python3 labs/activation.py --test
rustc --edition=2021 -D warnings labs/activation.rs -o /tmp/atomic-activation
/tmp/atomic-activation
/tmp/atomic-activation --test
```

The tests compare ranking, threshold and latency with a separate linear-domain oracle. For two presentations at the same age the oracle computes a weight directly as twice the age raised to −0.5, multiplied by the mismatch discount. Retrieval succeeds when the winning weight meets the exponentiated threshold; the product of latency and weight should equal one.
