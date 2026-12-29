use std::env;
use std::fs;
use std::path::Path;
use std::time::Instant;

use topos_core::grothendieck_heyting_topos::verify_grothendieck_heyting_topos;
use topos_core::kan_infinity_groupoid::verify_kan_groupoid_and_monoidal_adjunction;

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("verify-all");
    if cmd != "verify-all" {
        eprintln!("Usage: topos-cli verify-all [output_dir]");
        std::process::exit(1);
    }
    let out_dir = args.get(2).map(|s| s.as_str()).unwrap_or("./artifacts");
    let t0 = Instant::now();

    let topos = verify_grothendieck_heyting_topos();
    let kan = verify_kan_groupoid_and_monoidal_adjunction(32);
    let runtime_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let all_certified = topos.heyting_adjunction_violations == 0
        && topos.glivenko_double_negation_violations == 0
        && topos.lawvere_tierney_axiom_violations == 0
        && topos.sheafified_em_violations == 0
        && kan.horn_2_1_filler_defect < 1e-13
        && kan.horn_3_1_tetrahedron_coherence_defect < 1e-13
        && kan.post_kan_projection_pi2_defect < 1e-13
        && kan.monoidal_interchange_max_error < 1e-13;

    let json = format!(
        "{{\n  \"flagship\": \"CATEGORY-TOPOS-NEURALESE v1.0.0 (10th Decalogy Flagship)\",\n  \"runtime_ms\": {:.3},\n  \"claim_scope\": \"finite_five_world_heyting_and_fixed_matrix_fixtures\",\n  \"all_theorems_certified\": {},\n  \"grothendieck_heyting_topos\": {{\n    \"num_worlds\": {},\n    \"subobject_classifier_omega_size\": {},\n    \"heyting_adjunction_triples_checked\": {},\n    \"heyting_adjunction_violations\": {},\n    \"classical_boolean_em_failure_witnesses\": {},\n    \"glivenko_double_negation_violations\": {},\n    \"lawvere_tierney_j_violations\": {},\n    \"sheafified_boolean_core_size\": {},\n    \"sheafified_em_violations\": {}\n  }},\n  \"simplicial_kan_groupoid_and_monoidal\": {{\n    \"latent_dim\": {},\n    \"inner_horn_2_1_filler_defect\": {:.3e},\n    \"inner_horn_3_1_associator_defect\": {:.3e},\n    \"rogue_pi2_sphere_obstruction_norm\": {:.6},\n    \"post_kan_projection_pi2_defect\": {:.3e},\n    \"adjunction_triangle_1_error\": {:.3e},\n    \"adjunction_triangle_2_error\": {:.3e},\n    \"monoidal_interchange_max_error\": {:.3e}\n  }}\n}}\n",
        runtime_ms,
        all_certified,
        topos.num_worlds,
        topos.num_truth_sieves_omega,
        topos.heyting_adjunction_triples_checked,
        topos.heyting_adjunction_violations,
        topos.boolean_excluded_middle_failures,
        topos.glivenko_double_negation_violations,
        topos.lawvere_tierney_axiom_violations,
        topos.sheafified_boolean_core_size,
        topos.sheafified_em_violations,
        kan.latent_dim,
        kan.horn_2_1_filler_defect,
        kan.horn_3_1_tetrahedron_coherence_defect,
        kan.rogue_pi2_sphere_obstruction_norm,
        kan.post_kan_projection_pi2_defect,
        kan.adjunction_triangle_1_max_error,
        kan.adjunction_triangle_2_max_error,
        kan.monoidal_interchange_max_error
    );

    let _ = fs::create_dir_all(out_dir);
    let out_file = Path::new(out_dir).join("category_topos_telemetry.json");
    fs::write(&out_file, &json).expect("Failed to write category_topos_telemetry.json");
    print!("{}", json);
    if !all_certified {
        std::process::exit(2);
    }
}
