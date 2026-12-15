//! Grothendieck Presheaf Topos `Set^{C^op}`, Subobject Classifier `\Omega`,
//! Internal Intuitionistic Heyting Algebra, and Lawvere-Tierney `j`-Sheafification
//! over Asynchronous Multi-Agent Causal Observation Sites.

/// Report certifying all internal Heyting, Glivenko, and Lawvere-Tierney axioms.
#[derive(Debug, Clone)]
pub struct GrothendieckToposReport {
    pub num_worlds: usize,
    pub num_truth_sieves_omega: usize,
    pub heyting_adjunction_triples_checked: usize,
    pub heyting_adjunction_violations: usize,
    pub boolean_excluded_middle_failures: usize,
    pub glivenko_double_negation_violations: usize,
    pub lawvere_tierney_axiom_violations: usize,
    pub sheafified_boolean_core_size: usize,
    pub sheafified_em_violations: usize,
}

/// 5-world causal fork-join + divergence multi-agent Kripke-Grothendieck site `C = {0,1,2,3,4}`:
/// `0 <= 1`, `0 <= 2`, `1 <= 3`, `2 <= 3`, `2 <= 4` (plus reflexivity & transitivity).
/// Represents partial multi-agent knowledge states refining toward future observations.
pub fn causal_reachability_matrix() -> [[bool; 5]; 5] {
    let mut leq = [[false; 5]; 5];
    for i in 0..5 {
        leq[i][i] = true;
    }
    // Direct causal refinement morphisms
    leq[0][1] = true;
    leq[0][2] = true;
    leq[1][3] = true;
    leq[2][3] = true;
    leq[2][4] = true;
    // Floyd-Warshall transitive closure
    for k in 0..5 {
        for i in 0..5 {
            for j in 0..5 {
                if leq[i][k] && leq[k][j] {
                    leq[i][j] = true;
                }
            }
        }
    }
    leq
}

/// Checks if a 5-bit bitmask `mask` represents a valid upward-closed truth sieve `S \in \Omega`.
pub fn is_upward_closed_sieve(mask: u8, leq: &[[bool; 5]; 5]) -> bool {
    for u in 0..5 {
        if (mask & (1 << u)) != 0 {
            for v in 0..5 {
                if leq[u][v] && (mask & (1 << v)) == 0 {
                    return false;
                }
            }
        }
    }
    true
}

/// Enumerates all truth sieves `S \in \Omega` of the presheaf topos.
pub fn enumerate_subobject_classifier_omega(leq: &[[bool; 5]; 5]) -> Vec<u8> {
    let mut sieves = Vec::new();
    for mask in 0u8..32u8 {
        if is_upward_closed_sieve(mask, leq) {
            sieves.push(mask);
        }
    }
    sieves
}

/// Internal Heyting implication `(a => b) = { u | \forall v >= u, (v \in a) -> (v \in b) }`.
pub fn heyting_implication(a: u8, b: u8, leq: &[[bool; 5]; 5]) -> u8 {
    let mut out = 0u8;
    for u in 0..5 {
        let mut holds_everywhere_above = true;
        for v in 0..5 {
            if leq[u][v] {
                let in_a = (a & (1 << v)) != 0;
                let in_b = (b & (1 << v)) != 0;
                if in_a && !in_b {
                    holds_everywhere_above = false;
                    break;
                }
            }
        }
        if holds_everywhere_above {
            out |= 1 << u;
        }
    }
    out
}

/// Internal Heyting negation `\neg a = (a => \bot)`.
pub fn heyting_negation(a: u8, leq: &[[bool; 5]; 5]) -> u8 {
    heyting_implication(a, 0, leq)
}

/// Lawvere-Tierney double-negation modal operator `j(a) = \neg\neg a`.
pub fn lawvere_tierney_j(a: u8, leq: &[[bool; 5]; 5]) -> u8 {
    heyting_negation(heyting_negation(a, leq), leq)
}

#[inline]
fn is_subset(a: u8, b: u8) -> bool {
    (a & !b) == 0
}

/// Exhaustively verifies the Grothendieck Presheaf Topos subobject classifier `\Omega`,
/// Heyting exponential adjunction, failure of classical Excluded Middle vs. validity of
/// Glivenko's Theorem `\neg\neg(S \cup \neg S) = \top`, and Lawvere-Tierney `j`-sheafification.
pub fn verify_grothendieck_heyting_topos() -> GrothendieckToposReport {
    let leq = causal_reachability_matrix();
    let omega = enumerate_subobject_classifier_omega(&leq);
    let top: u8 = 0b1_1111;

    // 1. Exhaustive verification of Heyting Exponential Adjunction:
    //    (s1 \cap s2 <= s3)  <==>  (s1 <= (s2 => s3))  for all (s1, s2, s3) \in \Omega^3
    let mut triples_checked = 0usize;
    let mut adjunction_violations = 0usize;
    for &s1 in &omega {
        for &s2 in &omega {
            for &s3 in &omega {
                triples_checked += 1;
                let lhs = is_subset(s1 & s2, s3);
                let imp = heyting_implication(s2, s3, &leq);
                let rhs = is_subset(s1, imp);
                if lhs != rhs || !is_upward_closed_sieve(imp, &leq) {
                    adjunction_violations += 1;
                }
            }
        }
    }

    // 2. Classical Excluded Middle failure vs. Intuitionistic Glivenko Double-Negation
    let mut em_failures = 0usize;
    let mut glivenko_violations = 0usize;
    for &s in &omega {
        let neg_s = heyting_negation(s, &leq);
        let em = s | neg_s;
        if em != top {
            em_failures += 1;
        }
        if lawvere_tierney_j(em, &leq) != top {
            glivenko_violations += 1;
        }
    }

    // 3. Lawvere-Tierney modal closure axioms:
    //    (LT1) j(\top) = \top
    //    (LT2) j(j(s)) = j(s)
    //    (LT3) j(s1 \cap s2) = j(s1) \cap j(s2)
    let mut lt_violations = 0usize;
    if lawvere_tierney_j(top, &leq) != top {
        lt_violations += 1;
    }
    for &s1 in &omega {
        let js1 = lawvere_tierney_j(s1, &leq);
        if lawvere_tierney_j(js1, &leq) != js1 {
            lt_violations += 1;
        }
        for &s2 in &omega {
            let js2 = lawvere_tierney_j(s2, &leq);
            if lawvere_tierney_j(s1 & s2, &leq) != (js1 & js2) {
                lt_violations += 1;
            }
        }
    }

    // 4. Sheafification Boolean Subtopos Sh_{\neg\neg}(C): \Omega_j = { s \in \Omega | j(s) = s }
    //    In \Omega_j, the sheafified join is s1 \vee_j s2 = j(s1 \cup s2), restoring Boolean EM!
    let omega_j: Vec<u8> = omega
        .iter()
        .copied()
        .filter(|&s| lawvere_tierney_j(s, &leq) == s)
        .collect();
    let mut sheafified_em_violations = 0usize;
    for &s in &omega_j {
        let neg_s = heyting_negation(s, &leq);
        let sheaf_join = lawvere_tierney_j(s | neg_s, &leq);
        if sheaf_join != top {
            sheafified_em_violations += 1;
        }
    }

    GrothendieckToposReport {
        num_worlds: 5,
        num_truth_sieves_omega: omega.len(),
        heyting_adjunction_triples_checked: triples_checked,
        heyting_adjunction_violations: adjunction_violations,
        boolean_excluded_middle_failures: em_failures,
        glivenko_double_negation_violations: glivenko_violations,
        lawvere_tierney_axiom_violations: lt_violations,
        sheafified_boolean_core_size: omega_j.len(),
        sheafified_em_violations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grothendieck_heyting_and_lawvere_tierney() {
        let rep = verify_grothendieck_heyting_topos();
        assert!(rep.num_truth_sieves_omega >= 8);
        assert_eq!(rep.heyting_adjunction_violations, 0);
        assert!(
            rep.boolean_excluded_middle_failures > 0,
            "Multi-agent partial observation site must witness non-Boolean intuitionistic states"
        );
        assert_eq!(rep.glivenko_double_negation_violations, 0);
        assert_eq!(rep.lawvere_tierney_axiom_violations, 0);
        assert!(rep.sheafified_boolean_core_size >= 4);
        assert_eq!(rep.sheafified_em_violations, 0);
    }
}
