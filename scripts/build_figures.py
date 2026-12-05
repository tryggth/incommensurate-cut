#!/usr/bin/env python3
"""Deterministic vector PDF figure generator for the Conjecture 1 archival monograph.

Reads exclusively from frozen JSON/CSV artifacts under results/ and produces:
  - figures/fig1_hyperuniform_rigidity.pdf
  - figures/fig2_bulk_boundary_scar.pdf
  - figures/fig3_porter_thomas_and_whitening.pdf
  - figures/fig4_scaling_and_dimensional_transition.pdf
"""

import csv
import json
import os
from pathlib import Path

os.environ.setdefault("MPLCONFIGDIR", "/tmp/mpl_cache_conjecture1")

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

ROOT = Path("/home/tryggth2009/prob-graph")
RES = ROOT / "results"
FIGS = ROOT / "figures"
FIGS.mkdir(parents=True, exist_ok=True)

# Consistent archival academic styling (serif typography, embedded TrueType fonts).
plt.rcParams.update({
    "font.family": "serif",
    "font.serif": ["DejaVu Serif", "Times New Roman", "serif"],
    "mathtext.fontset": "stix",
    "font.size": 9.5,
    "axes.titlesize": 10.0,
    "axes.labelsize": 9.5,
    "xtick.labelsize": 8.5,
    "ytick.labelsize": 8.5,
    "legend.fontsize": 7.8,
    "figure.titlesize": 10.5,
    "axes.linewidth": 0.8,
    "lines.linewidth": 1.45,
    "lines.markersize": 4.4,
    "pdf.fonttype": 42,
    "ps.fonttype": 42,
    "savefig.bbox": "tight",
    "savefig.pad_inches": 0.06,
})

# Colorblind-safe academic palette
C_NAVY = "#1B365D"
C_TEAL = "#0D9488"
C_BLUE = "#2563EB"
C_CRIMSON = "#B91C1C"
C_AMBER = "#D97706"
C_PURPLE = "#7C3AED"
C_SLATE = "#475569"
C_GRAY = "#94A3B8"

SLOPE_GUE = 1.0 / (np.pi ** 2)
SLOPE_GOE = 2.0 / (np.pi ** 2)


def style_ax(ax):
    ax.spines["top"].set_visible(False)
    ax.spines["right"].set_visible(False)
    ax.grid(True, linestyle=":", linewidth=0.55, alpha=0.45, color="#94A3B8")


def w_curve_from_lr(lr):
    ks = np.array([p["k"] for p in lr["w_points"]], dtype=float)
    ws = np.array([p["w_theta"] for p in lr["w_points"]], dtype=float)
    ses = np.array([p["se_jack_w_theta"] for p in lr["w_points"]], dtype=float)
    return ks, ws, ses


def rk_curve_from_lr(lr):
    ks = np.array([p["k"] for p in lr["rk_points"]], dtype=float)
    rs = np.array([p["mean_r_theta"] for p in lr["rk_points"]], dtype=float)
    ses = np.array([p["se_jack_r_theta"] for p in lr["rk_points"]], dtype=float)
    return ks, rs, ses


def build_fig1(r2, r5):
    """Figure 1: Unfolding-free logarithmic stiffness W_theta(k) and higher-order <r^(k)>."""
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.2, 4.15), constrained_layout=True)

    # Benchmarks from Round 2 metadata
    w_bench = r2["metadata"]["w_benchmarks"]
    ks_b = np.array([p["k"] for p in w_bench], dtype=float)
    lnk_b = np.log(ks_b)
    w_poi = np.array([p["w_poi"] for p in w_bench], dtype=float)
    w_goe = np.array([p["w_goe_asymp"] for p in w_bench], dtype=float)
    w_gue = np.array([p["w_gue_asymp"] for p in w_bench], dtype=float)

    # Lookup PSL(2, F_23) Sigma_dR from Round 2
    r2_sig23_c = next(
        x for x in r2["records"]
        if x["group_label"] == "PSL(2,F_23)" and x["condition"] == "C_real_inc" and x["observable"] == "Sigma_dR"
    )
    r2_sig23_d = next(
        x for x in r2["records"]
        if x["group_label"] == "PSL(2,F_23)" and x["condition"] == "D_chiral_inc" and x["observable"] == "Sigma_dR"
    )

    # Lookup SL(2, Z/28Z)/{+-I} Sigma_diag and Heis_3(Z/16Z) Sigma_diag from Round 5
    r5_map = {(e["group_label"], e["condition"]): e for e in r5["entries"]}
    m28_c = r5_map[("SL(2,Z/28Z)/{+-I}", "C_comp_ring")]["schur_fold"]["sigma_diag"]["long_range"]
    m28_d = r5_map[("SL(2,Z/28Z)/{+-I}", "D_comp_ring")]["schur_fold"]["sigma_diag"]["long_range"]
    h16_c = r5_map[("Heis_3(Z/16Z)", "C_heis")]["schur_fold"]["sigma_diag"]["long_range"]
    h16_d = r5_map[("Heis_3(Z/16Z)", "D_heis")]["schur_fold"]["sigma_diag"]["long_range"]

    # Panel (a): W_theta(k) vs ln(k)
    ax1.plot(lnk_b, w_goe, "--", color=C_CRIMSON, lw=1.25, alpha=0.85, label="GOE asymp. (slope $2/\\pi^2 = 0.203$)")
    ax1.plot(lnk_b, w_gue, "--", color=C_NAVY, lw=1.25, alpha=0.85, label="GUE asymp. (slope $1/\\pi^2 = 0.101$)")

    series_a = [
        (r2_sig23_c["long_range"], r"$\mathrm{PSL}_2(\mathbb{F}_{23})$ Real $\Sigma_{\partial R}$", C_CRIMSON, "s", 0.0),
        (m28_c, r"$\mathrm{SL}_2(\mathbb{Z}/28)/\{\pm I\}$ Real $\widehat{\Sigma}_{\mathrm{diag}}$", C_AMBER, "^", 0.015),
        (h16_c, r"$\mathrm{Heis}_3(\mathbb{Z}/16)$ Real $\widehat{\Sigma}_{\mathrm{diag}}$", "#EA580C", "D", -0.015),
        (r2_sig23_d["long_range"], r"$\mathrm{PSL}_2(\mathbb{F}_{23})$ Chiral $\Sigma_{\partial R}$", C_NAVY, "o", 0.0),
        (m28_d, r"$\mathrm{SL}_2(\mathbb{Z}/28)/\{\pm I\}$ Chiral $\widehat{\Sigma}_{\mathrm{diag}}$", C_TEAL, "v", 0.015),
        (h16_d, r"$\mathrm{Heis}_3(\mathbb{Z}/16)$ Chiral $\widehat{\Sigma}_{\mathrm{diag}}$", C_BLUE, "P", -0.015),
    ]
    for lr, lbl, col, mk, dx in series_a:
        ks, ws, ses = w_curve_from_lr(lr)
        ax1.errorbar(
            np.log(ks) + dx, ws, yerr=ses, fmt=mk + "-", color=col,
            capsize=2.0, elinewidth=0.85, lw=1.25, ms=3.8, alpha=0.92, label=lbl
        )

    # Shaded OLS fit range k in 2..10
    ax1.axvspan(np.log(2.0), np.log(10.0), color="#E2E8F0", alpha=0.35, zorder=0)
    ax1.text(np.log(5.2), 0.04, r"OLS fit window $k \in [2, 10]$", fontsize=7.6, color=C_SLATE, ha="center")

    # Berry constant offset annotation (in clean lower white space below Chiral curves)
    ax1.annotate(
        "Berry short-orbit\nconstant offset\n(parallel slope)",
        xy=(np.log(7.0), 0.35), xytext=(np.log(4.5), 0.13),
        fontsize=7.1, color=C_NAVY, ha="center",
        arrowprops=dict(arrowstyle="->", color=C_NAVY, lw=0.85, shrinkA=2, shrinkB=3),
        bbox=dict(boxstyle="round,pad=0.20", fc="white", ec=C_GRAY, lw=0.6, alpha=0.92),
    )

    ax1.set_xlabel(r"Scale $\ln k$")
    ax1.set_ylabel(r"Unfolding-free 3-block variance $W_\theta(k)$")
    ax1.set_title(r"(a) Logarithmic Hyperuniformity & $2\times$ GOE/GUE Suppression", pad=6)
    ax1.set_xlim(-0.08, np.log(12.6))
    ax1.set_ylim(0.0, 1.38)
    ax1.set_xticks(np.log([1, 2, 3, 5, 8, 10, 12]))
    ax1.set_xticklabels(["0\n(k=1)", "0.69\n(2)", "1.10\n(3)", "1.61\n(5)", "2.08\n(8)", "2.30\n(10)", "2.48\n(12)"])
    style_ax(ax1)
    ax1.legend(loc="upper left", frameon=True, framealpha=0.94, edgecolor="#CBD5E1", fontsize=6.7, ncol=1)

    # Inset showing Poisson linear blowup vs GOE/GUE (placed cleanly above Real curves)
    ins = ax1.inset_axes([0.55, 0.63, 0.42, 0.33])
    ins.plot(ks_b, w_poi, "-.", color=C_SLATE, lw=1.2, label="Poisson")
    ins.plot(ks_b, w_goe, "--", color=C_CRIMSON, lw=1.0, label="GOE")
    ins.plot(ks_b, w_gue, "--", color=C_NAVY, lw=1.0, label="GUE")
    ks_d, ws_d, _ = w_curve_from_lr(m28_d)
    ins.plot(ks_d, ws_d, "o-", color=C_TEAL, ms=2.4, lw=1.0, label=r"$m=28$ D")
    ins.set_title(r"Linear vs. $\ln k$ ($W_{\mathrm{Poi}}(10)=5.81$)", fontsize=6.8, pad=2)
    ins.set_xlabel(r"$k$", fontsize=7.0, labelpad=1)
    ins.set_ylabel(r"$W_\theta$", fontsize=7.0, labelpad=1)
    ins.tick_params(labelsize=6.5)
    ins.spines["top"].set_visible(False)
    ins.spines["right"].set_visible(False)
    ins.grid(True, linestyle=":", alpha=0.4)
    ins.legend(loc="upper left", fontsize=6.1, frameon=False, handlelength=1.4)

    # Panel (b): Higher-order gap ratios <r^(k)> for k = 1..8
    rk_bench = r2["metadata"]["rk_benchmarks"]
    ks_rk = np.array([p["k"] for p in rk_bench], dtype=float)
    r_poi = np.array([p["r_poi"] for p in rk_bench], dtype=float)
    r_goe = np.array([p["r_large_n_goe"] if p["r_large_n_goe"] is not None else p["r_tekur_goe"] for p in rk_bench], dtype=float)
    r_gue = np.array([p["r_large_n_gue"] if p["r_large_n_gue"] is not None else p["r_tekur_gue"] for p in rk_bench], dtype=float)

    ax2.plot(ks_rk, r_poi, "-.", color=C_SLATE, lw=1.25, label="Poisson exact")
    ax2.plot(ks_rk, r_goe, "--", color=C_CRIMSON, lw=1.25, label="Tekur GOE")
    ax2.plot(ks_rk, r_gue, "--", color=C_NAVY, lw=1.25, label="Tekur GUE")

    series_b = [
        (r2_sig23_c["long_range"], r"$\mathrm{PSL}_2(\mathbb{F}_{23})$ Real $\Sigma_{\partial R}$", C_CRIMSON, "s", -0.08),
        (m28_c, r"$\mathrm{SL}_2(\mathbb{Z}/28)/\{\pm I\}$ Real $\widehat{\Sigma}_{\mathrm{diag}}$", C_AMBER, "^", 0.08),
        (r2_sig23_d["long_range"], r"$\mathrm{PSL}_2(\mathbb{F}_{23})$ Chiral $\Sigma_{\partial R}$", C_NAVY, "o", -0.08),
        (m28_d, r"$\mathrm{SL}_2(\mathbb{Z}/28)/\{\pm I\}$ Chiral $\widehat{\Sigma}_{\mathrm{diag}}$", C_TEAL, "v", 0.08),
    ]
    for lr, lbl, col, mk, dx in series_b:
        ks, rs, ses = rk_curve_from_lr(lr)
        ax2.errorbar(
            ks + dx, rs, yerr=ses, fmt=mk + "-", color=col,
            capsize=2.0, elinewidth=0.85, lw=1.25, ms=4.0, alpha=0.92, label=lbl
        )

    ax2.set_xlabel(r"Spacing order $k$")
    ax2.set_ylabel(r"Higher-order gap ratio $\langle r^{(k)} \rangle_\theta$")
    ax2.set_title(r"(b) Higher-Order Non-Overlapping Gap Ratios ($k = 1 \dots 8$)", pad=6)
    ax2.set_xlim(0.6, 8.4)
    ax2.set_ylim(0.36, 0.94)
    ax2.set_xticks(range(1, 9))
    style_ax(ax2)
    ax2.legend(loc="lower right", frameon=True, framealpha=0.92, edgecolor="#CBD5E1", fontsize=7.3)

    out = FIGS / "fig1_hyperuniform_rigidity.pdf"
    fig.savefig(out)
    plt.close(fig)
    print(f"Saved {out} ({out.stat().st_size:,} bytes)")


def build_fig2(r2, r7):
    """Figure 2: Algebraic E_0 = 1/2 scar & ghost-scar halo on H_eff vs smooth Sigma_dR at q=23."""
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.2, 4.15), constrained_layout=True)

    # Load scar profile CSV
    prof = {"H_bulk": ([], []), "H_eff": ([], []), "Sigma_dR_active": ([], [])}
    with open(RES / "round7_scar_profile_q23.csv") as f:
        for row in csv.DictReader(f):
            op = row["operator"]
            prof[op][0].append(float(row["lambda"]))
            prof[op][1].append(float(row["staircase_frac"]))

    q23_d = next(
        e for e in r7["split_band_entries"]
        if e["group_label"] == "PSL(2,F_23)" and e["condition"] == "D_chiral_inc"
    )
    delta_h = q23_d["delta_h"]
    delta_heff = q23_d["delta_heff"]

    # Panel (a): Zoomed staircase N(lambda)/D around E_0 = 0.5
    lo_x, hi_x = -0.35, 1.05
    h_lam, h_st = np.array(prof["H_bulk"][0]), np.array(prof["H_bulk"][1])
    he_lam, he_st = np.array(prof["H_eff"][0]), np.array(prof["H_eff"][1])
    sg_lam, sg_st = np.array(prof["Sigma_dR_active"][0]), np.array(prof["Sigma_dR_active"][1])

    m_h = (h_lam >= lo_x) & (h_lam <= hi_x)
    m_he = (he_lam >= lo_x) & (he_lam <= hi_x)
    m_sg = (sg_lam >= lo_x) & (sg_lam <= hi_x)

    # Shade forbidden algebraic scar [0.5 - delta_H, 0.5 + delta_H] and actual H_eff gap
    lam_below = he_lam[he_lam < 0.5][-1]
    lam_above = he_lam[he_lam > 0.5][0]
    ax1.axvspan(lam_below, lam_above, color="#FECACA", alpha=0.55, zorder=0,
                label=rf"$H_{{\mathrm{{eff}}}}$ gap $[{lam_below:.3f}, {lam_above:.3f}]$ ($227\times$ med.)")
    ax1.axvspan(0.5 - delta_h, 0.5 + delta_h, color="#EF4444", alpha=0.35, zorder=1,
                label=rf"Proven bound $E_0 \pm \delta_H$ ($\delta_H={delta_h:.4f}$)")
    ax1.axvline(0.5, color=C_CRIMSON, linestyle=":", lw=1.0, zorder=2)

    ax1.step(h_lam[m_h], h_st[m_h], where="post", color=C_SLATE, lw=1.25, alpha=0.85,
             label=r"Closed bulk $H$ ($95.5\%$ deg.)")
    ax1.step(he_lam[m_he], he_st[m_he], where="post", color=C_AMBER, lw=1.6,
             label=r"Interior $H_{\mathrm{eff}}(1/2)$ (scarred)")
    ax1.step(sg_lam[m_sg], sg_st[m_sg], where="post", color=C_TEAL, lw=1.6,
             label=r"Boundary $\Sigma_{\partial R}(1/2)$ (smooth)")

    # Annotate secondary ghost scars in [-0.15, +0.42]
    ax1.annotate(
        "Ghost scars\naligned with\n" + r"$H$ macro-gaps",
        xy=(0.19, 0.483), xytext=(-0.10, 0.62),
        fontsize=7.3, color="#92400E", ha="center",
        arrowprops=dict(arrowstyle="->", color="#92400E", lw=0.85),
        bbox=dict(boxstyle="round,pad=0.22", fc="white", ec="#F59E0B", lw=0.65, alpha=0.92),
    )

    ax1.set_xlabel(r"Eigenvalue $\lambda$")
    ax1.set_ylabel(r"Normalized staircase $N(\lambda) / D_{\mathrm{act}}$")
    ax1.set_title(r"(a) Eigenvalue Staircase Around $E_0 = 1/2$ ($\mathrm{PSL}_2(\mathbb{F}_{23})$, Chiral)", pad=6)
    ax1.set_xlim(lo_x, hi_x)
    ax1.set_ylim(0.36, 0.80)
    style_ax(ax1)
    ax1.legend(loc="lower right", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=7.0)

    # Panel (b): W_theta(k) comparing global H_eff, split sub-bands, far-lower H_eff, and Sigma_dR
    w_bench = r2["metadata"]["w_benchmarks"]
    ks_b = np.array([p["k"] for p in w_bench], dtype=float)
    lnk_b = np.log(ks_b)
    w_gue = np.array([p["w_gue_asymp"] for p in w_bench], dtype=float)
    w_goe = np.array([p["w_goe_asymp"] for p in w_bench], dtype=float)

    # Compute exact far-lower H_eff (lam < -0.2 inside middle 70% bulk) for quantitative comparison
    i0, i1 = int(np.floor(0.15 * len(he_lam))), int(np.ceil(0.85 * len(he_lam)))
    bulk_he = he_lam[i0:i1 + 1]
    far_lo = bulk_he[bulk_he < -0.2]
    th_far = 2.0 * np.arctan(far_lo)
    ws_far = []
    for k in range(1, 13):
        s1 = th_far[k:-2 * k] - th_far[:-3 * k]
        s2 = th_far[2 * k:-k] - th_far[k:-2 * k]
        s3 = th_far[3 * k:] - th_far[2 * k:-k]
        sm = s1 + s2 + s3
        eta = np.where(sm < 1e-15, 0.0, (s3 - 2 * s2 + s1) / (sm / 3.0))
        ws_far.append((k * k / 10.0) * np.mean(eta * eta))
    ws_far = np.array(ws_far)
    x_fit = np.log(np.arange(2, 11, dtype=float))
    sl_far = np.cov(x_fit, ws_far[1:10], ddof=0)[0, 1] / np.var(x_fit)

    ks_g, ws_g, ses_g = w_curve_from_lr(q23_d["heff_global_lr"])
    ks_s, ws_s, ses_s = w_curve_from_lr(q23_d["heff_combined_split"])
    ks_hi, ws_hi, ses_hi = w_curve_from_lr(q23_d["heff_upper_subband"])
    ks_sg, ws_sg, ses_sg = w_curve_from_lr(q23_d["sigma_dr_lr"])

    ax2.plot(lnk_b, w_goe, "--", color=C_CRIMSON, lw=1.1, alpha=0.75, label="GOE asymp. ($2/\\pi^2$)")
    ax2.plot(lnk_b, w_gue, "--", color=C_NAVY, lw=1.1, alpha=0.75, label="GUE asymp. ($1/\\pi^2$)")

    ax2.errorbar(np.log(ks_g), ws_g, yerr=ses_g, fmt="s-", color=C_CRIMSON, capsize=2.0, elinewidth=0.8,
                 ms=3.8, label=rf"Global $H_{{\mathrm{{eff}}}}$ ($\mathrm{{sl}}={q23_d['heff_global_lr']['slope_w']:.2f}$)")
    ax2.errorbar(np.log(ks_s) + 0.015, ws_s, yerr=ses_s, fmt="D-", color=C_AMBER, capsize=2.0, elinewidth=0.8,
                 ms=3.6, label=rf"Split at $0.5$ pooled ($\mathrm{{sl}}={q23_d['heff_combined_split']['slope_w']:.2f}$)")
    ax2.errorbar(np.log(ks_hi) - 0.015, ws_hi, yerr=ses_hi, fmt="^-", color=C_PURPLE, capsize=2.0, elinewidth=0.8,
                 ms=3.8, label=rf"$H_{{\mathrm{{eff}}}}$ upper $\lambda>0.5$ ($\mathrm{{sl}}={q23_d['heff_upper_subband']['slope_w']:.2f}$)")
    ax2.plot(np.log(ks_b), ws_far, "v-", color=C_BLUE, ms=3.8, lw=1.35,
             label=rf"$H_{{\mathrm{{eff}}}}$ far-lower $\lambda<-0.2$ ($\mathrm{{sl}}={sl_far:.3f}$)")
    ax2.errorbar(np.log(ks_sg), ws_sg, yerr=ses_sg, fmt="o-", color=C_TEAL, capsize=2.0, elinewidth=0.85,
                 ms=4.0, label=rf"Boundary $\Sigma_{{\partial R}}$ ($\mathrm{{sl}}={q23_d['sigma_dr_lr']['slope_w']:.3f}$)")

    ax2.set_yscale("log")
    ax2.set_xlabel(r"Scale $\ln k$")
    ax2.set_ylabel(r"$W_\theta(k)$ (log scale)")
    ax2.set_title(r"(b) Scar Inflation on $H_{\mathrm{eff}}$ vs. Halo-Free Recovery & $\Sigma_{\partial R}$", pad=6)
    ax2.set_xlim(-0.08, np.log(12.6))
    ax2.set_ylim(0.11, 13.0)
    ax2.set_xticks(np.log([1, 2, 3, 5, 8, 10, 12]))
    ax2.set_xticklabels(["0\n(k=1)", "0.69\n(2)", "1.10\n(3)", "1.61\n(5)", "2.08\n(8)", "2.30\n(10)", "2.48\n(12)"])
    style_ax(ax2)
    ax2.legend(loc="upper left", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=6.9)

    out = FIGS / "fig2_bulk_boundary_scar.pdf"
    fig.savefig(out)
    plt.close(fig)
    print(f"Saved {out} ({out.stat().st_size:,} bytes)")


def build_fig3(r3, r4):
    """Figure 3: Eigenvector Porter-Thomas Born law, nodal suppression & Cut-Gram whitening blowup."""
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.2, 4.15), constrained_layout=True)

    # Panel (a): Load Round 3 Sigma_dR histograms + Round 7 H_eff histograms at q = 23
    h3 = {}
    with open(RES / "round3_pt_histograms.csv") as f:
        header = f.readline().strip().split(",")
        assert len(header) == 14
        for raw_line in f:
            parts = raw_line.strip().split(",")
            if len(parts) == 15:
                parts = [parts[0], parts[1] + "," + parts[2]] + parts[3:]
            assert len(parts) == 14
            row = dict(zip(header, parts))
            if row["group_label"] == "PSL(2,F_23)":
                key = (row["condition"], row["observable"])
                h3.setdefault(key, []).append((float(row["x_mid"]), float(row["pdf_emp"])))
    with open(RES / "round7_heff_pt_q23.csv") as f:
        for row in csv.DictReader(f):
            key = (row["condition"], row["observable"])
            h3.setdefault(key, []).append((float(row["x_mid"]), float(row["pdf_emp"])))

    x_grid = np.linspace(0.02, 6.0, 400)
    pdf_gue = np.exp(-x_grid)
    pdf_goe = np.exp(-0.5 * x_grid) / np.sqrt(2.0 * np.pi * x_grid)

    ax1.plot(x_grid, pdf_gue, "--", color=C_NAVY, lw=1.4, label="Exact GUE Porter\u2013Thomas $e^{-x}$")
    ax1.plot(x_grid, pdf_goe, "--", color=C_CRIMSON, lw=1.4, label=r"Exact GOE $(2\pi x)^{-1/2}e^{-x/2}$")

    r3_23_d = next(f for f in r3["folds"] if f["modulus"] == 23 and f["condition"] == "D_chiral_inc")
    r3_23_c = next(f for f in r3["folds"] if f["modulus"] == 23 and f["condition"] == "C_real_inc")
    ks_gue_heff = r3_23_d["heff_stats"]["ks_gue"]
    ks_goe_heff = r3_23_c["heff_stats"]["ks_goe"]
    i2_sig_d = r3_23_d["sigma_stats"]["i2_tilde_mean"]
    i2_sig_c = r3_23_c["sigma_stats"]["i2_tilde_mean"]
    fnod_c = r3_23_c["heff_stats"]["f_nodal"]
    fnod_d = r3_23_d["heff_stats"]["f_nodal"]

    for (cond, obs), lbl, col, mk in [
        (("D_chiral_inc", "H_eff"), rf"Chiral $H_{{\mathrm{{eff}}}}$ ($\mathrm{{KS}}_{{\mathrm{{GUE}}}}={ks_gue_heff:.4f}$)", C_NAVY, "o"),
        (("D_chiral_inc", "Sigma_dR"), rf"Chiral $\Sigma_{{\partial R}}$ ($\langle\widetilde{{I}}_2\rangle={i2_sig_d:.2f}$)", C_TEAL, "^"),
        (("C_real_inc", "H_eff"), rf"Real $H_{{\mathrm{{eff}}}}$ ($\mathrm{{KS}}_{{\mathrm{{GOE}}}}={ks_goe_heff:.4f}$)", C_CRIMSON, "s"),
        (("C_real_inc", "Sigma_dR"), rf"Real $\Sigma_{{\partial R}}$ ($\langle\widetilde{{I}}_2\rangle={i2_sig_c:.2f}$)", C_AMBER, "v"),
    ]:
        pts = sorted(h3[(cond, obs)])
        xs = np.array([p[0] for p in pts])
        ys = np.array([p[1] for p in pts])
        mask = ys > 0
        ax1.plot(xs[mask], ys[mask], mk + "-", color=col, ms=3.3, lw=1.15, alpha=0.9, label=lbl)

    ax1.annotate(
        "Real GOE nodal spike\n" + rf"($f_{{\mathrm{{nodal}}}} = {fnod_c:.3f}$ vs. ${fnod_d:.3f}$)",
        xy=(0.08, 1.55), xytext=(1.35, 1.75),
        fontsize=7.3, color=C_CRIMSON, ha="left",
        arrowprops=dict(arrowstyle="->", color=C_CRIMSON, lw=0.85),
        bbox=dict(boxstyle="round,pad=0.22", fc="white", ec=C_CRIMSON, lw=0.6, alpha=0.92),
    )

    ax1.set_yscale("log")
    ax1.set_xlabel(r"Subspace-normalized Born intensity $x = (D_{\mathrm{act}}/p_u)|\psi_{k,u}|^2$")
    ax1.set_ylabel(r"Empirical density $P(x)$ (log scale)")
    ax1.set_title("(a) Porter\u2013Thomas Born Law & Nodal Suppression ($\\mathrm{PSL}_2(\\mathbb{F}_{23})$)", pad=6)
    ax1.set_xlim(0.0, 6.0)
    ax1.set_ylim(1.5e-3, 4.5)
    style_ax(ax1)
    ax1.legend(loc="lower left", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=7.0)

    # Panel (b): Round 4 normalization comparison on SL(2, Z/24Z)/{+-I} Chiral directly from JSON
    f4_24 = next(x for x in r4["folds"] if x["modulus"] == 24 and x["condition"] == "D_comp_ring")
    h4 = {
        "Sigma_raw": [(b["x_mid"], b["pdf_emp"]) for b in f4_24["sigma_raw"]["eigen_stats"]["histogram"]],
        "Sigma_diag": [(b["x_mid"], b["pdf_emp"]) for b in f4_24["sigma_diag"]["eigen_stats"]["histogram"]],
        "Sigma_gram": [(b["x_mid"], b["pdf_emp"]) for b in f4_24["sigma_gram"]["eigen_stats"]["histogram"]],
    }
    i2_raw = f4_24["sigma_raw"]["eigen_stats"]["i2_tilde_mean"]
    i2_diag = f4_24["sigma_diag"]["eigen_stats"]["i2_tilde_mean"]
    i2_gram = f4_24["sigma_gram"]["eigen_stats"]["i2_tilde_mean"]
    i3_raw = f4_24["sigma_raw"]["eigen_stats"]["i3_tilde_mean"]
    i3_diag = f4_24["sigma_diag"]["eigen_stats"]["i3_tilde_mean"]
    i3_gram = f4_24["sigma_gram"]["eigen_stats"]["i3_tilde_mean"]
    cond_g = f4_24["cut_gram"]["gamma_max"] / f4_24["cut_gram"]["gamma_min_pos"]

    ax2.plot(x_grid, pdf_gue, "--", color=C_NAVY, lw=1.4, label=r"Exact GUE $e^{-x}$ ($\widetilde{I}_2=2, \widetilde{I}_3=6$)")
    for op, lbl, col, mk in [
        ("Sigma_raw", rf"$\Sigma_{{\partial R}}$ ($\widetilde{{I}}_2={i2_raw:.2f}, \widetilde{{I}}_3={i3_raw:.1f}$)", C_TEAL, "o"),
        ("Sigma_diag", rf"$\widehat{{\Sigma}}_{{\mathrm{{diag}}}}$ ($\widetilde{{I}}_2={i2_diag:.2f}, \widetilde{{I}}_3={i3_diag:.1f}$)", C_BLUE, "^"),
        ("Sigma_gram", rf"$\widehat{{\Sigma}}_{{\mathrm{{gram}}}}$ ($\widetilde{{I}}_2={i2_gram:.2f}, \widetilde{{I}}_3={i3_gram:.1f}$)", C_CRIMSON, "D"),
    ]:
        pts = sorted(h4[op])
        xs = np.array([p[0] for p in pts])
        ys = np.array([p[1] for p in pts])
        mask = ys > 0
        ax2.plot(xs[mask], ys[mask], mk + "-", color=col, ms=3.4, lw=1.25, alpha=0.92, label=lbl)

    ax2.set_yscale("log")
    ax2.set_xlabel(r"Subspace-normalized Born intensity $x$")
    ax2.set_ylabel(r"Empirical density $P(x)$ (log scale)")
    ax2.set_title(r"(b) Cut-Gram Whitening Instability ($\mathrm{SL}_2(\mathbb{Z}/24)/\{\pm I\}$, Chiral)", pad=6)
    ax2.set_xlim(0.0, 6.0)
    ax2.set_ylim(1.5e-3, 4.5)
    style_ax(ax2)
    ax2.legend(loc="lower left", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=7.1)

    # Inset showing I_3 explosion under Cut-Gram whitening
    ins = ax2.inset_axes([0.55, 0.54, 0.42, 0.40])
    labels_bar = [r"GUE", r"$\Sigma_{\partial R}$", r"$\widehat{\Sigma}_{\mathrm{diag}}$", r"$\widehat{\Sigma}_{\mathrm{gram}}$"]
    vals_bar = [6.0, i3_raw, i3_diag, i3_gram]
    cols_bar = [C_NAVY, C_TEAL, C_BLUE, C_CRIMSON]
    bars = ins.bar(range(4), vals_bar, color=cols_bar, width=0.62, edgecolor="white", lw=0.6)
    ins.set_yscale("log")
    ins.set_ylim(3.0, 600.0)
    ins.set_xticks(range(4))
    ins.set_xticklabels(labels_bar, fontsize=6.6)
    ins.set_ylabel(r"$\langle \widetilde{I}_3 \rangle$", fontsize=7.0, labelpad=1)
    cond_exp = int(np.floor(np.log10(cond_g)))
    cond_mant = cond_g / (10.0 ** cond_exp)
    ins.set_title(rf"$\kappa(G_{{\mathrm{{cut}}}}) \approx {cond_mant:.1f}\times 10^{{{cond_exp}}}$", fontsize=6.9, pad=2)
    ins.tick_params(axis="y", labelsize=6.4)
    ins.spines["top"].set_visible(False)
    ins.spines["right"].set_visible(False)
    for b, v in zip(bars, vals_bar):
        ins.text(b.get_x() + b.get_width() / 2.0, v * 1.18, f"{v:.0f}" if v >= 10 else f"{v:.0f}",
                 ha="center", va="bottom", fontsize=6.3, color="#1E293B")

    out = FIGS / "fig3_porter_thomas_and_whitening.pdf"
    fig.savefig(out)
    plt.close(fig)
    print(f"Saved {out} ({out.stat().st_size:,} bytes)")


def build_fig4(r2, r5, r6, r7):
    """Figure 4: (a) Asymptotic ladders, (b) E_0 shift robustness, (c)-(d) 2D vs 3D dimensional bifurcation."""
    fig, ((ax1, ax2), (ax3, ax4)) = plt.subplots(2, 2, figsize=(10.4, 7.2), constrained_layout=True)

    # ---- Panel (a): Finite-size convergence of slope_W on Tracks 1 & 2 ----
    r2_sig = {
        (x["group_label"], x["condition"]): x["long_range"]
        for x in r2["records"] if x["observable"] == "Sigma_dR"
    }
    r5_map = {(e["group_label"], e["condition"]): e for e in r5["entries"]}

    t1_d_act, t1_sl_d, t1_se_d, t1_sl_c, t1_se_c = [], [], [], [], []
    for q in [13, 17, 19, 23]:
        g = f"PSL(2,F_{q})"
        lrd = r2_sig[(g, "D_chiral_inc")]
        lrc = r2_sig[(g, "C_real_inc")]
        t1_d_act.append(lrd["d_active"])
        t1_sl_d.append(lrd["slope_w"])
        t1_se_d.append(lrd["se_jack_slope_w"])
        t1_sl_c.append(lrc["slope_w"])
        t1_se_c.append(lrc["se_jack_slope_w"])

    t2_d_act, t2_sl_d, t2_se_d, t2_sl_c, t2_se_c = [], [], [], [], []
    for m in [16, 20, 24]:
        g = f"PSL(2,Z/{m}Z)"
        lrd = r2_sig[(g, "D_comp_ring")]
        lrc = r2_sig[(g, "C_comp_ring")]
        t2_d_act.append(lrd["d_active"])
        t2_sl_d.append(lrd["slope_w"])
        t2_se_d.append(lrd["se_jack_slope_w"])
        t2_sl_c.append(lrc["slope_w"])
        t2_se_c.append(lrc["se_jack_slope_w"])
    # Append m = 28 from Round 5
    e28_d = r5_map[("SL(2,Z/28Z)/{+-I}", "D_comp_ring")]["schur_fold"]
    e28_c = r5_map[("SL(2,Z/28Z)/{+-I}", "C_comp_ring")]["schur_fold"]
    t2_d_act.append(e28_d["sigma_raw"]["long_range"]["d_active"])
    t2_sl_d.append(e28_d["sigma_raw"]["long_range"]["slope_w"])
    t2_se_d.append(e28_d["sigma_raw"]["long_range"]["se_jack_slope_w"])
    t2_sl_c.append(e28_c["sigma_raw"]["long_range"]["slope_w"])
    t2_se_c.append(e28_c["sigma_raw"]["long_range"]["se_jack_slope_w"])

    ax1.axhline(SLOPE_GOE, color=C_CRIMSON, linestyle="--", lw=1.15, alpha=0.8, label=r"GOE $2/\pi^2 = 0.203$")
    ax1.axhline(SLOPE_GUE, color=C_NAVY, linestyle="--", lw=1.15, alpha=0.8, label=r"GUE $1/\pi^2 = 0.101$")

    ax1.errorbar(t1_d_act, t1_sl_c, yerr=t1_se_c, fmt="s--", color=C_CRIMSON, capsize=2.2, elinewidth=0.85,
                 alpha=0.8, ms=4.2, label=r"$\mathrm{PSL}_2(\mathbb{F}_q)$ Real $\Sigma_{\partial R}$")
    ax1.errorbar(t2_d_act, t2_sl_c, yerr=t2_se_c, fmt="^--", color=C_AMBER, capsize=2.2, elinewidth=0.85,
                 alpha=0.8, ms=4.2, label=r"$\mathrm{SL}_2(\mathbb{Z}/m)/\{\pm I\}$ Real $\Sigma_{\partial R}$")
    ax1.errorbar(t1_d_act, t1_sl_d, yerr=t1_se_d, fmt="o-", color=C_NAVY, capsize=2.2, elinewidth=0.95,
                 ms=4.6, label=r"$\mathrm{PSL}_2(\mathbb{F}_q)$ Chiral $\Sigma_{\partial R}$")
    ax1.errorbar(t2_d_act, t2_sl_d, yerr=t2_se_d, fmt="v-", color=C_TEAL, capsize=2.2, elinewidth=0.95,
                 ms=4.6, label=r"$\mathrm{SL}_2(\mathbb{Z}/m)/\{\pm I\}$ Chiral $\Sigma_{\partial R}$")
    # Highlight m=28 Sigma_diag point
    lr28_diag = e28_d["sigma_diag"]["long_range"]
    ax1.errorbar([lr28_diag["d_active"] + 55], [lr28_diag["slope_w"]], yerr=[lr28_diag["se_jack_slope_w"]],
                 fmt="*", color=C_BLUE, ms=8.0, capsize=2.5, elinewidth=1.0, zorder=5,
                 label=rf"$m=28$ Chiral $\widehat{{\Sigma}}_{{\mathrm{{diag}}}}$ (${lr28_diag['slope_w']:.4f}$)")

    ax1.set_xlabel(r"Active boundary dimension $D_{\mathrm{act}}$")
    ax1.set_ylabel(r"Hyperuniform slope $\mathrm{slope}_W$ ($k \in [2,10]$)")
    ax1.set_title(r"(a) Finite-Size Convergence on Prime-Field & Prime-Free Ladders", pad=6)
    ax1.set_xlim(350, 3720)
    ax1.set_ylim(0.0, 0.85)
    style_ax(ax1)
    ax1.legend(loc="upper right", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=6.7)

    # ---- Panel (b): Rational shift E_0 invariance sweep ----
    e0_labels = ["-1/3", "+1/3", "+1/2", "+3/2"]
    x_pos = np.arange(len(e0_labels), dtype=float)
    e0_map = {(e["group_label"], e["condition"], e["e0_label"]): e for e in r7["e0_sweep_entries"]}

    ax2.axhline(SLOPE_GOE, color=C_CRIMSON, linestyle="--", lw=1.15, alpha=0.8, label=r"GOE $2/\pi^2$")
    ax2.axhline(SLOPE_GUE, color=C_NAVY, linestyle="--", lw=1.15, alpha=0.8, label=r"GUE $1/\pi^2$")
    ax2.axvspan(-0.35, 2.35, color="#DCFCE7", alpha=0.35, zorder=0)
    ax2.text(1.0, 0.025, "Central bulk shifts (plateau)", fontsize=7.3, color="#166534", ha="center")
    ax2.text(3.0, 0.025, "Off-center\nshoulder", fontsize=7.0, color=C_SLATE, ha="center")

    shift_series = [
        ("PSL(2,F_23)", "C_real_inc", "sigma_dr", r"$\mathbb{F}_{23}$ Real $\Sigma_{\partial R}$", C_CRIMSON, "s", -0.18),
        ("SL(2,Z/24Z)/{+-I}", "C_comp_ring", "sigma_dr", r"$\mathbb{Z}/24$ Real $\Sigma_{\partial R}$", C_AMBER, "^", -0.06),
        ("PSL(2,F_23)", "D_chiral_inc", "sigma_dr", r"$\mathbb{F}_{23}$ Chiral $\Sigma_{\partial R}$", C_NAVY, "o", +0.06),
        ("SL(2,Z/24Z)/{+-I}", "D_comp_ring", "sigma_dr", r"$\mathbb{Z}/24$ Chiral $\Sigma_{\partial R}$", C_TEAL, "v", +0.18),
    ]
    for grp, cond, opk, lbl, col, mk, dx in shift_series:
        ys = [e0_map[(grp, cond, lab)][opk]["long_range"]["slope_w"] for lab in e0_labels]
        es = [e0_map[(grp, cond, lab)][opk]["long_range"]["se_jack_slope_w"] for lab in e0_labels]
        ax2.errorbar(x_pos + dx, ys, yerr=es, fmt=mk + "-", color=col, capsize=2.2, elinewidth=0.9,
                     ms=4.5, alpha=0.92, label=lbl)

    ax2.set_xticks(x_pos)
    ax2.set_xticklabels([r"$E_0 = -1/3$", r"$E_0 = +1/3$", r"$E_0 = +1/2$", r"$E_0 = +3/2$"])
    ax2.set_ylabel(r"Hyperuniform slope $\mathrm{slope}_W$")
    ax2.set_title(r"(b) Rational Shift Invariance ($E_0 \in \mathbb{Q} \setminus \mathbb{Z}$, $\Sigma_{\partial R}$)", pad=6)
    ax2.set_xlim(-0.45, 3.45)
    ax2.set_ylim(0.0, 0.72)
    style_ax(ax2)
    ax2.legend(loc="upper left", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=6.9)

    # ---- Panels (c) & (d): 2x2 Crystal Dimensional Bifurcation (Chiral D) ----
    r6_map = {(e["quadrant"], e["modulus"], e["condition"]): e for e in r6["entries"]}

    # Q1: 2D p3_m Planar (from Round 5)
    q1_m = [r5_map[(f"p3_{m}", "D_p3")]["m"] for m in [20, 28, 36, 44]]
    q1_sig_i2 = [r5_map[(f"p3_{m}", "D_p3")]["schur_fold"]["sigma_raw"]["eigen_stats"]["i2_tilde_mean"] for m in [20, 28, 36, 44]]
    q1_sig_i2e = [r5_map[(f"p3_{m}", "D_p3")]["schur_fold"]["sigma_raw"]["eigen_stats"]["i2_tilde_se_jack"] for m in [20, 28, 36, 44]]
    q1_sig_sl = [r5_map[(f"p3_{m}", "D_p3")]["schur_fold"]["sigma_raw"]["long_range"]["slope_w"] for m in [20, 28, 36, 44]]
    q1_sig_sle = [r5_map[(f"p3_{m}", "D_p3")]["schur_fold"]["sigma_raw"]["long_range"]["se_jack_slope_w"] for m in [20, 28, 36, 44]]

    # Q2: 2D p3_m Sheared (from Round 6)
    q2_m = [r6_map[("Q2_2D_shear", m, "D_p3_shear")]["m"] for m in [20, 28, 36, 44]]
    q2_gc_i2 = [r6_map[("Q2_2D_shear", m, "D_p3_shear")]["dirichlet_gc"]["eigen_stats"]["i2_tilde_mean"] for m in [20, 28, 36, 44]]
    q2_gc_i2e = [r6_map[("Q2_2D_shear", m, "D_p3_shear")]["dirichlet_gc"]["eigen_stats"]["i2_tilde_se_jack"] for m in [20, 28, 36, 44]]
    q2_sig_i2 = [r6_map[("Q2_2D_shear", m, "D_p3_shear")]["schur_fold"]["sigma_raw"]["eigen_stats"]["i2_tilde_mean"] for m in [20, 28, 36, 44]]
    q2_sig_i2e = [r6_map[("Q2_2D_shear", m, "D_p3_shear")]["schur_fold"]["sigma_raw"]["eigen_stats"]["i2_tilde_se_jack"] for m in [20, 28, 36, 44]]
    q2_sig_sl = [r6_map[("Q2_2D_shear", m, "D_p3_shear")]["schur_fold"]["sigma_raw"]["long_range"]["slope_w"] for m in [20, 28, 36, 44]]
    q2_sig_sle = [r6_map[("Q2_2D_shear", m, "D_p3_shear")]["schur_fold"]["sigma_raw"]["long_range"]["se_jack_slope_w"] for m in [20, 28, 36, 44]]

    # Q3: 3D c3_m Planar (from Round 6)
    q3_m = [r6_map[("Q3_3D_planar", m, "D_c3_planar")]["m"] for m in [8, 10, 12]]
    q3_gc_i2 = [r6_map[("Q3_3D_planar", m, "D_c3_planar")]["dirichlet_gc"]["eigen_stats"]["i2_tilde_mean"] for m in [8, 10, 12]]
    q3_gc_i2e = [r6_map[("Q3_3D_planar", m, "D_c3_planar")]["dirichlet_gc"]["eigen_stats"]["i2_tilde_se_jack"] for m in [8, 10, 12]]
    q3_gc_sl = [r6_map[("Q3_3D_planar", m, "D_c3_planar")]["dirichlet_gc"]["long_range"]["slope_w"] for m in [8, 10, 12]]
    q3_gc_sle = [r6_map[("Q3_3D_planar", m, "D_c3_planar")]["dirichlet_gc"]["long_range"]["se_jack_slope_w"] for m in [8, 10, 12]]
    q3_sig_i2 = [r6_map[("Q3_3D_planar", m, "D_c3_planar")]["schur_fold"]["sigma_raw"]["eigen_stats"]["i2_tilde_mean"] for m in [8, 10, 12]]
    q3_sig_i2e = [r6_map[("Q3_3D_planar", m, "D_c3_planar")]["schur_fold"]["sigma_raw"]["eigen_stats"]["i2_tilde_se_jack"] for m in [8, 10, 12]]
    q3_sig_sl = [r6_map[("Q3_3D_planar", m, "D_c3_planar")]["schur_fold"]["sigma_raw"]["long_range"]["slope_w"] for m in [8, 10, 12]]
    q3_sig_sle = [r6_map[("Q3_3D_planar", m, "D_c3_planar")]["schur_fold"]["sigma_raw"]["long_range"]["se_jack_slope_w"] for m in [8, 10, 12]]

    # Q4: 3D c3_m Sheared (from Round 6)
    q4_m = [r6_map[("Q4_3D_shear", m, "D_c3_shear")]["m"] for m in [8, 10, 12]]
    q4_sig_i2 = [r6_map[("Q4_3D_shear", m, "D_c3_shear")]["schur_fold"]["sigma_raw"]["eigen_stats"]["i2_tilde_mean"] for m in [8, 10, 12]]
    q4_sig_i2e = [r6_map[("Q4_3D_shear", m, "D_c3_shear")]["schur_fold"]["sigma_raw"]["eigen_stats"]["i2_tilde_se_jack"] for m in [8, 10, 12]]
    q4_sig_sl = [r6_map[("Q4_3D_shear", m, "D_c3_shear")]["schur_fold"]["sigma_raw"]["long_range"]["slope_w"] for m in [8, 10, 12]]
    q4_sig_sle = [r6_map[("Q4_3D_shear", m, "D_c3_shear")]["schur_fold"]["sigma_raw"]["long_range"]["se_jack_slope_w"] for m in [8, 10, 12]]

    # Heis_3 (d=4, from Round 5)
    heis_m = [r5_map[(f"Heis_3(Z/{m}Z)", "D_heis")]["m"] for m in [12, 16]]
    heis_i2 = [r5_map[(f"Heis_3(Z/{m}Z)", "D_heis")]["schur_fold"]["sigma_diag"]["eigen_stats"]["i2_tilde_mean"] for m in [12, 16]]
    heis_i2e = [r5_map[(f"Heis_3(Z/{m}Z)", "D_heis")]["schur_fold"]["sigma_diag"]["eigen_stats"]["i2_tilde_se_jack"] for m in [12, 16]]
    heis_sl = [r5_map[(f"Heis_3(Z/{m}Z)", "D_heis")]["schur_fold"]["sigma_diag"]["long_range"]["slope_w"] for m in [12, 16]]
    heis_sle = [r5_map[(f"Heis_3(Z/{m}Z)", "D_heis")]["schur_fold"]["sigma_diag"]["long_range"]["se_jack_slope_w"] for m in [12, 16]]

    # Panel (c): <I_2_tilde> vs M (log y)
    ax3.axhline(2.0, color=C_NAVY, linestyle="--", lw=1.1, alpha=0.8, label=r"Haar GUE $\widetilde{I}_2 = 2.0$")
    ax3.errorbar(q2_m, q2_gc_i2, yerr=q2_gc_i2e, fmt="s-", color=C_CRIMSON, capsize=2.2, elinewidth=0.9,
                 label=r"Q2: 2D $p3_m$ Shear ($H_{RR}^{\mathrm{gc}}$, localizes)")
    ax3.errorbar(q2_m, q2_sig_i2, yerr=q2_sig_i2e, fmt="D--", color="#EA580C", capsize=2.2, elinewidth=0.9,
                 label=r"Q2: 2D $p3_m$ Shear ($\Sigma_{\partial R}$, localizes)")
    ax3.errorbar(q1_m, q1_sig_i2, yerr=q1_sig_i2e, fmt="^:", color=C_AMBER, capsize=2.2, elinewidth=0.9,
                 label=r"Q1: 2D $p3_m$ Planar ($\Sigma_{\partial R}$)")
    ax3.errorbar(q4_m, q4_sig_i2, yerr=q4_sig_i2e, fmt="v--", color=C_PURPLE, capsize=2.2, elinewidth=0.9,
                 label=r"Q4: 3D $c3_m$ Shear ($\Sigma_{\partial R}$)")
    ax3.errorbar(q3_m, q3_gc_i2, yerr=q3_gc_i2e, fmt="o-", color=C_NAVY, capsize=2.2, elinewidth=0.9,
                 label=r"Q3: 3D $c3_m$ Planar ($H_{RR}^{\mathrm{gc}}$, deloc.)")
    ax3.errorbar(heis_m, heis_i2, yerr=heis_i2e, fmt="P-", color=C_TEAL, capsize=2.2, elinewidth=0.9,
                 label=r"$d=4\ \mathrm{Heis}_3$ ($\widehat{\Sigma}_{\mathrm{diag}}$, deloc.)")

    ax3.set_yscale("log")
    ax3.set_xlabel(r"Interior system size $M = N / 2$")
    ax3.set_ylabel(r"Normalized IPR $\langle \widetilde{I}_2 \rangle$ (log scale)")
    ax3.set_title(r"(c) 2D Anderson Localization vs. 3D/4D Delocalization (Chiral)", pad=6)
    ax3.set_xlim(480, 3120)
    ax3.set_ylim(1.65, 130.0)
    style_ax(ax3)
    ax3.legend(loc="upper left", frameon=True, framealpha=0.94, edgecolor="#CBD5E1", fontsize=6.5, ncol=2)

    # Panel (d): slope_W vs M for the 2x2 crystal factorial + Heis_3
    ax4.axhline(SLOPE_GOE, color=C_CRIMSON, linestyle="--", lw=1.1, alpha=0.8, label=r"GOE $2/\pi^2 = 0.203$")
    ax4.axhline(SLOPE_GUE, color=C_NAVY, linestyle="--", lw=1.1, alpha=0.8, label=r"GUE $1/\pi^2 = 0.101$")
    ax4.errorbar(q1_m, q1_sig_sl, yerr=q1_sig_sle, fmt="^:", color=C_AMBER, capsize=2.2, elinewidth=0.9,
                 label=r"Q1: 2D $p3_m$ Planar ($\Sigma_{\partial R}$, stalls)")
    ax4.errorbar(q2_m, q2_sig_sl, yerr=q2_sig_sle, fmt="D--", color=C_CRIMSON, capsize=2.2, elinewidth=0.9,
                 label=r"Q2: 2D $p3_m$ Shear ($\Sigma_{\partial R}$, worsens)")
    ax4.errorbar(q3_m, q3_gc_sl, yerr=q3_gc_sle, fmt="o-", color=C_NAVY, capsize=2.2, elinewidth=0.95,
                 label=r"Q3: 3D $c3_m$ Planar ($H_{RR}^{\mathrm{gc}} \to 0.112$)")
    ax4.errorbar(q3_m, q3_sig_sl, yerr=q3_sig_sle, fmt="s--", color=C_BLUE, capsize=2.2, elinewidth=0.85,
                 alpha=0.85, label=r"Q3: 3D $c3_m$ Planar ($\Sigma_{\partial R} \to 0.154$)")
    ax4.errorbar(q4_m, q4_sig_sl, yerr=q4_sig_sle, fmt="v-", color=C_PURPLE, capsize=2.2, elinewidth=0.95,
                 label=r"Q4: 3D $c3_m$ Shear ($\Sigma_{\partial R} \to 0.131$)")
    ax4.errorbar(heis_m, heis_sl, yerr=heis_sle, fmt="P-", color=C_TEAL, capsize=2.2, elinewidth=0.95,
                 label=r"$d=4\ \mathrm{Heis}_3$ ($\widehat{\Sigma}_{\mathrm{diag}} \to 0.093$)")

    ax4.set_xlabel(r"Interior system size $M = N / 2$")
    ax4.set_ylabel(r"Hyperuniform slope $\mathrm{slope}_W$")
    ax4.set_title(r"(d) $2 \times 2$ Dimensional Transition in Long-Range Rigidity (Chiral)", pad=6)
    ax4.set_xlim(480, 3120)
    ax4.set_ylim(0.0, 2.30)
    style_ax(ax4)
    ax4.legend(loc="upper right", frameon=True, framealpha=0.94, edgecolor="#CBD5E1", fontsize=6.5)

    out = FIGS / "fig4_scaling_and_dimensional_transition.pdf"
    fig.savefig(out)
    plt.close(fig)
    print(f"Saved {out} ({out.stat().st_size:,} bytes)")


def main():
    r2 = json.loads((RES / "round2_metrics.json").read_text())
    r3 = json.loads((RES / "round3_metrics.json").read_text())
    r4 = json.loads((RES / "round4_metrics.json").read_text())
    r5 = json.loads((RES / "round5_metrics.json").read_text())
    r6 = json.loads((RES / "round6_metrics.json").read_text())
    r7 = json.loads((RES / "round7_metrics.json").read_text())

    build_fig1(r2, r5)
    build_fig2(r2, r7)
    build_fig3(r3, r4)
    build_fig4(r2, r5, r6, r7)
    print("All 4 vector PDF figures generated successfully.")


if __name__ == "__main__":
    main()
