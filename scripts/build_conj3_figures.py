#!/usr/bin/env python3
"""Deterministic vector PDF figure generator for Part III (Conjecture 3) of monograph_master.tex.

Reads exclusively from frozen JSON/CSV artifacts under results/ and produces:
  - figures/fig9_eth_diagonal_and_mazur.pdf
  - figures/fig10_offdiag_gaussianity_and_cooperon.pdf
  - figures/fig11_kubo_poisson_bridge_and_isotropy.pdf
"""

import csv
import json
import os
from collections import defaultdict
from pathlib import Path

os.environ.setdefault("MPLCONFIGDIR", "/tmp/mpl_cache_conjecture3")

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

ROOT = Path(__file__).resolve().parents[1]
RES = ROOT / "results"
FIGS = ROOT / "figures"
FIGS.mkdir(parents=True, exist_ok=True)

# Match Parts I & II archival academic styling verbatim (serif typography, embedded TrueType fonts).
plt.rcParams.update({
    "font.family": "serif",
    "font.serif": ["DejaVu Serif", "Times New Roman", "serif"],
    "mathtext.fontset": "stix",
    "font.size": 9.5,
    "axes.titlesize": 10.0,
    "axes.labelsize": 9.5,
    "xtick.labelsize": 8.5,
    "ytick.labelsize": 8.5,
    "legend.fontsize": 7.4,
    "figure.titlesize": 10.5,
    "axes.linewidth": 0.8,
    "lines.linewidth": 1.45,
    "lines.markersize": 4.5,
    "pdf.fonttype": 42,
    "ps.fonttype": 42,
    "savefig.bbox": "tight",
    "savefig.pad_inches": 0.06,
})

# Colorblind-safe academic palette matching scripts/build_figures.py and scripts/build_conj2_figures.py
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


def find_sys(metrics, run_id):
    for s in metrics["systems"]:
        if s["run_id"] == run_id:
            return s
    raise KeyError(f"Missing run_id: {run_id}")


def find_obs(sys_obj, obs_label):
    for o in sys_obj["eth_observables"]:
        if o["obs_label"] == obs_label:
            return o
    raise KeyError(f"Missing obs {obs_label} in {sys_obj['run_id']}")


def find_mode(sys_obj, mode_label):
    for km in sys_obj["kubo_modes"]:
        if km["mode_label"] == mode_label:
            return km
    raise KeyError(f"Missing mode {mode_label} in {sys_obj['run_id']}")


def find_fit(metrics, ladder_label, obs_label):
    for sf in metrics["scaling_fits"]:
        if sf["ladder_label"] == ladder_label and sf["obs_label"] == obs_label:
            return sf
    raise KeyError(f"Missing scaling fit {ladder_label} {obs_label}")


def build_fig9(metrics):
    """Figure 9: Diagonal ETH Diffusive M^{-1/3} Scaling & Infinite-Time Mazur / Borel Breakdown."""
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.2, 4.30), constrained_layout=True)

    # --- Panel (a): Log-log sigma_diag^2 vs M_gc across 4 scaling ladders ---
    ladders = [
        ("3d_chiral_weyl_f34", "O_q100", "3D Chiral $O_{\\mathbf{q}_{100}}$", C_NAVY, "-o", 1.7, True),
        ("3d_real_weyl_f34", "O_q100", "3D Real $O_{\\mathbf{q}_{100}}$", C_AMBER, "--s", 1.45, True),
        ("3d_chiral_weyl_f34", "O_q111", "3D Chiral $O_{\\mathbf{q}_{111}}$", C_TEAL, "-^", 1.55, True),
        ("3d_real_weyl_f34", "O_q111", "3D Real $O_{\\mathbf{q}_{111}}$", C_PURPLE, "--v", 1.35, True),
        ("2d_real_weyl_f58", "O_q10", "2D Real $f=\\frac{5}{8}$ $O_{\\mathbf{q}_{10}}$", C_CRIMSON, ":D", 1.45, False),
        ("2d_chiral_weyl_f58", "O_q10", "2D Chiral $f=\\frac{5}{8}$ $O_{\\mathbf{q}_{10}}$", C_BLUE, "-.P", 1.40, False),
    ]
    for lad, obs, name, col, fmt, lw, show_r2 in ladders:
        sf = find_fit(metrics, lad, obs)
        gam = sf["gamma_diag_exponent"]
        r2 = sf["r2_loglog"]
        if show_r2:
            r2_str = f"{r2:.3f}".lstrip("0")
            lab = f"{name} ($\\gamma={gam:.3f}, R^2={r2_str}$)"
        else:
            tag = "loc." if "real" in lad else "HLN"
            lab = f"{name} ($\\gamma={gam:.3f}$, {tag})"
        ax1.loglog(sf["dims"], sf["sigma_diag_sqs"], fmt, color=col, lw=lw, ms=5.0, label=lab)

    # Single point for nilpotent Heis_3(Z/16Z) O_q100
    h16 = find_sys(metrics, "D_heis16_weyl_f34_chiral")
    h16_o = find_obs(h16, "O_q100")
    ax1.loglog([h16["dim_gc"]], [h16_o["sigma_diag_sq"]], "*", color=C_SLATE, ms=8.5,
               zorder=6, label=f"$\\mathrm{{Heis}}_3(16)$ Chiral $O_{{\\mathbf{{q}}_{{100}}}}$ ($M={h16['dim_gc']}$)")

    # Reference diffusive slope M^{-1/3} guide segment right above 3D Chiral O_q100
    xs_ref = np.array([600.0, 3600.0])
    ys_diff = 0.0102 * (xs_ref / 600.0) ** (-1.0 / 3.0)
    ax1.loglog(xs_ref, ys_diff, "-", color="#334155", lw=1.05, alpha=0.70)
    ax1.text(1750, 0.0078, r"Diffusive ETH $\propto M^{-1/3}$", fontsize=7.4, color="#1E293B",
             rotation=-9.0, ha="center", va="bottom")

    # Reference local-ETH slope M^{-1} guide segment in lower-left open white space
    xs_loc = np.array([440.0, 1120.0])
    ys_loc = 0.00255 * (xs_loc / 440.0) ** (-1.0)
    ax1.loglog(xs_loc, ys_loc, ":", color=C_SLATE, lw=1.15, alpha=0.85)
    ax1.text(710, 0.00122, r"Slope $M^{-1}$ guide", fontsize=7.2, color=C_SLATE,
             rotation=-23.5, ha="center", va="top")

    ax1.set_xlim(380, 5000)
    ax1.set_ylim(4.0e-4, 5.2)
    ax1.set_xlabel(r"Active giant-component Hilbert dimension $M_{\mathrm{gc}}$")
    ax1.set_ylabel(r"Diagonal ETH variance $\sigma_{\mathrm{diag}}^2(O)$")
    ax1.set_title(r"(a) Diagonal ETH Scaling: 3D Diffusive $M^{-1/3}$ vs. 2D Arrest")
    style_ax(ax1)
    ax1.legend(loc="upper center", frameon=True, facecolor="white", framealpha=0.94,
               edgecolor="#CBD5E1", fontsize=6.25, ncol=2, borderpad=0.30,
               labelspacing=0.22, columnspacing=0.85, handlelength=1.7)

    # --- Panel (b): Infinite-time Mazur plateau M_inf & Borel vs Incommensurate breakdown ---
    bar_specs = [
        ("Heis$_3$(16)\nChiral", "D_heis16_weyl_f34_chiral", "O_q100", C_TEAL),
        ("$c3_{12}$\nChiral", "D_c3_12_weyl_f34_chiral", "O_q100", C_NAVY),
        ("$\mathrm{PSL}_{17}$\n$R_{\\mathrm{inc}}$", "D_psl17_inc_chiral", "O_coset_sign", C_BLUE),
        ("$c3_{12}$\nReal", "C_c3_12_weyl_f34_real", "O_q100", C_AMBER),
        ("$\mathrm{PSL}_{17}$\nBorel $R_{\\mathrm{alg}}$", "B_psl17_borel_chiral", "O_coset_sign", C_CRIMSON),
        ("2D $p3_{32}$\nChiral", "B_p3_32_weyl_f58_chiral", "O_q10", "#0284C7"),
        ("2D $p3_{32}$\nReal", "B_p3_32_weyl_f58_real", "O_q10", "#DC2626"),
        ("2D $p3_{24}$\nReal", "B_p3_24_weyl_f58_real", "O_q10", "#991B1B"),
    ]
    labels, m_infs, r4s, cols = [], [], [], []
    for lbl, rid, obs, col in bar_specs:
        o = find_obs(find_sys(metrics, rid), obs)
        labels.append(lbl)
        m_infs.append(o["m_inf_o"])
        r4s.append(o["r4_off"])
        cols.append(col)

    xs = np.arange(len(labels))
    bars = ax2.bar(xs, m_infs, width=0.64, color=cols, alpha=0.88, edgecolor="#1E293B", linewidth=0.65)
    ax2.set_yscale("log")
    ax2.set_ylim(1.5e-3, 1.8)
    ax2.set_xticks(xs)
    ax2.set_xticklabels(labels, fontsize=7.0)
    ax2.set_ylabel(r"Basis-invariant infinite-time plateau $M_\infty(O)$")
    ax2.set_title(r"(b) Infinite-Time Mazur Floor & Commensurate Breakdown")
    style_ax(ax2)

    for b, val, r4 in zip(bars, m_infs, r4s):
        x_c = b.get_x() + b.get_width() / 2.0
        r4_txt = f"$R_4$={r4:.1f}" if r4 >= 9.95 else f"$R_4$={r4:.2f}"
        ax2.text(x_c, val * 1.15, f"{val:.3f}\n({r4_txt})", ha="center", va="bottom",
                 fontsize=6.35, color="#1E293B", linespacing=1.05)

    # Highlight Borel Mazur breakdown callout in upper-left open white space (computed strictly from JSON)
    o_bor = find_obs(find_sys(metrics, "B_psl17_borel_chiral"), "O_coset_sign")
    o_inc = find_obs(find_sys(metrics, "D_psl17_inc_chiral"), "O_coset_sign")
    ratio_bor = o_bor["m_inf_o"] / o_inc["m_inf_o"]
    ax2.text(0.03, 0.94,
             "Borel $R_{\\mathrm{alg}}$ vs. $R_{\\mathrm{inc}}$ ($O_{\\mathrm{coset}}$):\n"
             f"${ratio_bor:.1f}\\times$ higher $M_\\infty$ floor (${o_bor['m_inf_o']:.3f}$ vs. ${o_inc['m_inf_o']:.3f}$)\n"
             f"$R_4 = {o_bor['r4_off']:.2f}$ vs. ${o_inc['r4_off']:.2f}$ (Thm. 12.2 Mazur)",
             transform=ax2.transAxes, fontsize=7.0, va="top", ha="left", color=C_CRIMSON,
             bbox=dict(boxstyle="round,pad=0.30", facecolor="#FEF2F2", edgecolor=C_CRIMSON, alpha=0.92, lw=0.75))

    out = FIGS / "fig9_eth_diagonal_and_mazur.pdf"
    fig.savefig(out, metadata={"CreationDate": None})
    plt.close(fig)
    print(f"Wrote {out} ({out.stat().st_size:,} bytes)")


def build_fig10(metrics):
    """Figure 10: Off-Diagonal ETH Distributions P(u) & Universal Cooperon Ratio Sigma_ETH."""
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.2, 4.30), constrained_layout=True)

    # Load empirical PDF histograms
    hists = defaultdict(list)
    with open(RES / "conj3_round1_distributions.csv") as f:
        for row in csv.DictReader(f):
            hists[(row["run_id"], row["obs_label"])].append(
                (float(row["u_mid"]), float(row["pdf_emp"]))
            )

    # --- Panel (a): Semilog empirical PDF P(u) ---
    u_grid = np.linspace(0.03, 5.95, 400)
    pdf_exp = np.exp(-u_grid)
    pdf_chi2 = np.exp(-0.5 * u_grid) / np.sqrt(2.0 * np.pi * u_grid)

    ax1.semilogy(u_grid, pdf_exp, "--", color=C_TEAL, lw=1.6, zorder=4,
                 label=r"Exact GUE $\exp(-u)$ ($R_4=2$, $R_1=4/\pi$)")
    ax1.semilogy(u_grid, pdf_chi2, "-.", color=C_PURPLE, lw=1.45, zorder=4,
                 label=r"Exact GOE $(2\pi u)^{-1/2}e^{-u/2}$ ($R_4=3$, $R_1=\pi/2$)")

    def plot_emp(rid, obs, label, col, marker, step=2, ms=4.2, ls="-"):
        pts = hists[(rid, obs)]
        xs = np.array([p[0] for p in pts if p[1] > 0])
        ys = np.array([p[1] for p in pts if p[1] > 0])
        ax1.semilogy(xs, ys, ls, color=col, lw=1.0, alpha=0.55)
        ax1.semilogy(xs[::step], ys[::step], marker, color=col, ms=ms, markeredgewidth=0.6,
                     markeredgecolor="white", zorder=5, label=label)

    o_c12_d111 = find_obs(find_sys(metrics, "D_c3_12_weyl_f34_chiral"), "O_q111")
    o_c12_c111 = find_obs(find_sys(metrics, "C_c3_12_weyl_f34_real"), "O_q111")
    o_p24_c10 = find_obs(find_sys(metrics, "B_p3_24_weyl_f58_real"), "O_q10")
    o_c12_d100 = find_obs(find_sys(metrics, "D_c3_12_weyl_f34_chiral"), "O_q100")
    o_c12_c100 = find_obs(find_sys(metrics, "C_c3_12_weyl_f34_real"), "O_q100")

    ks_d111 = f"{o_c12_d111['ks_exp']:.4f}".lstrip("0")
    ks_c111 = f"{o_c12_c111['ks_chi2_1']:.4f}".lstrip("0")
    plot_emp("D_c3_12_weyl_f34_chiral", "O_q111",
             f"$c3_{{12}}$ Chiral $O_{{\\mathbf{{q}}_{{111}}}}$ ($R_4={o_c12_d111['r4_off']:.3f}$, $\\mathrm{{KS}}={ks_d111}$)",
             C_NAVY, "o", step=2, ms=4.5)
    plot_emp("C_c3_12_weyl_f34_real", "O_q111",
             f"$c3_{{12}}$ Real $O_{{\\mathbf{{q}}_{{111}}}}$ ($R_4={o_c12_c111['r4_off']:.3f}$, $\\mathrm{{KS}}={ks_c111}$)",
             C_AMBER, "s", step=2, ms=4.2)
    plot_emp("B_p3_24_weyl_f58_real", "O_q10",
             f"2D $p3_{{24}}$ Real $O_{{\\mathbf{{q}}_{{10}}}}$ ($R_4={o_p24_c10['r4_off']:.2f}$, localized)",
             C_CRIMSON, "D", step=2, ms=4.0, ls=":")

    ax1.text(0.03, 0.05,
             "Un-rescaled Thouless slice ($\\Delta\\phi < 0.03$, $O_{\\mathbf{q}_{100}}$):\n"
             f"Chiral $R_4^{{\\mathrm{{Th}}}} = {o_c12_d100['r4_thouless_unrescaled']:.3f}$ vs. Real $R_4^{{\\mathrm{{Th}}}} = {o_c12_c100['r4_thouless_unrescaled']:.3f}$",
             transform=ax1.transAxes, fontsize=7.0, va="bottom", ha="left", color=C_NAVY,
             bbox=dict(boxstyle="round,pad=0.28", facecolor="#F8FAFC", edgecolor="#CBD5E1", alpha=0.94, lw=0.75))

    ax1.set_xlim(0.0, 6.0)
    ax1.set_ylim(1.8e-3, 6.5)
    ax1.set_xlabel(r"Cell-normalized off-diagonal intensity $u = |O_{ab}|^2 / \langle |O_{ab}|^2 \rangle_c$")
    ax1.set_ylabel(r"Empirical probability density $P(u)$")
    ax1.set_title(r"(a) Off-Diagonal ETH Distributions: Class A vs. Class AI vs. 2D")
    style_ax(ax1)
    ax1.legend(loc="upper right", frameon=True, facecolor="white", framealpha=0.92,
               edgecolor="#CBD5E1", fontsize=6.7, borderpad=0.35, labelspacing=0.26)

    # --- Panel (b): Universal Cooperon Ratio Sigma_ETH with 10-block jackknife SE bars ---
    sys_specs = [
        ("$c3_6$\nChiral", "D_c3_6_weyl_f34_chiral", "O_q100", "O_q111", C_NAVY),
        ("$c3_8$\nChiral", "D_c3_8_weyl_f34_chiral", "O_q100", "O_q111", C_NAVY),
        ("$c3_{12}$\nChiral", "D_c3_12_weyl_f34_chiral", "O_q100", "O_q111", C_NAVY),
        ("$c3_{12}$\n$f=\\frac{5}{8}$ D", "D_c3_12_weyl_f58_chiral", "O_q100", "O_q111", C_TEAL),
        ("Heis$_{16}$\nChiral", "D_heis16_weyl_f34_chiral", "O_q100", "O_q111", C_TEAL),
        ("$c3_6$\nReal", "C_c3_6_weyl_f34_real", "O_q100", "O_q111", C_AMBER),
        ("$c3_8$\nReal", "C_c3_8_weyl_f34_real", "O_q100", "O_q111", C_AMBER),
        ("$c3_{12}$\nReal", "C_c3_12_weyl_f34_real", "O_q100", "O_q111", C_AMBER),
        ("2D $p3_{32}$\nChiral", "B_p3_32_weyl_f58_chiral", "O_q10", "O_q11", C_BLUE),
        ("2D $p3_{32}$\nReal", "B_p3_32_weyl_f58_real", "O_q10", "O_q11", C_CRIMSON),
        ("2D $p3_{24}$\nReal", "B_p3_24_weyl_f58_real", "O_q10", "O_q11", "#991B1B"),
    ]
    xs = np.arange(len(sys_specs))
    ax2.axhline(1.0, color=C_NAVY, ls="--", lw=1.25, alpha=0.85, label=r"Exact GUE Class A ($\Sigma_{\mathrm{ETH}} = 1$)")
    ax2.axhline(2.0, color=C_AMBER, ls="-.", lw=1.25, alpha=0.90, label=r"Exact GOE Class AI ($\Sigma_{\mathrm{ETH}} = 2$)")
    ax2.axhspan(0.92, 1.08, color=C_NAVY, alpha=0.07)
    ax2.axhspan(1.88, 2.12, color=C_AMBER, alpha=0.07)

    # Vertical dividers separating 3D/4D Chiral | 3D Real | 2D Localized
    ax2.axvline(4.5, color=C_GRAY, ls=":", lw=0.9)
    ax2.axvline(7.5, color=C_GRAY, ls=":", lw=0.9)

    for i, (lbl, rid, obs0, obs1, col) in enumerate(sys_specs):
        s_obj = find_sys(metrics, rid)
        o0 = find_obs(s_obj, obs0)
        o1 = find_obs(s_obj, obs1)
        ax2.errorbar(i - 0.14, o0["sigma_eth_025"], yerr=o0["sigma_eth_025_se_jack"],
                     fmt="o", color=col, ms=4.8, capsize=2.2, elinewidth=1.05, zorder=5)
        ax2.errorbar(i + 0.14, o1["sigma_eth_025"], yerr=o1["sigma_eth_025_se_jack"],
                     fmt="s", color=col, markerfacecolor="white", markeredgewidth=1.15,
                     ms=4.5, capsize=2.2, elinewidth=1.05, zorder=5)

    # Legend proxies for filled vs open markers
    ax2.plot([], [], "o", color=C_SLATE, ms=4.8, label=r"Primary mode ($O_{\mathbf{q}_{100}}$ / $O_{\mathbf{q}_{10}}$)")
    ax2.plot([], [], "s", color=C_SLATE, mfc="white", mew=1.15, ms=4.5, label=r"Secondary mode ($O_{\mathbf{q}_{111}}$ / $O_{\mathbf{q}_{11}}$)")

    ax2.set_yscale("log")
    ax2.set_ylim(0.55, 34.0)
    ax2.set_yticks([0.6, 1.0, 2.0, 5.0, 10.0, 20.0])
    ax2.get_yaxis().set_major_formatter(matplotlib.ticker.ScalarFormatter())
    ax2.set_xticks(xs)
    ax2.set_xticklabels([x[0] for x in sys_specs], fontsize=6.45)
    ax2.set_ylabel(r"Cooperon ratio $\Sigma_{\mathrm{ETH}} = \sigma_{\mathrm{diag}}^2 / \sigma_{\mathrm{off}}^2(\Delta\phi < 0.025)$")
    ax2.set_title(r"(b) Universal Cooperon Variance Ratio (10-Block Jackknife SE)")
    style_ax(ax2)
    ax2.legend(loc="upper left", frameon=True, facecolor="white", framealpha=0.93,
               edgecolor="#CBD5E1", fontsize=6.55, ncol=1, borderpad=0.32, labelspacing=0.24)

    # Subtle group annotations positioned cleanly below all error bars
    ax2.text(2.0, 0.59, "3D / 4D Chiral\n(Class A $\\to 1.00$)", ha="center", va="bottom",
             fontsize=6.65, color=C_NAVY, fontweight="bold")
    ax2.text(6.0, 0.59, "3D Real\n(Class AI $\\to 2.0$)", ha="center", va="bottom",
             fontsize=6.65, color="#B45309", fontweight="bold")
    ax2.text(9.1, 0.59, "2D Loc.\n(Fails)", ha="center", va="bottom",
             fontsize=6.65, color=C_CRIMSON, fontweight="bold")

    out = FIGS / "fig10_offdiag_gaussianity_and_cooperon.pdf"
    fig.savefig(out, metadata={"CreationDate": None})
    plt.close(fig)
    print(f"Wrote {out} ({out.stat().st_size:,} bytes)")


def build_fig11(metrics, conj2_metrics):
    """Figure 11: Discrete Poisson-Lorentzian Kubo Spectral Function & SO(3) Spectral Isotropy."""
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.2, 4.30), constrained_layout=True)

    c12_d = find_sys(metrics, "D_c3_12_weyl_f34_chiral")
    c12_c = find_sys(metrics, "C_c3_12_weyl_f34_real")
    c12_a = find_sys(metrics, "A_c3_12_uncut_chiral")
    h16_d = find_sys(metrics, "D_heis16_weyl_f34_chiral")

    # --- Panel (a): Low-frequency Kubo S_ETH(q, dphi) on c3_12 ---
    for mlab, tex_q, col, mk in [
        ("q_100", r"\mathbf{q}_{100}", C_NAVY, "o"),
        ("q_1m10", r"\mathbf{q}_{1,-1,0}", C_TEAL, "s"),
        ("q_111", r"\mathbf{q}_{111}", C_BLUE, "^"),
    ]:
        km = find_mode(c12_d, mlab)
        xs = np.array([b["dphi_mid"] for b in km["fine25_bins"]])
        ys = np.array([b["s_eth"] for b in km["fine25_bins"]])
        yfit = np.array([b["s_poisson_fit"] for b in km["fine25_bins"]])
        g_str = f"{km['gamma_eth']:.3f}".lstrip("0")
        r2_str = f"{km['r2_eth_fit']:.3f}".lstrip("0")
        leg = f"Chiral ${tex_q}$ ($\\Gamma_{{\\mathrm{{ETH}}}}={g_str}, R^2={r2_str}$)"
        ax1.plot(xs, ys, mk, color=col, ms=4.1, alpha=0.90, zorder=5, label=leg)
        ax1.plot(xs, yfit, "-", color=col, lw=1.35, alpha=0.88, zorder=4)

    # Parameter-free Track A prediction on q_100
    km100 = find_mode(c12_d, "q_100")
    xs100 = np.array([b["dphi_mid"] for b in km100["fine25_bins"]])
    ypred = np.array([b["s_track_a_pred"] for b in km100["fine25_bins"]])
    r2_ta_str = f"{km100['r2_track_a_pred']:.3f}".lstrip("0")
    ax1.plot(xs100, ypred, "--", color=C_AMBER, lw=1.65, zorder=6,
             label=f"Track A pred. $\\mathbf{{q}}_{{100}}$ (0 width params, $R^2_{{\\mathrm{{TA}}}}={r2_ta_str}$)")

    # Uncut c3_12 q_100 Bragg spikes
    km_unc = find_mode(c12_a, "q_100")
    xs_u = np.array([b["dphi_mid"] for b in km_unc["fine25_bins"]])
    ys_u = np.array([b["s_eth"] for b in km_unc["fine25_bins"]])
    ax1.plot(xs_u, ys_u, ":x", color=C_CRIMSON, lw=1.1, ms=3.8, alpha=0.80, zorder=3,
             label=r"Uncut $c3_{12}$ $\mathbf{q}_{100}$ (Bragg spikes)")

    # Mark Thouless plateau half-width Gamma_ETH(q_100) directly from JSON
    g100 = km100["gamma_eth"]
    g_th_100 = g100 / c12_d["bulk_mean_phase_spacing"]
    g100_str = f"{g100:.3f}".lstrip("0")
    ax1.axvline(g100, color=C_NAVY, ls=":", lw=1.05, alpha=0.65)
    ax1.annotate(f"$\\Delta\\phi_{{\\mathrm{{Th}}}}=\\Gamma_{{\\mathrm{{ETH}}}}(\\mathbf{{q}}_{{100}})={g100_str}$\n($g_{{\\mathrm{{Th}}}}={g_th_100:.1f}$)",
                 xy=(g100, 4.95), xytext=(0.088, 5.15),
                 fontsize=7.0, color=C_NAVY,
                 arrowprops=dict(arrowstyle="->", color=C_NAVY, lw=0.85),
                 bbox=dict(boxstyle="round,pad=0.24", facecolor="#F8FAFC", edgecolor="#CBD5E1", alpha=0.92, lw=0.7))

    ax1.set_xlim(0.0, 0.252)
    ax1.set_ylim(0.0, 7.65)
    ax1.set_xlabel(r"Cayley eigenphase difference $\Delta\phi = |\phi_a - \phi_b|$")
    ax1.set_ylabel(r"Kubo–ETH spectral density $S_{\mathrm{ETH}}(\mathbf{q}, \Delta\phi)$")
    ax1.set_title(f"(a) Discrete Poisson–Lorentzian Kubo Bridge ($c3_{{12}}$, $M_{{\\mathrm{{gc}}}}={c12_d['dim_gc']}$)")
    style_ax(ax1)
    ax1.legend(loc="upper right", frameon=True, facecolor="white", framealpha=0.93,
               edgecolor="#CBD5E1", fontsize=6.55, borderpad=0.30, labelspacing=0.24)

    # --- Panel (b): Gamma_ETH(q) vs q_eff^2 & SO(3) Spectral Isotropy ---
    mode_order = ["q_100", "q_1m10", "q_110", "q_111"]
    q_x = np.array([find_mode(c12_d, m)["q_eff_sq"] for m in mode_order])
    # Slight horizontal jitter solely at q_eff^2 = 0.50 (q_1m10 vs q_110) so markers don't collide
    q_x_jit = np.array([0.25, 0.491, 0.509, 0.75])

    g_chiral = np.array([find_mode(c12_d, m)["gamma_eth"] for m in mode_order])
    g_real = np.array([find_mode(c12_c, m)["gamma_eth"] for m in mode_order])
    g_uncut = np.array([find_mode(c12_a, m)["gamma_eth"] for m in mode_order])

    # Isotropic reference ray D_bulk * q_eff^2 read strictly from frozen Conjecture 2 Track B JSON
    d_bulk = [r["d_eff_20_60"] for r in conj2_metrics["track_b_hydro"] if r["run_id"] == "D2_c3_24_weyl_chiral"][0]
    q_line = np.linspace(0.0, 0.80, 100)
    ax2.plot(q_line, d_bulk * q_line, "--", color=C_TEAL, lw=1.15, alpha=0.85,
             label=f"Isotropic ray $D_{{\\mathrm{{bulk}}}}\\,q_{{\\mathrm{{eff}}}}^2$ ($D={d_bulk:.3f}$, Conj. 2)")

    ax2.plot(q_x_jit, g_chiral, "-o", color=C_NAVY, lw=1.6, ms=5.5, zorder=5,
             label=f"$c3_{{12}}$ Chiral Weyl ($\\mathrm{{aniso}}={c12_d['kubo_aniso_par_over_perp']:.3f}$)")
    ax2.plot(q_x_jit, g_real, "--s", color=C_AMBER, lw=1.45, ms=5.0, zorder=5,
             label=f"$c3_{{12}}$ Real Weyl ($\\mathrm{{aniso}}={c12_c['kubo_aniso_par_over_perp']:.3f}$)")
    ax2.plot(q_x_jit, g_uncut, ":x", color=C_CRIMSON, lw=1.25, ms=5.2, zorder=4,
             label=f"$c3_{{12}}$ Uncut Chiral ($\\mathrm{{aniso}}={c12_a['kubo_aniso_par_over_perp']:.3f}$)")

    # Label the modes cleanly in open white space
    ax2.text(0.25, 0.044, r"$\mathbf{q}_{100}$", ha="center", va="top", fontsize=7.2, color=C_SLATE)
    ax2.text(0.455, 0.075, r"$\mathbf{q}_{1,-1,0}$", ha="center", va="top", fontsize=7.0, color=C_SLATE)
    ax2.text(0.555, 0.098, r"$\mathbf{q}_{110}$", ha="left", va="center", fontsize=7.0, color=C_SLATE)
    ax2.text(0.75, 0.165, r"$\mathbf{q}_{111}$", ha="center", va="bottom", fontsize=7.2, color=C_SLATE)

    ax2.set_xlim(0.16, 0.83)
    ax2.set_ylim(0.015, 0.255)
    ax2.set_xlabel(r"Effective discrete squared wavevector $q_{\mathrm{eff}}^2$")
    ax2.set_ylabel(r"Kubo relaxation width $\Gamma_{\mathrm{ETH}}(\mathbf{q})$")
    ax2.set_title(r"(b) Kubo Dispersion $\Gamma_{\mathrm{ETH}}(\mathbf{q})$ & $\mathrm{SO}(3)$ Isotropy")
    style_ax(ax2)
    ax2.legend(loc="lower right", frameon=True, facecolor="white", framealpha=0.93,
               edgecolor="#CBD5E1", fontsize=6.6, borderpad=0.30, labelspacing=0.25)

    # Compact upper-left inset positioned completely above the Uncut curve
    ax_in = ax2.inset_axes([0.07, 0.62, 0.44, 0.30])
    in_labels = ["Chiral\n$c3_{12}$", "Real\n$c3_{12}$", "Uncut\n$c3_{12}$", "Heis$_3$\n$(16)$"]
    in_vals = [
        c12_d["kubo_aniso_par_over_perp"],
        c12_c["kubo_aniso_par_over_perp"],
        c12_a["kubo_aniso_par_over_perp"],
        h16_d["kubo_aniso_par_over_perp"],
    ]
    in_cols = [C_NAVY, C_AMBER, C_CRIMSON, C_PURPLE]
    ix = np.arange(4)
    ibars = ax_in.bar(ix, in_vals, width=0.58, color=in_cols, alpha=0.88, edgecolor="#1E293B", lw=0.55)
    ax_in.axhline(1.0, color=C_TEAL, ls="--", lw=0.9)
    ax_in.axhline(4.0 / 3.0, color=C_AMBER, ls=":", lw=0.9)
    for b, v in zip(ibars, in_vals):
        xc = b.get_x() + b.get_width() / 2.0
        if v < 0.85:
            ax_in.text(xc, v * 0.48, f"{v:.2f}", ha="center", va="center",
                       fontsize=5.9, color="white", fontweight="bold")
        else:
            ax_in.text(xc, v + 0.14, f"{v:.2f}", ha="center", va="bottom",
                       fontsize=5.9, color="#1E293B")
    ax_in.set_ylim(0.0, 3.80)
    ax_in.set_xticks(ix)
    ax_in.set_xticklabels(in_labels, fontsize=5.6)
    ax_in.tick_params(axis="y", labelsize=5.8)
    ax_in.set_title(r"$D_{\mathrm{ETH}}(111)/D_{\mathrm{ETH}}(1,-1,0)$", fontsize=6.5, pad=2.0)
    ax_in.spines["top"].set_visible(False)
    ax_in.spines["right"].set_visible(False)
    ax_in.set_facecolor("#FFFFFF")

    out = FIGS / "fig11_kubo_poisson_bridge_and_isotropy.pdf"
    fig.savefig(out, metadata={"CreationDate": None})
    plt.close(fig)
    print(f"Wrote {out} ({out.stat().st_size:,} bytes)")


def main():
    with open(RES / "conj3_round1_metrics.json") as f:
        metrics = json.load(f)
    with open(RES / "conj2_round1_metrics.json") as f:
        conj2_metrics = json.load(f)
    build_fig9(metrics)
    build_fig10(metrics)
    build_fig11(metrics, conj2_metrics)
    print("All 3 Part III (Conjecture 3) vector PDF figures generated cleanly.")


if __name__ == "__main__":
    main()
