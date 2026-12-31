# Lean 4 verification for `category-topos-neuralese`

Kernel-only Lean 4 model contribution (182-theorem suite snapshot) for the algebraic core of this repository.
Mirror/audit: https://github.com/song-nguyet/neuralese-lean-verify

## Run
```sh
cd lean
lake build
```

No `sorry`, no custom axiom, no native evaluation axiom; expected axioms are only `propext`, `Classical.choice`, `Quot.sound`.

## Key theorem names
omega_card, sieves_eq, heyting_adjunction_729, heyting_triples_checked, excluded_middle_failures, glivenko_double_negation, lawvere_tierney_meet, lawvere_tierney_axioms, boolean_core_em, heyting_adjunction_general

## Scope
Reduced algebraic model; not a proof of equivalence to the full implementation or empirical claims. See AUDIT.md in neuralese-lean-verify.
