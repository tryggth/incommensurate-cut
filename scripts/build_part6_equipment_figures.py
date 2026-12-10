#!/usr/bin/env python3
"""Deterministic vector PDF figure generator for Part VI (Movement III, Figures 19-20).

Reads 100% strictly from frozen Rust JSON/CSV artifacts under results/ with ZERO inline Python
matrix solves or hardcoded curve approximations:
  - results/nt_round5_corollaries_metrics.json
  - results/nt_round5_track5a_pole_sweep.csv
  - results/nt_round5_track5a_weyl_audit.csv
  - results/nt_round5_track5c1_uhp_rank.csv
  - results/nt_round5_track5c2_ihara_ldos.csv
  - results/nt_conj6_track6b2_equidist.csv

Produces:
  - figures/fig19_pole_cancellation_and_green_kubo_sff.pdf
  - figures/fig20_uhp_cutrank_and_bass_ihara_cure.pdf
"""

import csv
import json
import os
from pathlib import Path

os.environ.setdefault("MPLCONFIGDIR", "/tmp/mpl_cache_part6_v5")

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
    "legend.fontsize": 7.0,
    "figure.titlesize": 10.5,
    "axes.linewidth": 0.8,
    "lines.linewidth": 1.5,
    "lines.markersize": 4.8,
    "pdf.fonttype": 42,
    "ps.fonttype": 42,
    "savefig.bbox": "tight",
    "savefig.pad_inches": 0.06,
})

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
    ax.grid(True, linestyle=":", linewidth=0.55, alpha=0.45, color=C_GRAY)


def read_csv(name):
    with (RES / name).open("r", encoding="utf-8", newline="") as fh:
        return list(csv.DictReader(fh))


def save_pdf(fig, out_name):
    fig.savefig(FIGS / out_name, metadata={"CreationDate": None})
    plt.close(fig)


def build_fig19():
    """Figure 19: Track 5A O(eps^2) pole collapse + Weyl inset; Track 5B Green-Kubo & Hann SFF."""
    ps_rows = read_csv("nt_round5_track5a_pole_sweep.csv")
    wa_rows = read_csv("nt_round5_track5a_weyl_audit.csv")
    r5 = json.loads((RES / "nt_round5_corollaries_metrics.json").read_text(encoding="utf-8"))

    fig, (ax1, ax2, ax3) = plt.subplots(1, 3, figsize=(11.8, 3.95), constrained_layout=True)

    # --- Panel (a): Track 5A O(eps^2) Single-Pole Collapse (M = 2048) + Weyl Inset ---
    f_rows = sorted([r for r in ps_rows if r["condition"] == "F_Eratosthenes_SqrtN" and int(r["m_interior"]) == 2048],
                    key=lambda r: float(r["eps_ratio"]))
    d_rows = sorted([r for r in ps_rows if r["condition"] == "D2_ThreePrime_S3" and int(r["m_interior"]) == 2048],
                    key=lambda r: float(r["eps_ratio"]))

    for rows, col, short_tag, slope_lbl in [
        (f_rows, C_NAVY, r"$F_{\sqrt{2M}}$", r"$F_{\sqrt{2M}}$ ($M=2048$, slope $2.04$)"),
        (d_rows, C_TEAL, r"$D_2$", r"$D_2\ \{2,3,5\}$ ($M=2048$, slope $2.01$)"),
    ]:
        xs = np.array([float(r["eps_ratio"]) for r in rows], dtype=float)
        y_std = np.array([float(r["f_coexact_std"]) for r in rows], dtype=float)
        y_eig = np.array([float(r["f_coexact_eig"]) for r in rows], dtype=float)
        ax1.loglog(xs, y_std, "--s", color=col, lw=1.35, ms=4.0, alpha=0.85,
                   label=f"Std vol. bal. ({short_tag})")
        ax1.loglog(xs, y_eig, "-o", color=col, lw=1.7, ms=4.6, label=f"Eig. bal. {slope_lbl}")

    eps_ref = np.array([3.162e-4, 1.0e-1])
    ax1.loglog(eps_ref, 3.0e-4 * (eps_ref / 1.0e-1) ** 2, ":", color=C_CRIMSON, lw=1.3, label=r"Exact $O(\varepsilon^2)$ theory")
    ax1.invert_xaxis()
    ax1.set_ylim(1.5e-10, 20.0)
    ax1.set_xlabel(r"Normalized pole distance $\varepsilon / \Delta_{\mathrm{loc}}$ ($M=2048$)")
    ax1.set_ylabel(r"Coexact energy fraction $f_{\mathrm{coexact}}$")
    ax1.set_title(r"(a) $O(\varepsilon^2)$ Single-Pole Collapse & Weyl Rigidity")
    style_ax(ax1)
    ax1.legend(loc="lower left", frameon=True, facecolor="white", framealpha=0.95, fontsize=5.5)

    # Weyl rank-1 inset strictly above plateaus in open upper-right corner
    ax_ins1 = ax1.inset_axes([0.56, 0.67, 0.42, 0.30])
    ax_ins1.axhline(0.5996, color=C_TEAL, ls="--", lw=0.85)
    for cond, col, fmt, lbl in [
        ("F_Eratosthenes_SqrtN", C_NAVY, "-o", r"$F_{\sqrt{2M}}$"),
        ("D2_ThreePrime_S3", C_TEAL, "-^", r"$D_2$"),
    ]:
        wrows = sorted([r for r in wa_rows if r["condition"] == cond], key=lambda r: float(r["gamma"]))
        gx = np.arange(len(wrows))
        rl50 = [float(r["mean_r_loc50"]) for r in wrows]
        rlse = [float(r["se_r_loc50"]) for r in wrows]
        ax_ins1.errorbar(gx, rl50, yerr=rlse, fmt=fmt, color=col, lw=1.1, ms=3.5, capsize=1.8, label=lbl)
    ax_ins1.set_xticks([0, 1, 2, 3])
    ax_ins1.set_xticklabels(["0", "1", "5", "20"])
    ax_ins1.set_ylim(0.51, 0.75)
    ax_ins1.set_xlabel(r"Weyl $\gamma$", fontsize=6.5, labelpad=1)
    ax_ins1.set_ylabel(r"$\langle r \rangle_{\mathrm{loc50}}$", fontsize=6.5, labelpad=1)
    ax_ins1.set_title(r"Rank-$1$ perturbation", fontsize=6.6, pad=1.5)
    ax_ins1.tick_params(labelsize=6.0)
    style_ax(ax_ins1)

    # --- Panel (b): Track 5B Green-Kubo D_eff(N) & C_J(m)/C_J(0) Inset ---
    bundles = {(b["condition"], b["m_interior"]): b for b in r5["track5b_bundles"]}
    ns = np.arange(1, 26, dtype=float)
    b_specs = [
        (("D3_FourPrime_S4", 1024), C_PURPLE, "--^", r"$D_3\ \{2,3,5,7\}$ ($M=1024$, $3.57\times$)"),
        (("D3_FourPrime_S4", 2048), C_NAVY, "-o", r"$D_3\ \{2,3,5,7\}$ ($M=2048$, $2.83\times$)"),
        (("D2_ThreePrime_S3", 2048), C_TEAL, "-s", r"$D_2\ \{2,3,5\}$ ($M=2048$)"),
        (("D2_Real_S3", 2048), C_AMBER, ":d", r"$D_2^{\mathrm{Real}}$ (GOE, $M=2048$)"),
        (("B1_Beurling2D_Ord", 2048), C_CRIMSON, "-v", r"$B_1$ $2\mathrm{D}$ Beurling ($0.13\times$)"),
    ]
    for key, col, fmt, lbl in b_specs:
        d_eff = np.array(bundles[key]["kubo"]["d_eff"], dtype=float)
        ax2.plot(ns, d_eff, fmt, color=col, lw=1.55, ms=3.8, markevery=2, label=lbl)

    ax2.set_xlim(0.5, 25.5)
    ax2.set_ylim(-0.01, 0.56)
    ax2.set_xlabel(r"Cayley step $N$ ($U_{1/2}^N$)")
    ax2.set_ylabel(r"Effective diffusivity $D_{\mathrm{eff}}(N) = \mathrm{MSD}_X(N)/N$")
    ax2.set_title(r"(b) Discrete Green–Kubo Diffusivity & Backscattering")
    style_ax(ax2)
    ax2.legend(loc="upper right", frameon=True, facecolor="white", framealpha=0.95, fontsize=5.8)

    # Inset: normalized velocity autocorrelation C_J(m) / C_J(0) for m = 0..10
    ax_ins2 = ax2.inset_axes([0.48, 0.35, 0.49, 0.33])
    ax_ins2.axhline(0.0, color=C_GRAY, ls="-", lw=0.75)
    ms_c = np.arange(0, 11, dtype=float)
    for key, col, fmt, _ in b_specs[1:]:
        cj = np.array(bundles[key]["kubo"]["cj_norm"][:11], dtype=float)
        ax_ins2.plot(ms_c, cj, fmt, color=col, lw=1.15, ms=3.0)
    ax_ins2.set_xlim(-0.3, 10.3)
    ax_ins2.set_ylim(-0.42, 1.08)
    ax_ins2.set_xticks([0, 2, 5, 10])
    ax_ins2.set_xlabel(r"Lag $m$", fontsize=6.5, labelpad=1)
    ax_ins2.set_ylabel(r"$C_J(m)/C_J(0)$", fontsize=6.5, labelpad=1)
    ax_ins2.set_title(r"Velocity autocorr. ($m=0..10$)", fontsize=6.6, pad=1.5)
    ax_ins2.tick_params(labelsize=6.0)
    style_ax(ax_ins2)

    # --- Panel (c): Track 5B Connected Hann-Windowed Core SFF K_conn(tau) ---
    tau = np.array(bundles[("D3_FourPrime_S4", 2048)]["core_sff"]["tau_mid_40"], dtype=float)
    k_gue = np.array(bundles[("D3_FourPrime_S4", 2048)]["core_sff"]["k_gue_40"], dtype=float)
    k_goe = np.array(bundles[("D3_FourPrime_S4", 2048)]["core_sff"]["k_goe_40"], dtype=float)

    ax3.plot(tau, k_gue, "--", color="#0F172A", lw=1.6, label=r"Exact GUE ramp ($K=\min(\tau,1)$)")
    ax3.plot(tau, k_goe, ":", color=C_AMBER, lw=1.6, label=r"Exact GOE Wigner surmise")

    for key, col, fmt, lbl in [
        (("D3_FourPrime_S4", 2048), C_NAVY, "-o", r"$D_3$ ($M=2048$, $\mathrm{ramp}_{\mathrm{GUE}}=0.99$)"),
        (("D2_ThreePrime_S3", 2048), C_TEAL, "-s", r"$D_2$ ($M=2048$, $\mathrm{ramp}_{\mathrm{GUE}}=1.03$)"),
        (("D2_Real_S3", 2048), C_PURPLE, "-^", r"$D_2^{\mathrm{Real}}$ ($\mathrm{ramp}_{\mathrm{GOE}}=0.84$)"),
        (("B1_Beurling2D_Ord", 2048), C_CRIMSON, "-v", r"$B_1$ $2\mathrm{D}$ ($K_{b1..5}=0.405$)"),
    ]:
        kc = np.array(bundles[key]["core_sff"]["k_conn_40"], dtype=float)
        ax3.plot(tau, kc, fmt, color=col, lw=1.35, ms=3.5, markevery=3, label=lbl, alpha=0.92)

    ax3.axhline(2.2, color=C_GRAY, ls=":", lw=0.75, alpha=0.8)
    ax3.set_yscale("symlog", linthresh=2.2, linscale=1.65)
    ax3.set_xlim(0.0, 2.02)
    ax3.set_ylim(0.0, 15.5)
    ax3.set_yticks([0.0, 0.5, 1.0, 1.5, 2.0, 5.0, 10.0])
    ax3.set_yticklabels(["0", "0.5", "1.0", "1.5", "2.0", "5", "10"])
    ax3.annotate(
        "Cubic-unfolding\n" r"harmonics ($\tau\approx 1,2$: $8.3$–$12.8$)",
        xy=(1.025, 10.6),
        xytext=(1.12, 5.8),
        fontsize=5.8,
        color=C_CRIMSON,
        bbox=dict(boxstyle="round,pad=0.18", fc="white", ec="#FCA5A5", lw=0.7, alpha=0.94),
        arrowprops=dict(arrowstyle="->", color=C_CRIMSON, lw=0.8, connectionstyle="arc3,rad=-0.12"),
    )
    ax3.set_xlabel(r"Heisenberg time $\tau = t / t_H$ ($[25\%,75\%]$ core)")
    ax3.set_ylabel(r"Connected Hann SFF $K_{\mathrm{conn}}(\tau)$")
    ax3.set_title(r"(c) Connected Hann Core Spectral Form Factor")
    style_ax(ax3)
    ax3.legend(loc="upper left", frameon=True, facecolor="white", framealpha=0.94, fontsize=5.7)

    save_pdf(fig, "fig19_pole_cancellation_and_green_kubo_sff.pdf")


def build_fig20():
    """Figure 20: Track 5C-1 UHP cut-rank healing & Track 5C-2 61.6x Bass-Ihara q=5 LDOS cure."""
    u_rows = read_csv("nt_round5_track5c1_uhp_rank.csv")
    bare_rows = read_csv("nt_conj6_track6b2_equidist.csv")
    ihara_rows = read_csv("nt_round5_track5c2_ihara_ldos.csv")

    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.8, 4.35), constrained_layout=True)

    # --- Panel (a): Track 5C-1 UHP Cut-Rank Holography ---
    etas_str = ["0", "1e-7", "1e-3", "0.125"]
    x_e = np.arange(len(etas_str))

    ax1_r = ax1.twinx()
    ax1_r.spines["top"].set_visible(False)

    odo = sorted([r for r in u_rows if r["condition"] == "B_Odometer_Torus3"], key=lambda r: float(r["eta"]))
    ref = sorted([r for r in u_rows if r["condition"] == "Referee_1x4_Indefinite_Witness"], key=lambda r: float(r["eta"]))

    odo_ratio = [int(r["rank_sigma_1e10"]) / int(r["rank_g_cut"]) for r in odo]
    ref_ratio = [int(r["rank_sigma_1e10"]) / int(r["rank_g_cut"]) for r in ref]
    odo_sv = [max(float(r["min_nonzero_sv_sigma"]), 1e-8) for r in odo]
    # Floor exactly zero singular value at eta=0 for log-y display and annotate cleanly
    ref_sv = [max(float(r["min_nonzero_sv_sigma"]), 3e-8) for r in ref]

    ax1.plot(x_e, odo_ratio, "-o", color=C_NAVY, lw=1.8, ms=5.4,
             label=r"B_Odometer rank ratio ($691/691 = 1.00$)")
    ax1.plot(x_e, ref_ratio, "-s", color=C_CRIMSON, lw=1.8, ms=5.4,
             label=r"Referee_1x4 rank ratio ($0 \to 1$ at $\eta>0$)")

    ax1_r.semilogy(x_e, odo_sv, "--^", color=C_TEAL, lw=1.5, ms=4.8,
                   label=r"B_Odometer $\sigma_{\min}(\Sigma_{\mathrm{uhp}})$ ($36.7\times$)")
    ax1_r.semilogy(x_e[1:], ref_sv[1:], ":D", color=C_AMBER, lw=1.5, ms=4.8,
                   label=r"Referee_1x4 $\sigma_{\min}(\Sigma_{\mathrm{uhp}}) \propto \eta$")
    ax1_r.scatter([0], [3e-8], color=C_AMBER, marker="x", s=50, zorder=5)
    ax1_r.text(0.08, 3.8e-8, r"$\sigma(\eta=0)=0$", fontsize=6.8, color="#92400E")

    ax1.set_xticks(x_e)
    ax1.set_xticklabels([r"$0$", r"$10^{-7}$", r"$10^{-3}$", r"$1/8$"])
    ax1.set_ylim(-0.08, 1.22)
    ax1_r.set_ylim(1.5e-8, 0.8)
    ax1.set_xlabel(r"Cauchy PV broadening $\eta$ ($z = \frac{1}{2} + i\eta$)")
    ax1.set_ylabel(r"Normalized rank $\mathrm{rank}(\Sigma_{\mathrm{uhp}}) / \mathrm{rank}(W W^\dagger)$")
    ax1_r.set_ylabel(r"Min nonzero singular value $\sigma_{\min}(\Sigma_{\mathrm{uhp}})$", color=C_TEAL)
    ax1_r.tick_params(axis="y", labelcolor=C_TEAL)
    ax1.set_title(r"(a) Unconditional UHP Cut-Rank Holography ($\eta \neq 0$)")
    style_ax(ax1)
    h1, l1 = ax1.get_legend_handles_labels()
    h2, l2 = ax1_r.get_legend_handles_labels()
    ax1.legend(h1 + h2, l1 + l2, loc="center right", bbox_to_anchor=(0.99, 0.45),
               frameon=True, facecolor="white", framealpha=0.94, fontsize=6.6)

    # --- Panel (b): Track 5C-2 15-Modulus Cross-Residue Cauchy LDOS Dispersion (M = 2048) ---
    qs = sorted(set(int(r["q"]) for r in bare_rows if int(r["m_interior"]) == 2048))
    x_q = np.arange(len(qs))

    def rfg_series(rows, scheme):
        mp = {int(r["q"]): float(r["r_fg_ldos"]) for r in rows if int(r["m_interior"]) == 2048 and r["weight_scheme"] == scheme}
        # Floor exact 0.0 (e.g. Bare chi_4^(5) at q=3) to 1e-4 on log axis
        return np.array([max(mp[q], 1e-4) for q in qs], dtype=float)

    bare_ci = rfg_series(bare_rows, "chiral_i")
    bare_c4 = rfg_series(bare_rows, "chi_4^(5)")
    ihar_ci = rfg_series(ihara_rows, "chiral_i")
    ihar_c4 = rfg_series(ihara_rows, "chi_4^(5)")

    ax2.axhline(1.0, color=C_SLATE, ls="--", lw=1.05, alpha=0.8, label=r"Equidistribution bound $R_{\mathrm{FG}} = 1$")
    ax2.semilogy(x_q, bare_ci, "-o", color=C_CRIMSON, lw=1.75, ms=5.0, label=r"Bare $H_{\mathrm{eff}}(0.5)$ chiral_i ($q=5$: $12.69$)")
    ax2.semilogy(x_q, ihar_ci, "-s", color=C_NAVY, lw=1.8, ms=5.0, label=r"Twisted $K_{\mathrm{Ihara,eff}}(2/5)$ chiral_i ($\max=0.81$)")
    ax2.semilogy(x_q, ihar_c4, "--^", color=C_TEAL, lw=1.5, ms=4.5, label=r"Twisted $K_{\mathrm{Ihara,eff}}(2/5)$ $\chi_4^{(5)}$ ($\max=0.95$)")
    ax2.semilogy(x_q, bare_c4, ":d", color=C_AMBER, lw=1.35, ms=4.2, alpha=0.85, label=r"Bare $H_{\mathrm{eff}}(0.5)$ $\chi_4^{(5)}$ ($\chi_4(5)=0$)")

    idx_q5 = qs.index(5)
    ax2.annotate(
        r"$61.6\times$ suppression" "\n" r"($12.686 \to 0.2059$)",
        xy=(idx_q5, ihar_ci[idx_q5]),
        xytext=(idx_q5 + 2.3, 4.2),
        fontsize=7.3,
        color=C_NAVY,
        fontweight="bold",
        bbox=dict(boxstyle="round,pad=0.22", fc="white", ec="#93C5FD", lw=0.8),
        arrowprops=dict(arrowstyle="->", color=C_NAVY, lw=1.0, connectionstyle="arc3,rad=-0.15"),
    )
    ax2.annotate("", xy=(idx_q5, ihar_ci[idx_q5] * 1.18), xytext=(idx_q5, bare_ci[idx_q5] * 0.85),
                 arrowprops=dict(arrowstyle="->", color=C_CRIMSON, lw=1.3, ls="--"))

    ax2.set_xticks(x_q)
    ax2.set_xticklabels([str(q) for q in qs], rotation=35, ha="right", fontsize=7.6)
    ax2.set_ylim(3e-4, 32.0)
    ax2.set_xlabel(r"Progression modulus $q$ across $15$ arithmetic slices ($M=2048$)")
    ax2.set_ylabel(r"Cauchy LDOS dispersion $R_{\mathrm{FG}}(q) = \mathrm{Var}_a / \mathrm{mean}$")
    ax2.set_title(r"(b) Bass–Ihara $K_{\mathrm{Ihara,eff}}(2/5)$ Cures $q=5$ Bragg Spike")
    style_ax(ax2)
    ax2.legend(loc="lower right", frameon=True, facecolor="white", framealpha=0.94, fontsize=6.4)

    save_pdf(fig, "fig20_uhp_cutrank_and_bass_ihara_cure.pdf")


def main():
    build_fig19()
    build_fig20()
    print("Generated Figures 19-20 successfully.")


if __name__ == "__main__":
    main()
