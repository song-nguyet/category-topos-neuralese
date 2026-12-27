# `category-topos-neuralese` (`v1.0.0`) — Flagship X of the Post-Language AI Decalogy

> **Zenodo DOI:** [`10.5281/zenodo.25467711`](https://doi.org/10.5281/zenodo.25467711) (record version `1.0.0`; archived from the archive-only patch release `v1.0.1`).

> 📖 **[Explained — scientific explainer EN/VI / Giải thích khoa học song ngữ](https://song-nguyet.github.io/category-topos-neuralese-explained.html)** · [mirror](https://song-nguyet.github.io/category-topos-neuralese/explained.html)

> **📋 Evidence status (Baseline 2026):** claim IDs, seeds, artifacts and limits live in the [claims ledger](https://github.com/song-nguyet/song-nguyet.github.io/blob/main/CLAIMS.md); rerun instructions in [REPRO.md](https://github.com/song-nguyet/song-nguyet.github.io/blob/main/REPRO.md). **External independent reproductions: 0** (2026-12-16). This repository is a **formal-model studio** (layer X) on synthetic systems — not empirical neuralese evidence.

🌐 **Live 3D Simplicial Kan $\infty$-Groupoid & Grothendieck Topos Studio (LLVM `wasm32` SIMD128):** **[https://song-nguyet.github.io/category-topos-neuralese/](https://song-nguyet.github.io/category-topos-neuralese/)**

📄 **Compiled LaTeX Paper PDF:** **[`Category_Topos_Neuralese_Paper_v1.0.pdf`](https://github.com/song-nguyet/category-topos-neuralese/releases/download/v1.0.0/Category_Topos_Neuralese_Paper_v1.0.pdf)**

![Category-Topos-Neuralese Telemetry](assets/category_topos_telemetry.png)

## Mathematical & Homotopical Foundations (Zero-Dependency Rust + LLVM `wasm32` SIMD128)

1. **Grothendieck Presheaf Topos $\mathbf{Set}^{\mathcal{C}^{\mathrm{op}}}$ & Internal Heyting Subobject Classifier $\Omega$:**
   - Evaluates multi-agent partial-observation forks on a 5-world causal Kripke–Grothendieck site (`|Ω| = 9` truth sieves).
   - Exhaustively certifies the **Heyting Exponential Adjunction** $(S_1 \cap S_2 \subseteq S_3) \iff (S_1 \subseteq (S_2 \Rightarrow S_3))$ across all **$729 / 729$ triples (`0` violations)**.
   - Exhibits **$7$ concrete multi-agent witnesses** violating classical Boolean Excluded Middle ($S \cup \neg S \neq \top$), proves **Glivenko's Double-Negation Theorem** $\neg\neg(S \cup \neg S) = \top$ everywhere (`0` violations), and extracts the **$4$-element Boolean sheafification subtopos $\mathbf{Sh}_{\neg\neg}(\mathcal{C})$** via the Lawvere–Tierney modal closure $j = \neg\neg$.
2. **Simplicial Kan $\infty$-Groupoid Inner Horn-Filling & Higher $\pi_2$ Obstruction Detection:**
   - Explicit algebraic fillers for $\Lambda^2_1 \to \Delta^2$ (`3.726e-16` defect) and $\Lambda^3_1 \to \Delta^3$ tetrahedron Stasheff associativity (`8.381e-16` defect).
   - Isolates non-contractible rogue $\pi_2$ 2-sphere twists (`5.898098` Frobenius obstruction) and projects them back to `0.0` homotopy defect.
3. **Symmetric Monoidal Tensor–Hom Adjunction $(-\otimes A) \dashv \mathrm{Hom}(A,-)$:**
   - Certifies both Triangle Identities (`0.0` error) and the Monoidal Interchange Law (`2.402e-15` max error) in **`0.357 ms`**.

## Quick Verification

```bash
cargo test --release
cargo run --release -p topos-cli -- verify-all ./artifacts
```
