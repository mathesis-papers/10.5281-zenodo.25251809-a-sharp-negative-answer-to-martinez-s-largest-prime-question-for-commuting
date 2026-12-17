# A sharp negative answer to Martínez's largest-prime question for commuting π-elements

Haobo Ma and Wenlin Zhang, 16 December 2026. CC BY 4.0.

Build with Tectonic 0.17.0 using `tectonic note.tex`, or run `pdflatex note.tex`
twice with Latin Modern and the standard AMS packages installed. All references
are in note.tex. A fixed build date is `SOURCE_DATE_EPOCH=1797379200`.

For the finite counts, use a Rust compiler supporting edition 2021:

```sh
rustc --edition 2021 check.rs -o check
./check
```

The output is reproduced in check-output.txt. For each of the 23 primes q from
5 through 97, the program enumerates the six permutations of three letters
paired with translations z ↦ z+b modulo q (cyclic factor), or affine maps
z ↦ ±z+b modulo q (dihedral factor). It obtains element orders by multiplication,
selects the elements whose order has prime divisors in {2,q}, and counts those
commuting with ((12), z ↦ z+1). The identity is included. The arithmetic is exact.
The cyclic example has 4q eligible elements and 2q commuting elements. The
dihedral example has 8q eligible elements and 2q commuting elements. In both,
the fixed element has order 2q. These finite checks support Corollary 2; its
all-prime assertions and the core calculation have written proofs in the note.

Theorem 1 proves the product formula and its centrality equality condition.
Corollary 3 gives the negative answers and the obstruction to a bound tending
to zero. Proposition 4 proves the equivalence of three formulations of the
companion question and deduces its solvable case from Martínez's Theorem B.

In the [pinned Lean source](https://github.com/the-omega-institute/trureturing/blob/0def2240feb17ff35f3385ef997fe2d8a5be5d66/D5/S3/FiniteGroups/Frobenius/MartinezLargestOrderPrimeCommutingRefutation.lean),
`family_counterexample` establishes the dihedral family for all primes q ≥ 5,
and `result` establishes the negative answer at q = 5. The arbitrary product
formula, cyclic sharpness, asymptotic obstruction and quotient criterion are
proved in the note.
