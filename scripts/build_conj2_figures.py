#!/usr/bin/env python3
"""Deterministic vector PDF figure generator for Part II (Conjecture 2) of monograph_master.tex.

Reads exclusively from frozen JSON/CSV artifacts under results/ and produces:
  - figures/fig5_lax_memory_and_modes.pdf
  - figures/fig6_hydro_isotropy_and_2d.pdf
  - figures/fig7_shocks_and_focusing.pdf
  - figures/fig8_subriemannian_heis.pdf
"""

import csv
import json
import os
from collections import defaultdict
from pathlib import Path

os.environ.setdefault("MPLCONFIGDIR", "/tmp/mpl_cache_conjecture2")

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

ROOT = Path(__file__).resolve().parents[1]
RES = ROOT / "results"
FIGS = ROOT / "figures"
FIGS.mkdir(parents=True, exist_ok=True)

# Match Part I archival academic styling verbatim (serif typography, embedded TrueType fonts).
plt.rcParams.update({
    "font.family": "serif",
    "font.serif": ["DejaVu Serif", "Times New Roman", "serif"],
    "mathtext.fontset": "stix",
    "font.size": 9.5,
    "axes.titlesize": 10.0,
    "axes.labelsize": 9.5,
    "xtick.labelsize": 8.5,
    "ytick.labelsize": 8.5,
    "legend.fontsize": 7.6,
    "figure.titlesize": 10.5,
    "axes.linewidth": 0.8,
    "lines.linewidth": 1.45,
    "lines.markersize": 4.2,
    "pdf.fonttype": 42,
    "ps.fonttype": 42,
    "savefig.bbox": "tight",
    "savefig.pad_inches": 0.06,
})

# Colorblind-safe academic palette matching scripts/build_figures.py
C_NAVY = "#1B365D"
C_TEAL = "#0D9488"
C_BLUE = "#2563EB"
C_CRIMSON = "#B91C1C"
C_AMBER = "#D97706"
C_PURPLE = "#7C3AED"
C_SLATE = "#475569"
C_GRAY = "#94A3B8"


def style_ax(ax):
    ax.spines["top"].set_visible(False)
    ax.spines["right"].set_visible(False)
    ax.grid(True, linestyle=":", linewidth=0.55, alpha=0.45, color="#94A3B8")


def load_csv_grouped(path: Path, key_col: str):
    groups = defaultdict(list)
    with open(path) as f:
        for row in csv.DictReader(f):
            groups[row[key_col]].append(row)
    return groups


def build_fig5(r1_json):
    """Figure 5: Track A Superoperator Lax Defect, Nakajima-Zwanzig Memory Decay & Fourier Modes."""
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.2, 4.25), constrained_layout=True)

    # Load memory kernel CSV grouped by (group_label, condition)
    mk = defaultdict(list)
    with open(RES / "conj2_round1_memory_kernels.csv") as f:
        for row in csv.DictReader(f):
            mk[(row["group_label"], row["condition"])].append(row)

    def get_curve(gl, cond, col):
        xs, ys = [], []
        for r in mk[(gl, cond)]:
            if r[col] != "":
                xs.append(int(r["step"]))
                ys.append(float(r[col]))
        return np.array(xs, dtype=float), np.array(ys, dtype=float)

    # Panel (a): ||K_j||_F / sqrt(K) on log scale + inset of semi_10(n)
    series_k = [
        ("c3_12", "A_uncut_chiral", r"$c3_{12}$ Uncut Chiral ($M_{\mathrm{cum}}=0.574$)", C_CRIMSON, "--", 1.5),
        ("p3_24", "B_chiral_weyl_2d", r"2D $p3_{24}$ Chiral Weyl ($M_{\mathrm{cum}}=0.567$)", C_AMBER, "-.", 1.4),
        ("c3_12", "C_real_weyl_3d", r"$c3_{12}$ Real Weyl ($M_{\mathrm{cum}}=0.363$)", C_TEAL, "-", 1.45),
        ("c3_12", "D_chiral_weyl_3d", r"$c3_{12}$ Chiral Weyl ($29.3\times$ decay, $0.353$)", C_NAVY, "-", 1.75),
    ]
    for gl, cond, lbl, col, ls, lw in series_k:
        js, ks = get_curve(gl, cond, "mem_norm")
        ax1.semilogy(js, ks, ls, color=col, lw=lw, alpha=0.94, label=lbl)

    ax1.annotate(
        "Coherent ballistic\nrevival rebound",
        xy=(35, 0.0079), xytext=(21.5, 0.0148),
        fontsize=7.2, color=C_CRIMSON, ha="center",
        arrowprops=dict(arrowstyle="->", color=C_CRIMSON, lw=0.85, shrinkA=2, shrinkB=3),
        bbox=dict(boxstyle="round,pad=0.22", fc="white", ec=C_CRIMSON, lw=0.65, alpha=0.94),
    )

    ax1.set_xlabel(r"Memory lag $j$")
    ax1.set_ylabel(r"Kernel norm $\|K_j\|_F / \sqrt{K}$")
    ax1.set_title(r"(a) Exact Nakajima–Zwanzig Memory Kernel ($c3_{12}$, $K=216$)", pad=6)
    ax1.set_xlim(-1.0, 59.5)
    ax1.set_ylim(0.0018, 0.21)
    style_ax(ax1)
    ax1.legend(loc="lower left", frameon=True, framealpha=0.94, edgecolor="#CBD5E1", fontsize=6.9)

    # Inset: lag-10 macro-semigroup defect semi_10(n)
    ins = ax1.inset_axes([0.54, 0.59, 0.44, 0.37])
    for gl, cond, _, col, ls, lw in series_k:
        ns, ss = get_curve(gl, cond, "semigroup_defect_10")
        m_nz = ns >= 10
        ins.plot(ns[m_nz], ss[m_nz], ls, color=col, lw=lw * 0.85)
    ins.set_title(r"Semigroup defect $\mathrm{semi}_{10}(n)$", fontsize=7.0, pad=2)
    ins.set_xlabel(r"$n$", fontsize=7.0, labelpad=1)
    ins.set_ylabel(r"$\|A_{n+10}-A_{10}A_n\|_F/\sqrt{K}$", fontsize=6.2, labelpad=1)
    ins.set_xlim(9, 51)
    ins.set_ylim(0.008, 0.055)
    ins.tick_params(labelsize=6.5)
    ins.spines["top"].set_visible(False)
    ins.spines["right"].set_visible(False)
    ins.grid(True, linestyle=":", alpha=0.4)

    # Panel (b): Semilog periodic cell-Fourier mode decay S(q, n) on c3_12
    ta_map = {(x["group_label"], x["condition"]): x for x in r1_json["track_a_superop"]}
    c12_d = {m["mode_label"]: m for m in ta_map[("c3_12", "D_chiral_weyl_3d")]["mode_decays"]}
    c12_c = {m["mode_label"]: m for m in ta_map[("c3_12", "C_real_weyl_3d")]["mode_decays"]}
    c12_a = {m["mode_label"]: m for m in ta_map[("c3_12", "A_uncut_chiral")]["mode_decays"]}

    n_pts = np.array([0.0, 10.0, 20.0, 40.0, 60.0])
    n_fit = np.linspace(10.0, 60.0, 51)

    def mode_vals(md):
        return np.array([1.0, md["s_n10"], md["s_n20"], md["s_n40"], md["s_n60"]], dtype=float)

    # Plot Chiral Weyl 4 modes with smooth exponential fit guides
    chiral_modes = [
        ("q_100", r"Chiral $\mathbf{q}_{100}$ ($R^2=.988$)", C_BLUE, "o"),
        ("q_1m10", r"Chiral $\mathbf{q}_{1,-1,0}$ ($D=.106$)", C_TEAL, "s"),
        ("q_110", r"Chiral $\mathbf{q}_{110}$ ($D=.116$)", C_PURPLE, "^"),
        ("q_111", r"Chiral $\mathbf{q}_{111}$ ($D=.113$)", C_NAVY, "D"),
    ]
    for ml, lbl, col, mk in chiral_modes:
        md = c12_d[ml]
        ys = mode_vals(md)
        ax2.semilogy(n_pts, ys, mk + "-", color=col, lw=1.45, ms=4.3, label=lbl)
        # Overlay fitted exponential decay slope anchored at n=20
        y_exp = md["s_n20"] * np.exp(-md["gamma_fit"] * (n_fit - 20.0))
        ax2.semilogy(n_fit, y_exp, ":", color=col, lw=1.0, alpha=0.65)

    # Real Weyl (1,-1,0) and (1,1,1) showing wider anisotropy split
    ax2.semilogy(n_pts, mode_vals(c12_c["q_1m10"]), "s--", color=C_AMBER, lw=1.25, ms=3.8,
                 label=r"Real $\mathbf{q}_{1,-1,0}$ ($D=.101$)")
    ax2.semilogy(n_pts, mode_vals(c12_c["q_111"]), "D--", color="#EA580C", lw=1.25, ms=3.8,
                 label=r"Real $\mathbf{q}_{111}$ ($D=.125$)")
    # Uncut Chiral (1,-1,0) non-exponential plateau
    ax2.semilogy(n_pts, mode_vals(c12_a["q_1m10"]), "x-.", color=C_CRIMSON, lw=1.35, ms=4.8,
                 label=r"Uncut $\mathbf{q}_{1,-1,0}$ ($R^2=.843$)")

    ax2.text(
        0.03, 0.05,
        "Zero-seam mode ratio $D(111)/D(1,-1,0)$:\n"
        r"$\cdot$ Chiral Weyl ($c3_{12}$): $\mathbf{1.069}$ ($c3_8$: $1.109$)" + "\n"
        r"$\cdot$ Real Weyl ($c3_{12}$): $\mathbf{1.233}$ ($c3_8$: $1.307$)",
        transform=ax2.transAxes, fontsize=7.0, color=C_NAVY,
        va="bottom", ha="left",
        bbox=dict(boxstyle="round,pad=0.28", fc="white", ec="#CBD5E1", lw=0.7, alpha=0.94),
    )

    ax2.set_xlabel(r"Step $n$")
    ax2.set_ylabel(r"Periodic cell-Fourier mode $S(\mathbf{q}, n)$")
    ax2.set_title(r"(b) Exact Periodic Fourier Mode Relaxation ($c3_{12}$, $K=216$)", pad=6)
    ax2.set_xlim(-2.0, 62.5)
    ax2.set_ylim(0.0055, 1.35)
    style_ax(ax2)
    ax2.legend(loc="upper right", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=6.6, ncol=1)

    out = FIGS / "fig5_lax_memory_and_modes.pdf"
    fig.savefig(out, metadata={"CreationDate": None})
    plt.close(fig)
    print(f"Saved {out} ({out.stat().st_size:,} bytes)")


def build_fig6():
    """Figure 6: Large-N 5-Way Hydrodynamic Ablation, SO(3) Isotropy & 2D vs 3D Localization."""
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.2, 4.25), constrained_layout=True)

    tr1 = load_csv_grouped(RES / "conj2_round1_trajectories.csv", "run_id")
    tr2 = load_csv_grouped(RES / "conj2_round2_subriemannian_and_2d.csv", "run_id")

    def get_t1(rid, col):
        rs = tr1[rid]
        return np.array([int(r["step"]) for r in rs], dtype=float), np.array([float(r[col]) for r in rs], dtype=float)

    def get_t2(rid, col):
        rs = tr2[rid]
        return np.array([int(r["step"]) for r in rs], dtype=float), np.array([float(r[col]) for r in rs], dtype=float)

    # Panel (a): MSD(n) across 5-way ablation + Chebyshev equivalence + S_ell2 inset
    curves_a = [
        ("A_c3_32_uncut_chiral", r"Uncut $c3_{32}$ Chiral (ballistic)", C_AMBER, "--", 1.45),
        ("D1_c3_24_planar_chiral", r"Planar $c3_{24}$ Chiral (Knudsen)", C_SLATE, "-.", 1.35),
        ("D2_c3_32_weyl_chiral", r"Weyl $c3_{32}$ Chiral ($\alpha_{10..40}=.993$)", C_NAVY, "-", 1.85),
        ("EQ_c3_24_D_cheb", r"Weyl $c3_{24}$ Cheb. $e^{-itH}$ ($D=.254$)", C_PURPLE, ":", 1.55),
        ("D2_c3_24_weyl_chiral", r"Weyl $c3_{24}$ Cayley ($D=.209$)", C_TEAL, "-", 1.35),
        ("C_c3_32_weyl_real", r"Weyl $c3_{32}$ Real ($D=.154$, GOE)", C_CRIMSON, "-", 1.6),
    ]
    for rid, lbl, col, ls, lw in curves_a:
        ns, ms = get_t1(rid, "msd")
        ax1.plot(ns, ms, ls, color=col, lw=lw, alpha=0.94, label=lbl)

    # Annotate 1.794x weak-localization boost cleanly between Chiral and Real c3_32
    ax1.annotate(
        r"$D_{\mathrm{GUE}}/D_{\mathrm{GOE}} = 1.794\times$",
        xy=(64, 106), xytext=(55, 165),
        fontsize=7.3, color=C_NAVY, ha="center",
        arrowprops=dict(arrowstyle="->", color=C_NAVY, lw=0.85),
        bbox=dict(boxstyle="round,pad=0.22", fc="white", ec=C_NAVY, lw=0.65, alpha=0.94),
    )

    ax1.set_xlabel(r"Evolution step $n$")
    ax1.set_ylabel(r"Mean-squared displacement $\mathrm{MSD}(n)$")
    ax1.set_title(r"(a) 5-Way Ablation up to $N=98{,}304$ & $e^{-itH}$ Equivalence", pad=6)
    ax1.set_xlim(0, 81)
    ax1.set_ylim(0, 390)
    style_ax(ax1)
    ax1.legend(loc="upper left", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=6.3)

    # Inset: Coarse-grained entropy S_ell2(n) placed cleanly in pure white space above all curves
    ins1 = ax1.inset_axes([0.51, 0.68, 0.46, 0.28])
    ins1.set_facecolor("white")
    for rid, col, ls, lw in [
        ("A_c3_32_uncut_chiral", C_AMBER, "--", 1.1),
        ("D1_c3_24_planar_chiral", C_SLATE, "-.", 1.05),
        ("D2_c3_32_weyl_chiral", C_NAVY, "-", 1.35),
        ("C_c3_32_weyl_real", C_CRIMSON, "-", 1.2),
    ]:
        ns, ss = get_t1(rid, "s_ell2")
        ins1.plot(ns[:61], ss[:61], ls, color=col, lw=lw)
    ins1.set_title(r"$S_{\ell=2}(n)$ (0 drops Weyl vs. 13 Uncut)", fontsize=6.5, pad=2)
    ins1.set_xlabel(r"$n$", fontsize=6.6, labelpad=1)
    ins1.set_ylabel(r"$S_2$", fontsize=6.6, labelpad=1)
    ins1.set_xlim(0, 60)
    ins1.set_ylim(1.5, 8.6)
    ins1.tick_params(labelsize=6.1)
    ins1.spines["top"].set_visible(False)
    ins1.spines["right"].set_visible(False)
    ins1.grid(True, linestyle=":", alpha=0.4)

    # Panel (b): Instantaneous anisotropy Var_par(n)/Var_perp(n) + inset of 2D f_R=5/8 MSD(n)
    ax2.axhline(4.0 / 3.0, color=C_CRIMSON, ls="--", lw=1.05, alpha=0.65,
                label=r"Real bare Hessian $4/3 = 1.333$")
    ax2.axhline(1.0, color=C_NAVY, ls="--", lw=1.05, alpha=0.65,
                label=r"Exact $SO(3)$ isotropy $1.000$")

    n32c, ia32c = get_t1("D2_c3_32_weyl_chiral", "inst_aniso")
    n32r, ia32r = get_t1("C_c3_32_weyl_real", "inst_aniso")
    n24c58, ia24c58 = get_t2("T3_c3_24_f58_chiral", "cc_msd_or_aniso")
    n24r58, ia24r58 = get_t2("T3_c3_24_f58_real", "cc_msd_or_aniso")
    n24p, ia24p = get_t1("D1_c3_24_planar_chiral", "inst_aniso")

    ax2.plot(n32r[2:], ia32r[2:], "-", color=C_CRIMSON, lw=1.55,
             label=r"$c3_{32}$ Real $f_R=3/4$ ($D_\parallel/D_\perp=1.209$)")
    ax2.plot(n24r58[2:], ia24r58[2:], "-.", color=C_AMBER, lw=1.35,
             label=r"$c3_{24}$ Real $f_R=5/8$ ($1.297$)")
    ax2.plot(n32c[2:], ia32c[2:], "-", color=C_NAVY, lw=1.75,
             label=r"$c3_{32}$ Chiral $f_R=3/4$ ($1.053$)")
    ax2.plot(n24c58[2:], ia24c58[2:], "-", color=C_TEAL, lw=1.45,
             label=r"$c3_{24}$ Chiral $f_R=5/8$ ($1.039$)")
    ax2.plot(n24p[2:], ia24p[2:], ":", color=C_SLATE, lw=1.25,
             label=r"Planar $c3_{24}$ Knudsen ($0.030$)")

    ax2.set_xlabel(r"Evolution step $n$")
    ax2.set_ylabel(r"Instantaneous anisotropy $\mathrm{Var}_\parallel(n)/\mathrm{Var}_\perp(n)$")
    ax2.set_title(r"(b) $SO(3)$ Isotropy Restoration & 2D $f_R=5/8$ Drag", pad=6)
    ax2.set_xlim(2, 81)
    ax2.set_ylim(0.20, 1.88)
    style_ax(ax2)
    ax2.legend(loc="upper right", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=6.2)

    # Inset: 2D p3_48 & p3_64 at f_R = 5/8 MSD(n) over n = 0..240 (cleanly between bottom spine and y=1.000)
    ins2 = ax2.inset_axes([0.46, 0.10, 0.51, 0.31])
    ins2.set_facecolor("white")
    for rid, lbl, col, ls in [
        ("T3_p3_64_f58_chiral", r"$p3_{64}$ D ($\alpha=.87$)", C_BLUE, "-"),
        ("T3_p3_48_f58_chiral", r"$p3_{48}$ D ($\alpha=.84$)", C_TEAL, "--"),
        ("T3_p3_64_f58_real", r"$p3_{64}$ C (loc.)", C_AMBER, "-."),
        ("T3_p3_48_f58_real", r"$p3_{48}$ C ($D=.026$)", C_CRIMSON, "-"),
    ]:
        ns, ms = get_t2(rid, "msd_primary")
        ins2.plot(ns, ms, ls, color=col, lw=1.15, label=lbl)
    ins2.set_title(r"2D $f_R=5/8$ $\mathrm{MSD}(n)$ ($n \leq 240$)", fontsize=6.6, pad=2)
    ins2.set_xlabel(r"$n$", fontsize=6.7, labelpad=1)
    ins2.set_ylabel(r"$\mathrm{MSD}$", fontsize=6.7, labelpad=1)
    ins2.set_xlim(0, 240)
    ins2.set_ylim(0, 285)
    ins2.tick_params(labelsize=6.2)
    ins2.spines["top"].set_visible(False)
    ins2.spines["right"].set_visible(False)
    ins2.grid(True, linestyle=":", alpha=0.4)
    ins2.legend(loc="upper left", fontsize=5.8, frameon=False, handlelength=1.4, labelspacing=0.2)

    out = FIGS / "fig6_hydro_isotropy_and_2d.pdf"
    fig.savefig(out, metadata={"CreationDate": None})
    plt.close(fig)
    print(f"Saved {out} ({out.stat().st_size:,} bytes)")


def build_fig7(r2_json):
    """Figure 7: Many-Fermion Riemann Shock, Pauli Ceiling & 159x 3D Phase-Focused Implosion Arrest."""
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.2, 4.25), constrained_layout=True)

    shocks = load_csv_grouped(RES / "conj2_round2_shocks.csv", "run_id")
    focus = load_csv_grouped(RES / "conj2_round2_focusing.csv", "run_id")

    # Panel (a): Constitutive Fick's-law phase portrait j_bond(n) vs grad_rho(n) on c3_12
    ax1.axhspan(-0.075, 0.0, color="#FEE2E2", alpha=0.55, zorder=0)
    ax1.axhline(0.0, color=C_SLATE, ls="-", lw=0.8, zorder=1)
    ax1.text(0.55, -0.058, r"Uphill reversal zone ($J_L < 0$)", fontsize=7.1, color=C_CRIMSON, ha="center")

    def shock_xy(rid):
        rs = shocks[rid]
        g = np.array([float(r["grad_rho_left"]) for r in rs], dtype=float)
        j = np.array([float(r["j_bond_left"]) for r in rs], dtype=float)
        return g, j

    ga, ja = shock_xy("Shock_c3_12_A_uncut")
    gc, jc = shock_xy("Shock_c3_12_C_real")
    gd, jd = shock_xy("Shock_c3_12_D_chiral")
    ga8, ja8 = shock_xy("Shock_c3_8_A_uncut")

    ax1.plot(ga8, ja8, ":", color=C_AMBER, lw=1.05, alpha=0.75,
             label=r"$c3_8$ Uncut (15 uphill rev., $R^2=.48$)")
    ax1.plot(ga, ja, "^-", color=C_CRIMSON, lw=1.25, ms=3.5, alpha=0.88, markevery=3,
             label=r"$c3_{12}$ Uncut (8 rev., $R^2_{\mathrm{prop}}=.771$)")
    ax1.plot(gc, jc, "s-", color=C_TEAL, lw=1.4, ms=3.5, alpha=0.92, markevery=3,
             label=r"$c3_{12}$ Real Weyl (0 rev., $R^2_{\mathrm{ols}}=.999$)")
    ax1.plot(gd, jd, "o-", color=C_NAVY, lw=1.65, ms=3.6, alpha=0.95, markevery=3,
             label=r"$c3_{12}$ Chiral Weyl (0 rev., $R^2_{\mathrm{ols}}=.998$)")

    # Overlay Fick proportional fit line over n=4..40 for Chiral c3_12
    s12_d = next(x for x in r2_json["track1a_shocks"] if x["run_id"] == "Shock_c3_12_D_chiral")
    g_line = np.linspace(0.0, 0.72, 50)
    ax1.plot(g_line, s12_d["kappa_fick_prop"] * g_line, "--", color=C_BLUE, lw=1.15, alpha=0.85,
             label=rf"Fick fit $\kappa={s12_d['kappa_fick_prop']:.3f}$ ($n \in [4,40]$)")

    # Note peak Pauli utilization well below sharp ceiling 1.0
    ax1.annotate(
        r"Peak $n=0$ shock:" + "\n" + r"$|J_L|/\mathrm{cap}_L = 0.312 \leq 1.0$",
        xy=(gd[0], jd[0]), xytext=(0.56, 0.305),
        fontsize=7.1, color=C_NAVY, ha="center",
        arrowprops=dict(arrowstyle="->", color=C_NAVY, lw=0.85),
        bbox=dict(boxstyle="round,pad=0.22", fc="white", ec=C_GRAY, lw=0.65, alpha=0.93),
    )

    ax1.set_xlabel(r"Midpoint interface density drop $\Delta\rho_L(n)$")
    ax1.set_ylabel(r"Per-bond current $j_{\mathrm{bond}}(n) = J_L(n) / \mathrm{cap}_L$")
    ax1.set_title(r"(a) Many-Fermion Riemann Shock ($\Delta\rho=1.0$, $K_{\mathrm{occ}}=1958$)", pad=6)
    ax1.set_xlim(-0.04, 0.96)
    ax1.set_ylim(-0.075, 0.365)
    style_ax(ax1)
    ax1.legend(loc="upper left", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=6.3)

    # Panel (b): 3D Coherent Phase-Focused Wavepacket Implosion on c3_24 (n_focus = 12)
    ax2.axvline(12.0, color=C_GRAY, ls=":", lw=1.1, zorder=0)
    for rid, lbl, col, ls, mk in [
        ("Focus_c3_24_uncut_chiral", r"Uncut Chiral ($p_{\mathrm{core}}(12)=1.000$)", C_CRIMSON, "-", "o"),
        ("Focus_c3_24_weyl_real_matched", r"Real Weyl matched-$H$ ($8.0\times$ arrest)", C_AMBER, "--", "D"),
        ("Focus_c3_24_weyl_chiral", r"Chiral Weyl matched-$H$ ($159.1\times$ arrest)", C_NAVY, "-", "s"),
        ("Focus_c3_24_weyl_real", r"Real Weyl cross-$H$ ($297.1\times$ arrest)", C_TEAL, ":", "^"),
    ]:
        rs = focus[rid]
        ns = np.array([int(r["step"]) for r in rs], dtype=float)
        pc = np.array([float(r["p_core"]) for r in rs], dtype=float)
        ax2.semilogy(ns, pc, ls, marker=mk, markevery=2, color=col, lw=1.45, ms=3.7, label=lbl)

    ax2.annotate(
        r"Exact Loschmidt refocus" + "\n" + r"$p_{\mathrm{core}}(12) = 1.00000$",
        xy=(12.0, 1.0), xytext=(22.2, 2.05),
        fontsize=7.0, color=C_CRIMSON, ha="center",
        arrowprops=dict(arrowstyle="->", color=C_CRIMSON, lw=0.85),
        bbox=dict(boxstyle="round,pad=0.22", fc="white", ec=C_CRIMSON, lw=0.65, alpha=0.94),
    )

    ax2.set_xlabel(r"Forward evolution step $n$ (target $n_{\mathrm{focus}} = 12$)")
    ax2.set_ylabel(r"Core probability $p_{\mathrm{core}}(n)$")
    ax2.set_title(r"(b) 3D Coherent Phase-Focused Implosion ($c3_{24}$, $M_{\mathrm{gc}}=31{,}104$)", pad=6)
    ax2.set_xlim(-0.5, 30.5)
    ax2.set_ylim(0.0009, 4.6)
    style_ax(ax2)
    ax2.legend(loc="lower left", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=6.5)

    # Inset: MSD(n) placed in clean white space strictly above n>=16 curves and below refocus callout
    ins = ax2.inset_axes([0.60, 0.52, 0.37, 0.26])
    ins.set_facecolor("white")
    for rid, col, ls in [
        ("Focus_c3_24_uncut_chiral", C_CRIMSON, "-"),
        ("Focus_c3_24_weyl_real_matched", C_AMBER, "--"),
        ("Focus_c3_24_weyl_chiral", C_NAVY, "-"),
        ("Focus_c3_24_weyl_real", C_TEAL, ":"),
    ]:
        rs = focus[rid]
        ns = np.array([int(r["step"]) for r in rs], dtype=float)
        ms = np.array([float(r["msd"]) for r in rs], dtype=float)
        ins.plot(ns, ms, ls, color=col, lw=1.2)
    ins.axvline(12.0, color=C_GRAY, ls=":", lw=0.8)
    ins.set_title(r"$\mathrm{MSD}(n)$ (collapse vs. diffusion)", fontsize=6.6, pad=2)
    ins.set_xlabel(r"$n$", fontsize=6.7, labelpad=1)
    ins.set_ylabel(r"$\mathrm{MSD}$", fontsize=6.7, labelpad=1)
    ins.set_xlim(0, 30)
    ins.set_ylim(-5, 130)
    ins.tick_params(labelsize=6.2)
    ins.spines["top"].set_visible(False)
    ins.spines["right"].set_visible(False)
    ins.grid(True, linestyle=":", alpha=0.4)

    out = FIGS / "fig7_shocks_and_focusing.pdf"
    fig.savefig(out, metadata={"CreationDate": None})
    plt.close(fig)
    print(f"Saved {out} ({out.stat().st_size:,} bytes)")


def build_fig8(r2_json):
    """Figure 8: Intrinsic Sub-Riemannian Carnot-Caratheodory Diffusion & Torus Ceiling on Heis_3."""
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.2, 4.25), constrained_layout=True)

    hm = {r["run_id"]: r for r in r2_json["track2_subriemannian"]}

    def get_h(rid, key):
        tr = hm[rid]["trajectory"]
        return np.array([p["step"] for p in tr], dtype=float), np.array([p[key] for p in tr], dtype=float)

    # Panel (a): Horizontal base MSD & CC gauge across m = 24, 32, 48 + Uncut Heis_32
    ax1.axvspan(5.0, 20.0, color="#E2E8F0", alpha=0.42, zorder=0)
    ax1.text(12.5, 14.0, r"Pre-seam window" + "\n" + r"$n \in [5, 20]$", fontsize=6.9, color=C_SLATE, ha="center")

    ns, h48c = get_h("Heis_48_weyl_chiral", "msd_horiz")
    _, cc48c = get_h("Heis_48_weyl_chiral", "cc_msd")
    _, h48r = get_h("Heis_48_weyl_real", "msd_horiz")
    _, h32c = get_h("Heis_32_weyl_chiral", "msd_horiz")
    _, h24c = get_h("Heis_24_weyl_chiral", "msd_horiz")
    _, h32u = get_h("Heis_32_uncut_chiral", "msd_horiz")

    ax1.plot(ns, cc48c, "--", color=C_BLUE, lw=1.45,
             label=r"$m=48$ Chiral CC gauge ($\alpha_{5..20}=.920$)")
    ax1.plot(ns, h48c, "-", color=C_NAVY, lw=1.75,
             label=r"$m=48$ Chiral $\mathrm{MSD}_{xy}$ ($\alpha_{5..20}=.976$, 0 drops)")
    ax1.plot(ns, h48r, "-.", color=C_TEAL, lw=1.4,
             label=r"$m=48$ Real $\mathrm{MSD}_{xy}$ ($\alpha_{5..20}=.993$, 0 drops)")
    ax1.plot(ns, h32c, "-", color=C_PURPLE, lw=1.35,
             label=r"$m=32$ Chiral $\mathrm{MSD}_{xy}$ ($M_{\mathrm{gc}}=24{,}564$)")
    ax1.plot(ns, h24c, "-", color=C_AMBER, lw=1.3,
             label=r"$m=24$ Chiral $\mathrm{MSD}_{xy}$ ($M_{\mathrm{gc}}=10{,}364$)")
    ax1.plot(ns, h32u, ":", color=C_CRIMSON, lw=1.5,
             label=r"$m=32$ Uncut ($\alpha=.155$, 17 drops)")

    ax1.set_xlabel(r"Evolution step $n$")
    ax1.set_ylabel(r"Horizontal $\mathrm{MSD}_{xy}$ / CC gauge")
    ax1.set_title(r"(a) Identity-Centered $\mathrm{Heis}_3(\mathbb{Z}/m\mathbb{Z})$ Convergence", pad=6)
    ax1.set_xlim(0, 61)
    ax1.set_ylim(0, 325)
    style_ax(ax1)
    ax1.legend(loc="upper left", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=6.4)

    # Panel (b): Vertical Levy stochastic-area variance Var(sz)(n) vs uniform torus ceilings m^2 / 12
    _, vz48c = get_h("Heis_48_weyl_chiral", "var_z")
    _, vz48r = get_h("Heis_48_weyl_real", "var_z")
    _, vz32c = get_h("Heis_32_weyl_chiral", "var_z")
    _, vz24c = get_h("Heis_24_weyl_chiral", "var_z")

    # Torus uniform ceilings m^2/12
    for m_val, col, x_lbl in [(48, C_NAVY, 59.5), (32, C_PURPLE, 59.5), (24, C_AMBER, 34.0)]:
        ceil = (m_val ** 2) / 12.0
        ax2.axhline(ceil, color=col, ls=":", lw=0.95, alpha=0.65)
        ax2.text(x_lbl, ceil + 2.5, rf"$m={m_val}$ ceiling $m^2/12={ceil:.0f}$",
                 fontsize=6.5, color=col, ha="right", va="bottom")

    ax2.plot(ns, vz48c, "-", color=C_NAVY, lw=1.75,
             label=r"$m=48$ Chiral $\mathrm{Var}(s_z)$ ($\alpha_{1..5}=1.49$)")
    ax2.plot(ns, vz48r, "-.", color=C_TEAL, lw=1.4,
             label=r"$m=48$ Real $\mathrm{Var}(s_z)$ ($\alpha_{1..5}=1.54$)")
    ax2.plot(ns, h48c, "--", color=C_SLATE, lw=1.25, alpha=0.85,
             label=r"$m=48$ Chiral $\mathrm{MSD}_{xy}$ (reference)")
    ax2.plot(ns, vz32c, "-", color=C_PURPLE, lw=1.35,
             label=r"$m=32$ Chiral $\mathrm{Var}(s_z)$")
    ax2.plot(ns, vz24c, "-", color=C_AMBER, lw=1.3,
             label=r"$m=24$ Chiral $\mathrm{Var}(s_z)$")

    ax2.annotate(
        "Super-diffusive Lévy surge:\n"
        r"$\mathrm{Var}(s_z)(5)=81.5 > \mathrm{MSD}_{xy}(5)=43.0$",
        xy=(5.0, 81.5), xytext=(33.5, 124.0),
        fontsize=7.0, color=C_NAVY, ha="center",
        arrowprops=dict(arrowstyle="->", color=C_NAVY, lw=0.85),
        bbox=dict(boxstyle="round,pad=0.22", fc="white", ec=C_NAVY, lw=0.65, alpha=0.94),
    )

    ax2.set_xlabel(r"Evolution step $n$")
    ax2.set_ylabel(r"Vertical central variance $\mathrm{Var}(s_z)(n)$")
    ax2.set_title(r"(b) Lévy Stochastic-Area Surge & $m^2/12$ Torus Ceiling", pad=6)
    ax2.set_xlim(0, 61)
    ax2.set_ylim(0, 222)
    style_ax(ax2)
    ax2.legend(loc="lower right", frameon=True, framealpha=0.93, edgecolor="#CBD5E1", fontsize=6.4)

    out = FIGS / "fig8_subriemannian_heis.pdf"
    fig.savefig(out, metadata={"CreationDate": None})
    plt.close(fig)
    print(f"Saved {out} ({out.stat().st_size:,} bytes)")


def main():
    r1_json = json.loads((RES / "conj2_round1_metrics.json").read_text())
    r2_json = json.loads((RES / "conj2_round2_metrics.json").read_text())
    build_fig5(r1_json)
    build_fig6()
    build_fig7(r2_json)
    build_fig8(r2_json)
    print("All 4 Part II vector PDF figures generated successfully.")


if __name__ == "__main__":
    main()
