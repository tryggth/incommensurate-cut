use faer::linalg::solvers::Solve;
use faer::{c64, Mat, Side};
use incommensurate_cut_experiment::core::crystal::{
    c3_planar_cut, c3_shear_cut, heis_cut, p3_cut, p3_shear_cut, verify_cayley_graph_structure,
    C3Graph, Heis3Graph, P3Graph,
};
use incommensurate_cut_experiment::core::group::{
    algebraic_borel_cut, composite_cut_psl, composite_cut_ring, expected_sl2_ring_order,
    incommensurate_cut, sl2_ring_label, CompositeRingGraph, Mat2, PslGraph, WeightScheme,
};
use incommensurate_cut_experiment::core::io::csv_escape;
use incommensurate_cut_experiment::core::linalg::{
    full_bulk_eigenvalues_neighbors, schur_fold_eigenvalues_neighbors, symmetrize_hermitian_c64,
    E0_SHIFT,
};
use incommensurate_cut_experiment::core::stats::compute_gap_ratio_stats;
use incommensurate_cut_experiment::part1_spectral::dirichlet::{
    audit_both_sides, audit_cut_topology,
};
use incommensurate_cut_experiment::part1_spectral::eigen_stats::schur_fold_full_evd;
use incommensurate_cut_experiment::part1_spectral::impedance::run_round4_boundary_fold;
use incommensurate_cut_experiment::part1_spectral::long_range::rk_benchmarks;
use incommensurate_cut_experiment::part1_spectral::odd_trace::OddTraceAuditRow;
use incommensurate_cut_experiment::part1_spectral::scar::{
    compute_halo_free_subband_stats, compute_scar_spacing_summary, min_dist_to_e0,
    schur_fold_at_e0, HALO_FREE_THRESHOLD,
};

#[test]
fn psl_and_composite_ring_cayley_and_borel_invariance() {
    // PSL(2, F_5) has order 60 (note G3 is an involution mod 5 since 2^2 = -1 mod 5);
    // PSL(2, F_13) has order 1092 with 6 distinct generators (q >= 13).
    let g5 = PslGraph::new(5);
    assert_eq!(g5.n(), 60);

    let g13 = PslGraph::new(13);
    assert_eq!(g13.n(), 1092);
    verify_cayley_graph_structure(&g13.neighbors, WeightScheme::Chiral);

    // Verify exact left-Borel invariance of R_alg on PSL(2, F_13).
    let cut_alg = algebraic_borel_cut(&g13);
    let borel_gen = Mat2::new(1, 1, 0, 1); // upper triangular unipotent in B
    let borel_diag = Mat2::new(2, 0, 0, 7); // 2 * 7 = 14 == 1 mod 13
    assert_eq!(borel_diag.det_mod(13), 1);
    for &b_elem in &[borel_gen, borel_diag] {
        for u in 0..g13.n() {
            let v = g13.lookup_mat(b_elem.mul_mod(g13.vertices[u], 13));
            assert_eq!(
                cut_alg.is_in_r[u], cut_alg.is_in_r[v],
                "Right-Borel cut R_alg must be strictly left-B-invariant"
            );
        }
    }

    // Verify incommensurate cut R_inc breaks left-B-invariance.
    let cut_inc = incommensurate_cut(&g13);
    let violations = (0..g13.n())
        .filter(|&u| {
            let v = g13.lookup_mat(borel_gen.mul_mod(g13.vertices[u], 13));
            cut_inc.is_in_r[u] != cut_inc.is_in_r[v]
        })
        .count();
    assert!(
        violations > 100,
        "Incommensurate cut R_inc must shatter Borel cosets (violations={violations})"
    );

    // Composite ring SL(2, Z/16Z)/{+-I} has exact order 1536 and canonical display label.
    assert_eq!(expected_sl2_ring_order(16), 1536);
    assert_eq!(sl2_ring_label(16), "SL(2,Z/16Z)/{+-I}");
    let r16 = CompositeRingGraph::new(16);
    assert_eq!(r16.n(), 1536);
    verify_cayley_graph_structure(&r16.neighbors, WeightScheme::Chiral);
    let cut_r16 = composite_cut_ring(&r16);
    assert_eq!(cut_r16.m(), 768);

    // Composite cut key on PSL(2, F_13) is exact half-cut.
    let cut_comp13 = composite_cut_psl(&g13);
    assert_eq!(cut_comp13.m(), 546);
}

#[test]
fn amenable_cayley_graphs_and_cuts_structure() {
    let p3 = P3Graph::new(12);
    assert_eq!(p3.n(), 3 * 12 * 12);
    verify_cayley_graph_structure(&p3.neighbors, WeightScheme::Chiral);
    let p3_pl = audit_both_sides(&p3.neighbors, &p3_cut(&p3));
    let p3_sh = audit_both_sides(&p3.neighbors, &p3_shear_cut(&p3));
    assert!(p3_sh.b_over_m > p3_pl.b_over_m);

    let c3 = C3Graph::new(6);
    assert_eq!(c3.n(), 3 * 6 * 6 * 6);
    verify_cayley_graph_structure(&c3.neighbors, WeightScheme::Chiral);
    let c3_pl = audit_both_sides(&c3.neighbors, &c3_planar_cut(&c3));
    let c3_sh = audit_both_sides(&c3.neighbors, &c3_shear_cut(&c3));
    assert!(c3_sh.b_over_m > c3_pl.b_over_m);

    let heis = Heis3Graph::new(6);
    assert_eq!(heis.n(), 6 * 6 * 6);
    verify_cayley_graph_structure(&heis.neighbors, WeightScheme::Chiral);
    let h_topo = audit_cut_topology(&heis.neighbors, &heis_cut(&heis));
    assert_eq!(h_topo.m, 108);
    assert!(h_topo.m_gc > 80);
}

#[test]
fn lean_witness_cut_rank_holography_strict_drop() {
    // Exact 4-vertex loop-free Gaussian-integer counterexample from `CutRankHolography.lean`:
    //   W = [1, 1, 1, i] (1 x 4 over c64),
    //   H_EE = single unit edge {0, 1} and isolated vertices {2, 3} (4 x 4 loop-free),
    //   E_0 = 1/2.
    // G_cut = W * W^H = [[4]] (rank 1), while Sigma = W * (H_EE - 1/2 I)^{-1} * W^H = [[0]] (rank 0).
    let mut a = Mat::<c64>::zeros(4, 4);
    for i in 0..4 {
        a[(i, i)] = c64::new(-E0_SHIFT, 0.0);
    }
    a[(0, 1)] = c64::new(1.0, 0.0);
    a[(1, 0)] = c64::new(1.0, 0.0);

    let mut w = Mat::<c64>::zeros(1, 4);
    w[(0, 0)] = c64::new(1.0, 0.0);
    w[(0, 1)] = c64::new(1.0, 0.0);
    w[(0, 2)] = c64::new(1.0, 0.0);
    w[(0, 3)] = c64::new(0.0, 1.0);

    let w_adj = w.adjoint().to_owned();
    let g_cut = &w * &w_adj;
    assert!((g_cut[(0, 0)].re - 4.0).abs() < 1e-14 && g_cut[(0, 0)].im.abs() < 1e-14);

    let x = a.lblt(Side::Lower).solve(&w_adj);
    let sigma = &w * &x;
    assert!(
        sigma[(0, 0)].re.abs() < 1e-14 && sigma[(0, 0)].im.abs() < 1e-14,
        "4-vertex Lean witness must give Sigma == 0 despite G_cut == 4, got {:?}",
        sigma[(0, 0)]
    );
}

#[test]
fn post_null_filter_degeneracy_and_scar_bound_psl13() {
    let g13 = PslGraph::new(13);
    let cut_inc = incommensurate_cut(&g13);

    // 1. Verify post-null-filter degeneracy_fraction == 0.0 on active Sigma_dR ([CRITICAL-5]).
    let fold = schur_fold_eigenvalues_neighbors(&g13.neighbors, &cut_inc, WeightScheme::Chiral);
    let (sig_stats, _) = compute_gap_ratio_stats(&fold.sigma_dr_eigenvalues, true);
    assert!(
        sig_stats.null_kernel_count > 0,
        "PSL(2,F_13) R_inc Sigma_dR has nontrivial geometric kernel"
    );
    assert_eq!(
        sig_stats.degeneracy_fraction, 0.0,
        "Post-null-filter active Sigma_dR spectrum must have 0.0 degeneracy_fraction"
    );
    assert!(
        sig_stats.raw_degeneracy_fraction > 0.0,
        "Raw unfiltered spectrum preserves null-kernel degeneracy_fraction > 0"
    );

    // 2. Verify bit-identical repeatability of Schur folding eigenvalues.
    let fold2 = schur_fold_eigenvalues_neighbors(&g13.neighbors, &cut_inc, WeightScheme::Chiral);
    assert_eq!(fold.sigma_dr_eigenvalues, fold2.sigma_dr_eigenvalues);
    assert_eq!(fold.h_eff_eigenvalues, fold2.h_eff_eigenvalues);

    // 3. Verify Schur-complement spectral scar lower bound + halo-free sub-band & spacing summary.
    let bulk = full_bulk_eigenvalues_neighbors(&g13.neighbors, WeightScheme::Chiral);
    let delta_h = min_dist_to_e0(&bulk.eigenvalues, E0_SHIFT);
    let fold_r7 = schur_fold_at_e0(&g13.neighbors, &cut_inc, WeightScheme::Chiral, E0_SHIFT, true, false);
    assert!(fold_r7.sigma_diag_eigenvalues.is_none());
    let heff_evals = fold_r7.h_eff_eigenvalues.as_ref().unwrap();
    let delta_heff = min_dist_to_e0(heff_evals, E0_SHIFT);
    assert!(
        delta_heff + 1e-12 >= delta_h,
        "Spectral scar bound violated: delta_heff={delta_heff} < delta_h={delta_h}"
    );
    let scar_sum = compute_scar_spacing_summary(heff_evals, &fold_r7.sigma_dr_eigenvalues);
    assert_eq!(scar_sum.heff_top5_d_theta_gaps.len(), 5);
    assert!(scar_sum.heff_max_d_theta_over_median > scar_sum.sigma_dr_max_d_theta_over_median);
    let hf = compute_halo_free_subband_stats(heff_evals, HALO_FREE_THRESHOLD)
        .expect("PSL(2,F_13) H_eff should have enough halo-free levels");
    assert!(hf.n_levels > 100);
    assert!(hf.mean_r > 0.5 && hf.mean_r < 0.7);
    assert!(hf.se_jack_r.is_finite() && hf.se_jack_r > 0.0);

    // 4. Verify Round 3 & Round 4 EVD / Cut-Gram pipelines cleanly on PSL(2, F_13).
    let r3 = schur_fold_full_evd(&g13.neighbors, &cut_inc, WeightScheme::Chiral, false);
    assert!(r3.sigma_evd_recon_res < 1e-11 && r3.sigma_evd_ortho_err < 1e-11);
    assert!(r3.heff_evd_recon_res < 1e-11 && r3.heff_evd_ortho_err < 1e-11);

    let rk = rk_benchmarks();
    let (r4, _) = run_round4_boundary_fold(
        "test",
        "PSL(2,F_13)",
        13,
        "D_chiral_inc",
        g13.n(),
        &g13.neighbors,
        &cut_inc,
        WeightScheme::Chiral,
        true,
        false,
        &rk,
    );
    assert!(r4.sigma_raw.d_act_equals_rank_g_cut);
    assert!(r4.sigma_diag.d_act_equals_rank_g_cut);
    assert!(r4.sigma_gram.d_act_equals_rank_g_cut);
}

#[test]
fn symmetrize_hermitian_diagonal_defect_and_odd_traces_and_csv_escape() {
    // Verify symmetrize_hermitian_c64 reports 2 * |Im(diag)| (since A_ii - conj(A_ii) = 2 i Im(A_ii)).
    let mut m = Mat::<c64>::zeros(2, 2);
    m[(0, 0)] = c64::new(1.0, 0.25);
    m[(1, 1)] = c64::new(2.0, 0.0);
    m[(0, 1)] = c64::new(0.0, 1.0);
    m[(1, 0)] = c64::new(0.0, -1.0);
    let asym = symmetrize_hermitian_c64(&mut m);
    assert!((asym - 0.5).abs() < 1e-15, "Expected 2*0.25=0.5, got {asym}");
    assert_eq!(m[(0, 0)].im, 0.0);

    // Exact odd-trace obstruction checks matching Round 6:
    // PSL(2, F_13) has no 3- or 5-cycles (k=3 -> 0) and first odd obstruction at k=7 (diag_re=42);
    // c3_6 has C_3 3-cycles giving diag_re = 6 at k=3.
    let g13 = PslGraph::new(13);
    let row_psl3 = OddTraceAuditRow::compute("PSL(2,F_13)", 13, &g13.neighbors, 3, WeightScheme::Chiral);
    assert!(!row_psl3.particle_hole_obstructed && row_psl3.diag_re == 0);
    let row_psl7 = OddTraceAuditRow::compute("PSL(2,F_13)", 13, &g13.neighbors, 7, WeightScheme::Chiral);
    assert!(row_psl7.particle_hole_obstructed);
    assert_eq!(row_psl7.diag_re, 42);
    assert_eq!(row_psl7.diag_im, 0);

    let c3 = C3Graph::new(6);
    let row_c3 = OddTraceAuditRow::compute("c3_6", 6, &c3.neighbors, 3, WeightScheme::Chiral);
    assert!(row_c3.particle_hole_obstructed);
    assert_eq!(row_c3.diag_re, 6);

    // RFC-4180 CSV escaping.
    assert_eq!(csv_escape("plain_label"), "plain_label");
    assert_eq!(csv_escape("PSL(2,F_23)"), "\"PSL(2,F_23)\"");
    assert_eq!(csv_escape("SL(2,Z/24Z)/{+-I}"), "\"SL(2,Z/24Z)/{+-I}\"");
    assert_eq!(csv_escape("a\"b"), "\"a\"\"b\"");
}
