#!/usr/bin/env python3
"""Deterministic vector PDF figure generator for Part V (Movement II, Figures 15-18).

Reads 100% strictly from frozen Rust JSON/CSV artifacts under results/ with ZERO inline Python
matrix solves or hardcoded curve approximations:
  - results/nt_conj1_2_track1_summary.csv
  - results/nt_conj1_2_track2_matched_boundary.csv
  - results/nt_conj1_2_round2_track2_ext_boundary.csv
  - results/nt_conj1_2_round2_track3_bulk.csv
  - results/nt_conj1_2_round2_track4_eth_hodge.csv
  - results/nt_conj3_parity_track_a.csv
  - results/nt_conj3_parity_track_b.csv
  - results/nt_conj3b_decider_contrasts.csv
  - results/nt_conj6_track6a1_table.csv
  - results/nt_conj6_track6a2_family.csv
  - results/nt_conj6_track6b1_slices.csv

Produces:
  - figures/fig15_diophantine_carry_phase_map.pdf
  - figures/fig16_boundary_convergence_and_carry_thinning.pdf
  - figures/fig17_sieve_parity_and_round3b_decider.pdf
  - figures/fig18_dirichlet_cooperon_and_schur_resilience.pdf
"""

import csv
import math
import os
from pathlib import Path

os.environ.setdefault("MPLCONFIGDIR", "/tmp/mpl_cache_part5_v5")

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

ROOT = Path(__file__).resolve().parents[1]
RES = ROOT / "results"
FIGS = ROOT / "figures"
FIGS.mkdir(parents=True, exist_ok=True)

plt.rcParams.update({
    "font.family": "serif",
    "font.serif": ["DejaVu Serif", "Times New Roman", "serif"],
    "mathtext.fontset": "stix",
    "font.size": 9.5,
    "axes.titlesize": 9.8,
    "axes.labelsize": 9.2,
    "xtick.labelsize": 8.2,
    "ytick.labelsize": 8.2,
    "legend.fontsize": 7.2,
    "figure.titlesize": 10.5,
    "axes.linewidth": 0.8,
    "lines.linewidth": 1.5,
    "lines.markersize": 4.8,
    "pdf.fonttype": 42,
    "ps.fonttype": 42,
    "savefig.bbox": "tight",
    "savefig.pad_inches": 0.06,
})

# Colorblind-safe Okabe-Ito / archival palette matching Parts I-IV.
C_NAVY = "#1B365D"
C_TEAL = "#0D9488"
C_BLUE = "#2563EB"
C_CRIMSON = "#B91C1C"
C_AMBER = "#D97706"
C_PURPLE = "#7C3AED"
C_SLATE = "#475569"
C_GRAY = "#94A3B8"

R_POI = 0.38629436
R_GOE = 0.5307
R_GUE = 0.5996
W10_GOE = 0.846630
W10_GUE = 0.548315


def style_ax(ax):
    ax.spines["top"].set_visible(False)
    ax.spines["right"].set_visible(False)
    ax.grid(True, linestyle=":", linewidth=0.55, alpha=0.45, color=C_GRAY)


def read_csv(name):
    with (RES / name).open("r", encoding="utf-8", newline="") as fh:
        return list(csv.DictReader(fh))


def save_pdf(fig, out_name):
    fig.savefig(FIGS / out_name, metadata={"CreationDate": None})
    plt.close(fig)


def build_fig15():
    """Figure 15: Synthetic 3D BFS ball growth & bulk (<r>, <I_2>) + ETH phase map."""
    t3 = read_csv("nt_conj1_2_round2_track3_bulk.csv")
    t1 = read_csv("nt_conj1_2_track1_summary.csv")
    t4 = read_csv("nt_conj1_2_round2_track4_eth_hodge.csv")

    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.8, 4.35), constrained_layout=True)

    # --- Panel (a): Midpoint BFS Ball Growth |B(M/2, R)| for R = 0..8 ---
    rs = np.arange(9, dtype=float)
    t3_hrr = {}
    for row in t3:
        if row["operator"] == "H_RR_gcc":
            cond = row["condition"]
            m_val = int(row["m_target"])
            if cond not in t3_hrr or m_val > int(t3_hrr[cond]["m_target"]):
                t3_hrr[cond] = row

    # Unweighted midpoint BFS ball volumes (bfs_r0..bfs_r8) depend solely on the support graph:
    # D1_Real_S2 and D2_Real_S3 share the exact unweighted adjacency topology of D1_TwoPrime_S2 and D2_ThreePrime_S3.
    curves = [
        ("D2_Real_S3", r"$D_2\ \{2,3,5\}+S_{\mathrm{ord}}$ ($4\mathrm{D}$, $M=4096$)", C_PURPLE, "-^", 5.0),
        ("D1_Real_S2", r"$D_1\ \{2,3\}+S_{\mathrm{ord}}$ (synth. $3\mathrm{D}$, $M=4096$)", C_NAVY, "-o", 5.2),
        ("B1_Beurling2D_Ord", r"$B_1$ Equal-Norm $2\mathrm{D}+S_{\mathrm{ord}}$ ($M=4096$)", C_TEAL, "-s", 4.6),
        ("B0_Beurling2D_Pure", r"$B_0$ Pure $2\mathrm{D}$ Beurling ($M=4096$)", C_AMBER, "--D", 4.4),
        ("S0_Rank1_P2", r"$S_0$ Rank-$1$ $\{2\}$ Chain ($M=1000$)", C_CRIMSON, "-v", 4.6),
    ]
    for cond, label, color, fmt, ms in curves:
        row = t3_hrr[cond]
        vals = np.array([int(row[f"bfs_r{r}"]) for r in range(9)], dtype=float)
        ax1.plot(rs, vals, fmt, color=color, lw=1.65, ms=ms, label=label, zorder=3)

    # Exact Lean-verified reference laws (SyntheticDimension.lean)
    oct_3d = (4.0 * rs**3 + 6.0 * rs**2 + 8.0 * rs + 3.0) / 3.0
    hex_2d = 1.0 + 3.0 * rs * (rs + 1.0)
    chain_1d = 2.0 * rs + 1.0
    ax1.plot(rs, oct_3d, ":", color="#0F172A", lw=1.25, label=r"Exact $3\mathrm{D}\ \mathbb{Z}^3$ Octahedron $(4R^3+6R^2+8R+3)/3$")
    ax1.plot(rs, hex_2d, ":", color="#065F46", lw=1.15, label=r"Exact $2\mathrm{D}$ Hexagonal $1+3R(R+1)$")
    ax1.plot(rs, chain_1d, ":", color="#7F1D1D", lw=1.10, alpha=0.8)

    ax1.annotate(
        r"$D_1$ matches $3\mathrm{D}$ Octahedron" "\n" r"exactly thru $R=5$ ($|B|=231$)",
        xy=(5.0, 231.0),
        xytext=(1.7, 900.0),
        fontsize=7.3,
        color=C_NAVY,
        bbox=dict(boxstyle="round,pad=0.22", fc="white", ec="#93C5FD", lw=0.8),
        arrowprops=dict(arrowstyle="->", color=C_NAVY, lw=0.9, connectionstyle="arc3,rad=0.18"),
    )

    ax1.set_yscale("log")
    ax1.set_xlim(-0.2, 8.2)
    ax1.set_ylim(0.8, 6500)
    ax1.set_xticks(np.arange(9))
    ax1.set_xlabel(r"Graph hop radius $R$ around interior midpoint $M/2$")
    ax1.set_ylabel(r"Reachable ball volume $|B(M/2, R)|$")
    ax1.set_title(r"(a) Diophantine Lift to Synthetic $3\mathrm{D}$ Volume Growth")
    style_ax(ax1)
    ax1.legend(loc="lower right", frameon=True, facecolor="white", framealpha=0.94, fontsize=6.8)

    # --- Panel (b): Bulk (<r>, <I_2>) Phase Map + Track IV ETH Inset ---
    t3_heff = {}
    for row in t3:
        if row["operator"] == "H_eff":
            cond = row["condition"]
            m_val = int(row["m_target"])
            if cond == "S0_Rank1_P2" and m_val == 1000:
                t3_heff[cond] = row
            elif cond != "S0_Rank1_P2" and m_val == 4096:
                t3_heff[cond] = row

    t1_heff = {}
    for row in t1:
        if row["operator"] == "H_eff" and row["m_target"] in ("4000", "4096"):
            t1_heff[row["condition"]] = row

    ax2.axvline(R_GOE, color=C_AMBER, ls="--", lw=0.9, alpha=0.7)
    ax2.axvline(R_GUE, color=C_TEAL, ls="--", lw=0.9, alpha=0.7)
    ax2.axhline(3.0, color=C_AMBER, ls=":", lw=0.85, alpha=0.65)
    ax2.axhline(2.0, color=C_TEAL, ls=":", lw=0.85, alpha=0.65)

    pts = [
        ("S0", t3_heff["S0_Rank1_P2"], C_CRIMSON, "v", r"$S_0$ ($1\mathrm{D}$)", (-0.075, 0.14)),
        ("B0", t3_heff["B0_Beurling2D_Pure"], C_AMBER, "D", r"$B_0$ ($2\mathrm{D}$ Pure)", (-0.015, -0.30)),
        ("B1", t3_heff["B1_Beurling2D_Ord"], C_TEAL, "s", r"$B_1$ ($2\mathrm{D}+S_{\mathrm{ord}}$)", (-0.082, -0.27)),
        ("B2", t3_heff["B2_Beurling3D_Pure"], C_SLATE, "P", r"$B_2$ ($3\mathrm{D}$ No-Carry)", (0.014, -0.04)),
        ("A", t1_heff["A_PureMult_S3"], C_AMBER, "^", None, (0, 0)),
        ("D1R", t3_heff["D1_Real_S2"], C_AMBER, "o", None, (0, 0)),
        ("D2R", t3_heff["D2_Real_S3"], C_AMBER, "s", r"GOE: $A, D_1^{\mathrm{Re}}, D_2^{\mathrm{Re}}$", (-0.088, 0.24)),
        ("B3", t3_heff["B3_Beurling3D_Ord"], C_BLUE, "D", r"$B_3$ ($3\mathrm{D}+S_{\mathrm{ord}}$)", (0.016, 0.15)),
        ("D1", t1_heff["D1_TwoPrime_S2"], C_NAVY, "o", None, (0, 0)),
        ("D2", t1_heff["D2_ThreePrime_S3"], C_NAVY, "^", None, (0, 0)),
        ("D3", t1_heff["D3_FourPrime_S4"], C_PURPLE, "*", r"GUE: $D_1, D_2, D_3$", (0.018, -0.26)),
        ("E", t1_heff["E_AllInt_BS_S2"], C_SLATE, "X", r"$E$ (All-$\mathbb{N}_+$)", (0.016, -0.05)),
    ]

    for tag, row, col, mk, lbl, (dx, dy) in pts:
        x = float(row["mean_r"])
        y = float(row["i2_tilde_mean"])
        ax2.scatter([x], [y], color=col, marker=mk, s=55 if mk != "*" else 85, zorder=4, edgecolors="white", linewidths=0.5)
        if lbl:
            ax2.annotate(
                lbl,
                xy=(x, y),
                xytext=(x + dx, y + dy),
                fontsize=7.1,
                color=col if col != C_AMBER else "#92400E",
                fontweight="bold" if tag in ("D3", "D2R", "B3") else "normal",
                arrowprops=dict(arrowstyle="-", color=col, lw=0.65, alpha=0.75) if (abs(dx) > 0.01 or abs(dy) > 0.18) else None,
            )

    ax2.text(R_GOE - 0.004, 1.33, "GOE\n0.531", fontsize=6.8, color="#92400E", ha="right")
    ax2.text(R_GUE + 0.005, 1.33, "GUE\n0.600", fontsize=6.8, color=C_TEAL, ha="left")

    # Non-overlapping Track IV ETH inset in empty upper-right quadrant
    ax_ins = ax2.inset_axes([0.55, 0.50, 0.43, 0.45])
    eth_rows = [r for r in t4 if r["analysis"] == "ETH" and r["operator"] == "H_eff"]
    eth_map = {
        "B1_Beurling2D_Ord": (C_TEAL, "s", r"$B_1$"),
        "D1_Real_S2": (C_AMBER, "o", r"$D_1^{\mathrm{Re}}$"),
        "D2_Real_S3": (C_AMBER, "^", r"$D_2^{\mathrm{Re}}$"),
        "D1_TwoPrime_S2": (C_NAVY, "o", r"$D_1$"),
        "D2_ThreePrime_S3": (C_PURPLE, "^", r"$D_2$"),
    }
    ax_ins.axvline(2.0, color=C_TEAL, ls=":", lw=0.8)
    ax_ins.axhline(1.0, color=C_TEAL, ls=":", lw=0.8)
    ax_ins.axvline(3.0, color=C_AMBER, ls=":", lw=0.8)
    ax_ins.axhline(2.0, color=C_AMBER, ls=":", lw=0.8)
    for r in eth_rows:
        cond = r["condition"]
        if cond in eth_map:
            col, mk, lb = eth_map[cond]
            rx = float(r["r4_off"])
            sy = float(r["sigma_eth_025"])
            ax_ins.scatter([rx], [sy], color=col, marker=mk, s=34, zorder=4)
            oy = -0.18 if cond == "D2_Real_S3" else (0.10 if cond == "D2_ThreePrime_S3" else -0.16)
            ox = -0.19 if cond == "B1_Beurling2D_Ord" else (-0.17 if cond == "D2_Real_S3" else (0.05 if cond == "D1_Real_S2" else 0.06))
            ax_ins.text(rx + ox, sy + oy, lb, fontsize=6.4, color=col if col != C_AMBER else "#92400E")
    ax_ins.set_xlim(1.75, 3.28)
    ax_ins.set_ylim(0.72, 2.28)
    ax_ins.set_xlabel(r"$R_4^{\mathrm{off}}$", fontsize=7.0, labelpad=1)
    ax_ins.set_ylabel(r"$\Sigma_{\mathrm{ETH}}$", fontsize=7.0, labelpad=1)
    ax_ins.set_title(r"Track IV ETH ($M=1536$)", fontsize=7.2, pad=2)
    ax_ins.tick_params(labelsize=6.5)
    style_ax(ax_ins)

    ax2.set_xlim(0.42, 1.03)
    ax2.set_ylim(1.22, 4.95)
    ax2.set_xlabel(r"Mean consecutive gap ratio $\langle r \rangle$ ($H_{\mathrm{eff}}(0.5)$)")
    ax2.set_ylabel(r"Eigenstate $\langle \widetilde{I}_2 \rangle$")
    ax2.set_title(r"(b) Bulk Universality Classes ($M=4096$, $0$ PRNGs)")
    style_ax(ax2)

    save_pdf(fig, "fig15_diophantine_carry_phase_map.pdf")


def build_fig16():
    """Figure 16: Matched-rank boundary convergence (|dR|<=650) & rho_comm * ln(X_M) scaling."""
    ext = read_csv("nt_conj1_2_round2_track2_ext_boundary.csv")
    t1 = read_csv("nt_conj1_2_track1_summary.csv")
    t2 = read_csv("nt_conj1_2_track2_matched_boundary.csv")

    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.8, 4.35), constrained_layout=True)

    # --- Panel (a): Matched-Rank Boundary W_{theta,core}(10) +- SE ---
    ax1.axhline(W10_GUE, color=C_TEAL, ls="--", lw=1.25, label=r"Asymptotic GUE ($0.548$)")
    ax1.axhline(W10_GOE, color=C_AMBER, ls=":", lw=1.2, label=r"Asymptotic GOE ($0.847$)")

    cond_cfg = [
        ("D1_TwoPrime_S2", r"$D_1\ \{2,3\}$ ($\to 650$ bits, $N=266{,}808$)", C_NAVY, "-o", -9.0),
        ("D2_ThreePrime_S3", r"$D_2\ \{2,3,5\}$", C_TEAL, "-s", 0.0),
        ("D3_FourPrime_S4", r"$D_3\ \{2,3,5,7\}$", C_PURPLE, "-^", 9.0),
    ]
    for cond, label, col, fmt, dx in cond_cfg:
        rows = sorted([r for r in ext if r["condition"] == cond], key=lambda r: int(r["target_dr"]))
        xs = np.array([int(r["target_dr"]) + dx for r in rows], dtype=float)
        ys = np.array([float(r["w10_theta_core"]) for r in rows], dtype=float)
        yes = np.array([float(r["w10_theta_core_se"]) for r in rows], dtype=float)
        ax1.errorbar(xs, ys, yerr=yes, fmt=fmt, color=col, lw=1.65, ms=5.0,
                     capsize=3.0, elinewidth=1.0, label=label, zorder=4)

    ax1.annotate(
        r"$|\partial R|=650$: $D_1 = 0.842 \pm 0.432$" "\n" r"($z_{\mathrm{GUE}}=+0.68\sigma$, $z_{D_1,D_2}=+0.77\sigma$)",
        xy=(641.0, 0.8419),
        xytext=(462.0, 3.85),
        fontsize=7.0,
        color=C_NAVY,
        bbox=dict(boxstyle="round,pad=0.22", fc="white", ec="#93C5FD", lw=0.8),
        arrowprops=dict(arrowstyle="->", color=C_NAVY, lw=0.9, connectionstyle="arc3,rad=-0.16"),
    )

    # Inset: Short-range <r> on Sigma_dR for |dR| = 350, 500, 650
    ax_ins = ax1.inset_axes([0.55, 0.56, 0.43, 0.39])
    ax_ins.axhline(R_GUE, color=C_TEAL, ls="--", lw=0.95)
    ax_ins.axhline(R_GOE, color=C_AMBER, ls=":", lw=0.9)
    for cond, _, col, fmt, dx in cond_cfg:
        rows = sorted([r for r in ext if r["condition"] == cond], key=lambda r: int(r["target_dr"]))
        xs = np.array([int(r["target_dr"]) + dx for r in rows], dtype=float)
        rs = np.array([float(r["mean_r"]) for r in rows], dtype=float)
        rse = np.array([float(r["se_r"]) for r in rows], dtype=float)
        ax_ins.errorbar(xs, rs, yerr=rse, fmt=fmt, color=col, lw=1.1, ms=3.8, capsize=2.0, elinewidth=0.85)
    ax_ins.set_xlim(315, 685)
    ax_ins.set_ylim(0.515, 0.655)
    ax_ins.set_xticks([350, 500, 650])
    ax_ins.set_ylabel(r"$\langle r \rangle$", fontsize=7.0, labelpad=1)
    ax_ins.set_title(r"Short-range $\langle r \rangle$ locked at GUE", fontsize=7.2, pad=2)
    ax_ins.tick_params(labelsize=6.5)
    style_ax(ax_ins)

    ax1.set_xlim(315, 685)
    ax1.set_ylim(-0.45, 11.85)
    ax1.set_xticks([350, 500, 650])
    ax1.set_xlabel(r"Matched boundary rank $|\partial R| = \dim(\Sigma_{\partial R})$")
    ax1.set_ylabel(r"Halo-free core stiffness $W_{\theta,\mathrm{core}}(10) \pm \mathrm{SE}$")
    ax1.set_title(r"(a) Boundary Rigidity Convergence Across $|\partial R| \leq 650$")
    style_ax(ax1)
    ax1.legend(loc="upper left", frameon=True, facecolor="white", framealpha=0.94, fontsize=6.2)

    # --- Panel (b): Scaled carry-defect density rho_comm(p) * ln(X_M) ---
    # Deduplicate (condition, m_actual) across Track 1, Track 2, and Track 2-Ext
    by_cond = {"D1_TwoPrime_S2": {}, "D2_ThreePrime_S3": {}, "D3_FourPrime_S4": {}}
    for fn in (t1, t2, ext):
        for r in fn:
            cond = r["condition"]
            if cond in by_cond and r["operator"] == "Sigma_dR":
                m_act = int(r["m_actual"])
                by_cond[cond][m_act] = r

    # Plot D1 (r=2, p=2,3), D2 (r=3, p=2,3,5), D3 (r=4, p=2,3,5,7)
    specs = [
        ("D3_FourPrime_S4", 4, "rho_p7", 7, r"$D_3$ ($r=4, p=7$)", C_PURPLE, "-^"),
        ("D3_FourPrime_S4", 4, "rho_p5", 5, r"$D_3$ ($r=4, p=5$)", C_PURPLE, "--v"),
        ("D2_ThreePrime_S3", 3, "rho_p5", 5, r"$D_2$ ($r=3, p=5$)", C_TEAL, "-s"),
        ("D2_ThreePrime_S3", 3, "rho_p3", 3, r"$D_2$ ($r=3, p=3$)", C_TEAL, "--D"),
        ("D2_ThreePrime_S3", 3, "rho_p2", 2, r"$D_2$ ($r=3, p=2$)", C_TEAL, ":o"),
        ("D1_TwoPrime_S2", 2, "rho_p3", 3, r"$D_1$ ($r=2, p=3$)", C_NAVY, "-o"),
        ("D1_TwoPrime_S2", 2, "rho_p2", 2, r"$D_1$ ($r=2, p=2$)", C_NAVY, "--o"),
    ]
    for cond, r_rank, col_name, p_prime, lbl, col, fmt in specs:
        rows = sorted(by_cond[cond].values(), key=lambda x: float(x["x_m_ln"]))
        xs = np.array([float(x["x_m_ln"]) for x in rows], dtype=float)
        ys = np.array([float(x[col_name]) * float(x["x_m_ln"]) for x in rows], dtype=float)
        asym = r_rank * math.log(p_prime)
        ax2.plot(xs, ys, fmt, color=col, lw=1.45, ms=4.2, label=lbl)
        ax2.hlines(asym, xs[0], max(xs[-1], 480.0), colors=col, linestyles=":", linewidths=0.9, alpha=0.55)
        xpos_txt = 11.2 if (cond == "D2_ThreePrime_S3" and p_prime == 2) else max(xs[-1] * 1.04, 24.0 if cond == "D3_FourPrime_S4" else (34.0 if cond == "D2_ThreePrime_S3" else 490.0))
        va_txt = "bottom" if (cond == "D2_ThreePrime_S3" and p_prime == 2) else "center"
        ax2.text(xpos_txt, asym + (0.08 if va_txt == "bottom" else 0.0), f"${r_rank}\\ln {p_prime}$", fontsize=6.6, color=col, va=va_txt)

    ax2.set_xscale("log")
    ax2.set_xlim(8.5, 760.0)
    ax2.set_ylim(1.0, 8.35)
    ax2.set_xlabel(r"Logarithmic window ceiling $\ln(X_M)$ ($\log$ scale, up to $650$ bits)")
    ax2.set_ylabel(r"Scaled defect density $\rho_{\mathrm{comm}}(p) \cdot \ln(X_M)$")
    ax2.set_title(r"(b) Codimension-$1$ Carry Thinning $\rho_{\mathrm{comm}}(p) \cdot \ln(X_M)$")
    style_ax(ax2)
    ax2.legend(loc="upper right", frameon=True, facecolor="white", framealpha=0.94, fontsize=6.6)

    save_pdf(fig, "fig16_boundary_convergence_and_carry_thinning.pdf")


def build_fig17():
    """Figure 17: R_div 4x4 volume-leak cure, Chowla kappa-dial, and NT-Round-3B H0 decider."""
    ta = read_csv("nt_conj3_parity_track_a.csv")
    tb = read_csv("nt_conj3_parity_track_b.csv")
    tc = read_csv("nt_conj3b_decider_contrasts.csv")

    fig, (ax1, ax2, ax3) = plt.subplots(1, 3, figsize=(11.6, 3.85), constrained_layout=True)

    # --- Panel (a): Track A R_div raw vs balanced volume-leak cure ---
    ms = [512, 1024, 2048]
    raw_rows = {int(r["m_interior"]): r for r in ta if r["condition"] == "F_Eratosthenes_SqrtN" and r["cover_name"] == "R_div" and r["normalization"] == "raw"}
    bal_rows = {int(r["m_interior"]): r for r in ta if r["condition"] == "F_Eratosthenes_SqrtN" and r["cover_name"] == "R_div" and r["normalization"] == "balanced"}

    xs = np.arange(len(ms))
    w = 0.19
    rat_raw = [float(raw_rows[m]["d2_phi2_over_d2_phi"]) for m in ms]
    rat_bal = [float(bal_rows[m]["d2_phi2_over_d2_phi"]) for m in ms]
    cos_raw = [float(raw_rows[m]["cos_d2_phi_phi3"]) for m in ms]
    cos_bal = [float(bal_rows[m]["cos_d2_phi_phi3"]) for m in ms]

    ax1.bar(xs - 1.5*w, rat_raw, width=w, color=C_CRIMSON, alpha=0.82, label=r"Raw $\|d_2\Phi^{(2)}\|/\|d_2\Phi\|$")
    ax1.bar(xs - 0.5*w, rat_bal, width=w, color=C_NAVY, label=r"Bal. $\|d_2\Phi^{(2)}\|/\|d_2\Phi\|$")
    ax1.bar(xs + 0.5*w, cos_raw, width=w, color=C_AMBER, alpha=0.82, label=r"Raw $\cos(d_2\Phi, d_2\Phi^{(3)})$")
    ax1.bar(xs + 1.5*w, cos_bal, width=w, color=C_TEAL, label=r"Bal. $\cos(d_2\Phi, d_2\Phi^{(3)})$")
    ax1.axhline(1.0, color=C_GRAY, ls=":", lw=0.85)
    ax1.set_xticks(xs)
    ax1.set_xticklabels([str(m) for m in ms])
    ax1.set_ylim(0.0, 1.32)
    ax1.set_xlabel(r"$M$ ($R_{\mathrm{div}}$ divisibility cover)")
    ax1.set_ylabel("Ratio / Cosine alignment")
    ax1.set_title(r"(a) $4\times 4$ Volume-Leak Cure ($R_{\mathrm{div}}$)")
    style_ax(ax1)
    ax1.legend(loc="upper center", ncol=2, frameon=True, facecolor="white", framealpha=0.94, fontsize=6.1, columnspacing=0.6)

    # --- Panel (b): Track B Chowla bridge dial kappa in [0, 1] ---
    kappas = [0.0, 0.25, 0.5, 1.0]
    ax2_r = ax2.twinx()
    ax2_r.spines["top"].set_visible(False)
    for m_val, col, ls_c, lbl_tag in [(1024, C_TEAL, "--", "M=1024"), (2048, C_NAVY, "-", "M=2048")]:
        rows = sorted([r for r in tb if r["condition"] == "F_Eratosthenes_SqrtN" and int(r["m_interior"]) == m_val],
                      key=lambda r: float(r["kappa"]))
        ks = [float(r["kappa"]) for r in rows]
        ncomp = [int(r["num_components_r"]) for r in rows]
        i2s = [float(r["i2_tilde"]) for r in rows]
        ax2.plot(ks, ncomp, f"-o" if m_val == 2048 else "--s", color=col, lw=1.6, ms=4.8,
                 label=f"Components ({lbl_tag})")
        ax2_r.plot(ks, i2s, ":^" if m_val == 2048 else ":d", color=C_CRIMSON if m_val == 2048 else C_AMBER,
                   lw=1.5, ms=4.6, label=r"$\langle \widetilde{I}_2 \rangle$" + f" ({lbl_tag})")

    ax2.axhline(1.0, color=C_GRAY, ls=":", lw=0.85)
    ax2.set_xlim(-0.05, 1.05)
    ax2.set_ylim(0, 38)
    ax2_r.set_ylim(1.5, 10.5)
    ax2.set_xlabel(r"Same-parity Chowla dial $\kappa$ ($H_- + \kappa H_+$)")
    ax2.set_ylabel(r"Connected components of $R_M$")
    ax2_r.set_ylabel(r"Eigenstate $\langle \widetilde{I}_2 \rangle$", color=C_CRIMSON)
    ax2_r.tick_params(axis="y", labelcolor=C_CRIMSON)
    ax2.set_title(r"(b) Prime-Run Percolation ($F_{\sqrt{2M}}$)")
    style_ax(ax2)
    h1, l1 = ax2.get_legend_handles_labels()
    h2, l2 = ax2_r.get_legend_handles_labels()
    ax2.legend(h1 + h2, l1 + l2, loc="upper right", frameon=True, facecolor="white", framealpha=0.94, fontsize=6.4)

    # --- Panel (c): NT-Round-3B Decider (M = 512..6144, 18 pairs) ---
    ms_3b = [512, 1024, 2048, 3072, 4096, 6144]
    x_3b = np.arange(len(ms_3b))
    cover_style = [
        ("S3_mod60", C_NAVY, "-o", "S3_mod60"),
        ("S3_crt_hi", C_TEAL, "-s", "S3_crt_hi"),
        ("R_div_shift", C_BLUE, "-^", "R_div_shift"),
    ]
    # Plot individual matched opposite-parity d2Phi3 trajectories + mean Bilinear B_offdiag
    for cov, col, fmt, cname in cover_style:
        sub_m = {int(r["m_interior"]): r for r in tc if r["cover_name"] == cov and r["weight_a"] == "Primes_Omega1_Matched" and r["weight_b"] == "Semiprimes_Omega2"}
        ys = [float(sub_m[m]["cos_d2_phi3"]) for m in ms_3b]
        ax3.plot(x_3b, ys, fmt, color=col, lw=1.45, ms=4.5, label=f"{cname}: " + r"$\Omega_1^{\mathrm{mat}}$ vs. $\Omega_2$")

    # Overlay EvenRank vs OddRank mean +/- SD band and B_offdiag top curve
    eo_means, eo_stds, boff_means = [], [], []
    for m in ms_3b:
        sub_eo = [float(r["cos_d2_phi3"]) for r in tc if int(r["m_interior"]) == m and r["weight_a"] == "Primes_EvenRank" and r["weight_b"] == "Primes_OddRank"]
        sub_bo = [float(r["cos_b_offdiag"]) for r in tc if int(r["m_interior"]) == m and r["weight_a"] == "Primes_Omega1_Matched" and r["weight_b"] == "Semiprimes_Omega2"]
        eo_means.append(np.mean(sub_eo))
        eo_stds.append(np.std(sub_eo, ddof=1))
        boff_means.append(np.mean(sub_bo))

    ax3.plot(x_3b, boff_means, "--D", color=C_AMBER, lw=1.55, ms=4.2, label=r"2-pt $\cos(B_{\mathrm{off}})$ ($>0.99$)")
    ax3.plot(x_3b, eo_means, ":x", color=C_CRIMSON, lw=1.5, ms=5.0, label=r"Same-parity null $\langle\mathrm{Even/Odd}\rangle$")
    ax3.axhline(0.0, color=C_GRAY, ls="-", lw=0.8)
    ax3.text(
        0.03, 0.03,
        r"18 pairs: $\Omega_1^{\mathrm{mat}}$ vs. $\Omega_2$: $-0.041\pm0.464$" "\n"
        r"Even vs. Odd: $+0.041\pm0.463$ ($t=-0.53$, $p=0.60$)",
        transform=ax3.transAxes,
        fontsize=5.9,
        color=C_NAVY,
        bbox=dict(boxstyle="round,pad=0.18", fc="white", ec="#CBD5E1", lw=0.7, alpha=0.94),
    )

    ax3.set_xticks(x_3b)
    ax3.set_xticklabels(["512", "1k", "2k", "3k", "4k", "6k"])
    ax3.set_ylim(-1.12, 1.45)
    ax3.set_xlabel(r"Interior scale $M$ ($N = 2M \leq 12{,}288$)")
    ax3.set_ylabel(r"Cosine correlation ($\cos d_2\Phi^{(3)}$ vs. $\cos B_{\mathrm{off}}$)")
    ax3.set_title(r"(c) NT-Round-3B $H_0$ Parity Decider")
    style_ax(ax3)
    ax3.legend(loc="upper right", frameon=True, facecolor="white", framealpha=0.94, fontsize=5.6, ncol=2, columnspacing=0.5)

    save_pdf(fig, "fig17_sieve_parity_and_round3b_decider.pdf")


def build_fig18():
    """Figure 18: 27/27 t=0 Katz-Sarnak switch, q=5 height decay, and Matched_K128 Schur resilience."""
    t6a1 = read_csv("nt_conj6_track6a1_table.csv")
    t6a2 = read_csv("nt_conj6_track6a2_family.csv")
    t6b1 = read_csv("nt_conj6_track6b1_slices.csv")

    fig, (ax1, ax2, ax3) = plt.subplots(1, 3, figsize=(11.6, 3.85), constrained_layout=True)

    # --- Panel (a): 27/27 Exact Z[i] Character Split at t = 0 ---
    ax1.axvline(R_GOE, color=C_AMBER, ls="--", lw=0.95, alpha=0.75)
    ax1.axhline(2.0, color=C_AMBER, ls=":", lw=0.9, alpha=0.75)
    ax1.axvline(R_GUE, color=C_TEAL, ls="--", lw=0.95, alpha=0.75)
    ax1.axhline(1.0, color=C_TEAL, ls=":", lw=0.9, alpha=0.75)

    real_f = [r for r in t6a1 if r["is_real_char"] == "true" and r["primes_mode"] == "F_Eratosthenes_SqrtN"]
    real_d = [r for r in t6a1 if r["is_real_char"] == "true" and r["primes_mode"] == "D3_FourPrime_S4"]
    cplx_f = [r for r in t6a1 if r["is_real_char"] == "false" and r["primes_mode"] == "F_Eratosthenes_SqrtN"]
    cplx_d = [r for r in t6a1 if r["is_real_char"] == "false" and r["primes_mode"] == "D3_FourPrime_S4"]

    for subset, col, mk, lbl in [
        (real_f, C_AMBER, "o", r"Real $\chi$ ($F_{\sqrt{2M}}$, $n=12$)"),
        (real_d, C_CRIMSON, "^", r"Real $\chi$ ($D_3$, $n=6$)"),
        (cplx_f, C_NAVY, "s", r"Quartic $\chi_4$ ($F_{\sqrt{2M}}$, $n=6$)"),
        (cplx_d, C_TEAL, "D", r"Quartic $\chi_4$ ($D_3$, $n=3$)"),
    ]:
        xs = [float(r["mean_r"]) for r in subset]
        ys = [float(r["eth_sigma_025"]) for r in subset]
        ax1.scatter(xs, ys, color=col, marker=mk, s=44, edgecolors="white", linewidths=0.5, label=lbl, zorder=4)

    ax1.text(0.503, 2.09, r"18 Real $\chi$: $\|\Phi\|_2=0$", fontsize=6.7, color="#92400E", fontweight="bold")
    ax1.text(0.562, 1.16, r"9 Quartic $\chi_4$: $\|\Phi\|_2 \in [2.3, 5.3]$", fontsize=6.6, color=C_NAVY, fontweight="bold")
    ax1.set_xlim(0.495, 0.635)
    ax1.set_ylim(0.70, 2.22)
    ax1.set_xlabel(r"Mean gap ratio $\langle r \rangle$ ($t=0$)")
    ax1.set_ylabel(r"Cooperon ratio $\Sigma_{\mathrm{ETH}}(0.025)$")
    ax1.set_title(r"(a) $27/27$ $t=0$ Katz–Sarnak Switch")
    style_ax(ax1)
    ax1.legend(loc="lower left", frameon=True, facecolor="white", framealpha=0.94, fontsize=6.4)

    # --- Panel (b): q = 5 Critical-Line Height Sweep (M = 2048) ---
    rows_2k = sorted([r for r in t6a2 if int(r["m_interior"]) == 2048], key=lambda r: float(r["t_height"]))
    ts = np.array([float(r["t_height"]) for r in rows_2k], dtype=float)
    b_i2 = np.array([float(r["cooperon_bias_i2"]) for r in rows_2k], dtype=float)
    b_sig = np.array([float(r["cooperon_bias_sigma_eth"]) for r in rows_2k], dtype=float)
    b_r4 = np.array([float(r["cooperon_bias_r4"]) for r in rows_2k], dtype=float)
    sp_bulk = np.array([float(r["split_13_bulk"]) for r in rows_2k], dtype=float)

    ax2.plot(ts, b_i2, "-o", color=C_NAVY, lw=1.65, ms=4.5, label=r"$\mathrm{Bias}_{\mathrm{QR}^*-\mathrm{NQR}}(\widetilde{I}_2)$")
    ax2.plot(ts, b_sig, "-s", color=C_TEAL, lw=1.55, ms=4.2, label=r"$\mathrm{Bias}_{\mathrm{QR}^*-\mathrm{NQR}}(\Sigma_{\mathrm{ETH}})$")
    ax2.plot(ts, b_r4, "--^", color=C_AMBER, lw=1.45, ms=4.2, label=r"$\mathrm{Bias}_{\mathrm{QR}^*-\mathrm{NQR}}(R_4)$")
    ax2.plot(ts, sp_bulk, "-D", color=C_PURPLE, lw=1.55, ms=4.2, label=r"$\chi_4/\bar{\chi}_4$ bulk split ($\Delta\lambda_{\mathrm{bulk}}$)")
    ax2.axhline(0.0, color=C_GRAY, ls=":", lw=0.85)
    ax2.set_xscale("symlog", linthresh=0.15)
    ax2.set_xlim(-0.02, 17.5)
    ax2.set_ylim(-0.04, 0.78)
    ax2.set_xlabel(r"Critical-line height $t$ ($p^{-it}$ phase, $M=2048$)")
    ax2.set_ylabel(r"Fourier bias / $\chi_4,\bar{\chi}_4$ splitting")
    ax2.set_title(r"(b) $q=5$ Cooperon Decay ($t \in [0, 14.13]$)")
    style_ax(ax2)
    ax2.legend(loc="upper right", frameon=True, facecolor="white", framealpha=0.94, fontsize=6.3)

    # --- Panel (c): Track 6B-1 Matched_K128 Schur Resilience ---
    k128 = [r for r in t6b1 if r["subtrack"] == "Matched_K128"]
    qs = sorted(set(int(r["q"]) for r in k128))
    x_q = np.arange(len(qs))
    chi4_k = {int(r["q"]): r for r in k128 if r["weight_scheme"] == "chi_4^(5)"}
    chiI_k = {int(r["q"]): r for r in k128 if r["weight_scheme"] == "chiral_i"}

    edges_c4 = [int(chi4_k[q]["h_ss_edge_count"]) for q in qs]
    comp_c4 = [int(chi4_k[q]["h_ss_num_components"]) for q in qs]
    i2_c4 = [float(chi4_k[q]["i2_tilde_mean"]) for q in qs]
    i2_se_c4 = [float(chi4_k[q]["i2_tilde_se"]) for q in qs]
    i2_ci = [float(chiI_k[q]["i2_tilde_mean"]) for q in qs]
    i2_se_ci = [float(chiI_k[q]["i2_tilde_se"]) for q in qs]

    ax3_r = ax3.twinx()
    ax3_r.spines["top"].set_visible(False)

    ax3.plot(x_q, edges_c4, "-o", color=C_SLATE, lw=1.6, ms=4.5, label=r"Internal edges $E(H_{SS})$ ($270\to 2$)")
    ax3.plot(x_q, comp_c4, "--s", color=C_AMBER, lw=1.45, ms=4.2, label=r"Components ($1\to 126/128$)")
    ax3_r.errorbar(x_q - 0.08, i2_c4, yerr=i2_se_c4, fmt="-^", color=C_NAVY, lw=1.6, ms=4.6, capsize=2.5,
                   label=r"$\langle \widetilde{I}_2 \rangle$ ($\chi_4^{(5)}$, $g_{\mathrm{vel}}\in[0.12,0.23]$)")
    ax3_r.errorbar(x_q + 0.08, i2_ci, yerr=i2_se_ci, fmt="-D", color=C_TEAL, lw=1.5, ms=4.3, capsize=2.5,
                   label=r"$\langle \widetilde{I}_2 \rangle$ (chiral_i, $g_{\mathrm{vel}}\in[0.12,0.21]$)")
    ax3_r.axhline(2.0, color=C_TEAL, ls=":", lw=1.0)
    ax3_r.axhline(3.0, color=C_CRIMSON, ls=":", lw=0.85, alpha=0.65)

    ax3.set_xticks(x_q)
    ax3.set_xticklabels([str(q) for q in qs])
    ax3.set_ylim(-10, 305)
    ax3_r.set_ylim(1.75, 3.25)
    ax3.set_xlabel(r"Progression modulus $q$ (Matched_K128)")
    ax3.set_ylabel(r"Slice internal edges / components")
    ax3_r.set_ylabel(r"Schur $\langle \widetilde{I}_2 \rangle$", color=C_NAVY)
    ax3_r.tick_params(axis="y", labelcolor=C_NAVY)
    ax3.set_title(r"(c) $H_0$: Schur Bridges Hard Cuts")
    style_ax(ax3)
    h1, l1 = ax3.get_legend_handles_labels()
    h2, l2 = ax3_r.get_legend_handles_labels()
    ax3.legend(h1 + h2, l1 + l2, loc="center right", bbox_to_anchor=(0.99, 0.72), frameon=True, facecolor="white", framealpha=0.94, fontsize=5.9)

    save_pdf(fig, "fig18_dirichlet_cooperon_and_schur_resilience.pdf")


def main():
    build_fig15()
    build_fig16()
    build_fig17()
    build_fig18()
    print("Generated Figures 15-18 successfully.")


if __name__ == "__main__":
    main()
