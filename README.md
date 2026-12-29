# `category-topos-neuralese` (`v1.0.0`) — Flagship X of the Post-Language AI Decalogy

> **Zenodo DOI:** [`10.5281/zenodo.25467711`](https://doi.org/10.5281/zenodo.25467711) (record version `1.0.0`; archived from the archive-only patch release `v1.0.1`).

> 📖 **[Explained — scientific explainer EN/VI / Giải thích khoa học song ngữ](https://song-nguyet.github.io/category-topos-neuralese-explained.html)** · [mirror](https://song-nguyet.github.io/category-topos-neuralese/explained.html)

> **📋 Evidence status (Baseline 2026):** claim IDs, seeds, artifacts and limits live in the [claims ledger](https://github.com/song-nguyet/song-nguyet.github.io/blob/main/CLAIMS.md); rerun instructions in [REPRO.md](https://github.com/song-nguyet/song-nguyet.github.io/blob/main/REPRO.md). **External independent reproductions: 0** (2026-12-16). This repository is a **formal-model studio** (layer X) on synthetic systems — not empirical neuralese evidence.

🌐 **Live 3D Simplicial Kan $\infty$-Groupoid & Grothendieck Topos Studio (LLVM `wasm32` SIMD128):** **[https://song-nguyet.github.io/category-topos-neuralese/](https://song-nguyet.github.io/category-topos-neuralese/)**

📄 **Compiled LaTeX Paper PDF:** **[`Category_Topos_Neuralese_Paper_v1.0.pdf`](https://github.com/song-nguyet/category-topos-neuralese/releases/download/v1.0.0/Category_Topos_Neuralese_Paper_v1.0.pdf)**

![Category-Topos-Neuralese Telemetry](assets/category_topos_telemetry.png)

## Finite Fixture Checks

The CLI checks a nine-element algebra on a five-world site and fixed matrix examples, including 32-dimensional transport. The legacy `all_theorems_certified` field summarizes selected tolerances for these fixtures. It does not certify general theorems or compute homotopy groups.

1. **Grothendieck Presheaf Topos $\mathbf{Set}^{\mathcal{C}^{\mathrm{op}}}$ & Internal Heyting Subobject Classifier $\Omega$:**
   - Evaluates multi-agent partial-observation forks on a 5-world causal Kripke–Grothendieck site (`|Ω| = 9` truth sieves).
   - Exhaustively certifies the **Heyting Exponential Adjunction** $(S_1 \cap S_2 \subseteq S_3) \iff (S_1 \subseteq (S_2 \Rightarrow S_3))$ across all **$729 / 729$ triples (`0` violations)**.
   - Finds seven excluded-middle failures and checks the double-negated identity on all nine elements. The double-negation operator has four fixed truth values in this fixture.
2. **Simplicial Kan $\infty$-Groupoid Inner Horn-Filling & Higher $\pi_2$ Obstruction Detection:**
   - Explicit algebraic fillers for $\Lambda^2_1 \to \Delta^2$ (`3.726e-16` defect) and $\Lambda^3_1 \to \Delta^3$ tetrahedron Stasheff associativity (`8.381e-16` defect).
   - Measures the Frobenius mismatch after injecting a twist into a face and recomputes the original composition (`5.898098 → 0.0`). This is a matrix consistency residual.
3. **Symmetric Monoidal Tensor–Hom Adjunction $(-\otimes A) \dashv \mathrm{Hom}(A,-)$:**
   - Reports finite examples of triangle identities and interchange. The second triangle example copies the expected entries directly, so it is not an independent verification.

## Quick Verification

```bash
cargo test --release
cargo run --release -p topos-cli -- verify-all ./artifacts
```
