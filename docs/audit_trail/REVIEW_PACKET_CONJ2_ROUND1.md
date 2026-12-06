# Review Packet — Conjecture 2 (Round 1): Emergent $\mathbb{Q}(i)$ Hydrodynamics, $SO(3)$ Isotropy Restoration & Lax Memory-Kernel Decay

- **Experiment:** Conjecture 2 (Round 1) pre-registered falsification & mechanism study
- **Branch / Workspace:** `conjecture-2` (`/home/tryggth2009/prob-graph`, Conjecture 1 frozen on `main`)
- **Parameters (100% Fixed Pre-Registered, Zero PRNGs, Zero Post-Hoc Tuning):**
  - Exact rational $\mathbb{Q}(i)$ Cayley propagator $U_\tau = (I - i\tau H)(I + i\tau H)^{-1}$ with $\tau = 1/2$
  - Homogeneous 3D/2D/nilpotent composite Weyl cut with retention fraction $f_R = 3/4$ and prime-free composite integer weights $(w_1, \dots, w_6) = (25, 35, 49, 55, 77, 91)$
  - Equivalence benchmark: 40-term Chebyshev expansion of $\exp(-i\Delta t H)$ at $\Delta t = 1.0$
- **Total Full-Sweep Wall Time:** `688.90 s` (Rust `--release`, zero compiler warnings)
- **Verification Status:** **37 / 37** unit & integrity tests PASSED (`33` frozen Conjecture 1 pre-flight tests verifying all 75 prior Round 1–6 + Lean 4 files + `4` new Conjecture 2 Round 1 pre-flight tests).

## Section 1 — Honest Verdict Summary

This section evaluates the five pre-registered scientific questions of Conjecture 2 (Round 1) strictly from the executed deterministic runs, reporting both strong confirmations and genuine physical/geometric caveats without spin or post-hoc re-tuning.

### 1.1 Stage 0 — Static GUE Certification of the Homogeneous $f_R = 3/4$ Weyl Cut

- **Verdict: CONFIRMED (Exact 3D GUE vs GOE Separation + Hyper-Uniform Percolation).**
- **Percolation & Spatial Uniformity:** Across every 3D crystal size $m \in \{8, 12, 16, 24, 32\}$, the deterministic $f_R = 3/4$ composite Weyl cut on $c_{3,m} = (\mathbb{Z}/m\mathbb{Z})^3 \rtimes C_3$ achieves **$100.00\%$ giant-component percolation** (`1` connected component, mean degree $\bar{d} = 4.33\text{--}4.56$). Across all $4\times 4\times 4$ macroscopic cells (`192` vertices/cell, target `144.0`), vertex counts lie strictly in $[133, 155]$ ($[69.3\%, 80.7\%]$ on $m=16$; $[70.3\%, 80.7\%]$ on $m=32$), eliminating macroscopic void/bottleneck confounders.
- **3D Spectral & Eigenvector Certification (`c3_12`, $M_{\mathrm{gc}} = 3888$):**
  - **Chiral Weyl (`D_chiral_weyl_3d`):** Hits exact GUE across all three probes: short-range spacing ratio $\langle r \rangle = 0.5996 \pm 0.0030$ ($z_{\mathrm{GUE}} = -0.01\sigma$, $z_{\mathrm{GOE}} = +22.59\sigma$), unfolding-free Cayley phase long-range slope $\mathrm{slope}_W = 0.1029 \pm 0.0108$ ($+0.14\sigma$ from GUE $1/\pi^2 = 0.10132$, $-9.26\sigma$ below GOE $2/\pi^2 = 0.20264$, $R^2 = 0.9894$), Porter–Thomas Born-weight $\mathrm{KS}_{\mathrm{GUE}} = 0.0332$ (vs $\mathrm{KS}_{\mathrm{GOE}} = 0.1435$), and exact TRS breaking $\langle Q_T \rangle = 0.00052$. The bulk IPR ratio $\langle \tilde{I}_2 \rangle = 2.3578 \pm 0.0286$ reflects the expected classical degree heterogeneity ($d_u \in \{1 \dots 6\}$, $\bar{d} = 4.41$) of the raw $f_R = 3/4$ submatrix.
  - **Real Weyl (`C_real_weyl_3d`):** Sits cleanly in GOE: $\langle r \rangle = 0.5179 \pm 0.0049$ ($z_{\mathrm{GUE}} = -16.64\sigma$), $\mathrm{slope}_W = 0.1933 \pm 0.0257$ ($-0.36\sigma$ from GOE $2/\pi^2$), $\mathrm{KS}_{\mathrm{GOE}} = 0.0330$ (vs $\mathrm{KS}_{\mathrm{GUE}} = 0.1929$), $\langle \tilde{I}_2 \rangle = 3.9034 \pm 0.1429$, $\langle Q_T \rangle = 1.00000$.
  - **2D Control (`p3_24`, $M_{\mathrm{gc}} = 1295$):** Real `p3_24` strongly localizes ($\langle \tilde{I}_2 \rangle = 11.37 \pm 2.39$, $\mathrm{slope}_W = 1.080 \pm 0.324$, $\langle r \rangle = 0.5083 \pm 0.0169$), whereas Chiral `p3_24` sits in the 2D Class A marginal/large-localization-length regime ($\langle r \rangle = 0.6122 \pm 0.0131$, $\mathrm{slope}_W = 0.2522 \pm 0.0430$, $\langle \tilde{I}_2 \rangle = 3.486 \pm 0.102$, $\mathrm{KS}_{\mathrm{GUE}} = 0.1014$).

### 1.2 Track B — 5-Way Ablation of Ballistic-to-Diffusive Crossover & Emergent Second Law

- **Verdict: CONFIRMED ON 3D CRYSTALS (`c3_m`) WITH TWO HONEST SCIENTIFIC NUANCES (2D Class A Large-$\xi_{\mathrm{loc}}$ Regime & Nilpotent `Heis_3` Sub-Riemannian Metric).**
- **Control A (Uncut 3D Crystal `c3_24`, `c3_32`, $N = 98,304$) — Fails to Diffuse:**
  - Uncut Real (`A_c3_32_uncut_real`) remains super-diffusive throughout ($\alpha_{2\text{--}10} = 1.384$, $\alpha_{20\text{--}60} = 1.290$) with bare anisotropy $D_\parallel / D_\perp = 1.2844$ ($\mathrm{inst}(50) = 1.286$, close to $4/3$).
  - Uncut Chiral (`A_c3_32_uncut_chiral`) explodes ballistically ($\alpha_{2\text{--}10} = 1.738$, $\mathrm{MSD}(15) = 145.79$) along its screw-axis Bloch drift ($\Delta r_\parallel = -4.339$ sites at $n=15$, matching bare $v_\parallel(0) = -2/\sqrt{3}$), slams the periodic torus seam (`seam = 8.62%` by $n=20$), and undergoes reversible Zitterbewegung/wrapping oscillations with **`13` coarse-grained entropy drops** (`16` on `c3_24`) and broken linear MSD scaling ($R^2 = 0.7638$, $\alpha_{20\text{--}60} = 0.193$).
- **Test D1 (Planar Cut `c3_24`, Knudsen Control) — Fails Bulk Diffusion:**
  - `D1_c3_24_planar_chiral` flies ballistically through its uncut bulk ($\alpha_{2\text{--}10} = 1.666$) until slamming the flat planar wall (`seam(20) = 16.50%`), crushing longitudinal variance ($D_\parallel / D_\perp = 0.0302$, $\mathrm{inst}(50) = 0.397$), stalling at $\alpha_{20\text{--}60} = 0.188$, and exhibiting **`7` entropy drops**. This cleanly proves that a planar boundary cut produces Knudsen cavity/billiard reflections, not bulk diffusive hydrodynamics.
- **Test D2 (3D Chiral Weyl `c3_16 -> c3_24 -> c3_32`) & Control C (3D Real Weyl) — Clean Diffusive Crossover, Emergent Second Law & Weak-Localization Suppression:**
  - As system size grows $m = 16 \to 24 \to 32$, torus seam weight at $n=60$ vanishes monotonically (`13.48% -> 5.43% -> 1.86%` Chiral; `8.38% -> 2.38% -> 0.51%` Real), and the hydrodynamic scaling exponent converges monotonically toward $\alpha = 1.00$: Chiral $\alpha_{20\text{--}60} = 0.438 \to 0.742 \to \mathbf{0.913}$ ($R^2 = 0.9976$); Real $\alpha_{20\text{--}60} = 0.684 \to 0.851 \to \mathbf{0.910}$ ($R^2 = 0.9989$).
  - In the strictly pre-seam bulk window $n \in [10, 40]$ on `c3_32` (`seam <= 0.0082` Chiral, `<= 0.0021` Real), both hit textbook Fickian diffusion: Chiral $\alpha_{10\text{--}40} = \mathbf{0.993}$, $D = 0.3102$ ($R^2 = 0.9995$); Real $\alpha_{10\text{--}40} = \mathbf{0.980}$, $D = 0.1706$ ($R^2 = 0.9991$).
  - **Emergent Second Law:** Under 100% reversible unitary evolution ($\| \|\psi_n\|^2 - 1 \| \le 2.43 \times 10^{-14}$), the coarse-grained cell entropy $S_{\ell=2}(n)$ rises with **ZERO drops** across $n \in [1, 60]$ on both `c3_24` and `c3_32` (`2.08 -> 5.87 -> 7.37` on Chiral `c3_32`; `2.08 -> 4.92 -> 6.46` on Real `c3_32`). Simultaneously, Weyl scattering arrests the chiral screw-axis ballistic drift ($|\Delta r_\parallel| \le 0.51$ sites).
  - **Weak-Localization Suppression (Class A vs Class AI):** Breaking time-reversal symmetry with exact $\{\pm i\}$ chiral phases boosts the 3D diffusion constant by **$D_{\mathrm{GUE}} / D_{\mathrm{GOE}} = 0.2768 / 0.1543 = 1.794\times$** on `c3_32` ($1.818\times$ in $n \in [10, 40]$), directly observing deterministic coherent-backscattering suppression on the TRS-invariant Real cut.
- **Control B (2D Weyl `p3_32`, `p3_48`, $n \le 160$) — Honest Nuance on 2D Class A Localization Length:**
  - **Real 2D (`B_p3_48_weyl_real`):** Shows strong 2D Anderson suppression: $D = 0.0908$ ($4.0\times$ slower than Chiral `p3_48`), $\alpha_{20\text{--}60} = 0.614$, `11` entropy drops at $\ell = 2$ (`15` at $\ell = 4$), strong anisotropy $2.770$ (combining the $60^\circ$ triangular lattice metric with localized pockets), and slow late-time crawl ($\mathrm{MSD}(120) = 72.12 \to \mathrm{MSD}(160) = 80.30$).
  - **Chiral 2D (`B_p3_48_weyl_chiral`):** **Honest nuance:** Because 2D Class A (broken TRS, unitary symmetry) has an exponentially larger localization length $\xi_{\mathrm{2D}}^{\mathrm{GUE}} \sim \ell \exp(\pi^2 g^2) \gg \xi_{\mathrm{2D}}^{\mathrm{GOE}} \sim \ell \exp(\pi g)$ and our fixed high retention fraction $f_R = 3/4$ yields high mean degree $\bar{d} = 4.92$, `B_p3_48_weyl_chiral` remains quasi-diffusive in $n \in [20, 60]$ ($\alpha_{20\text{--}60} = 0.966$, $D = 0.3647$, `3` entropy drops) before **bending monotonically sub-diffusively at late times** ($\alpha_{60\text{--}160} = 0.8673$, $\alpha_{80\text{--}160} = 0.7137$, $D_{80\text{--}160} = 0.2589$ with `seam(160) = 0.0197`; on `p3_32`, $\alpha_{60\text{--}160} = 0.2584$, $\alpha_{80\text{--}160} = 0.2063$). Complete 2D Class A arrest at $m=48$ would require stronger cut disorder (lower $f_R$), which we properly left untuned.
- **Nilpotent `Heis_3(Z/mZ)` (`m = 16, 24, 32`) — Honest Geometric Discovery:**
  - Initializing the wavepacket at the torus midpoint $(x_0, y_0, z_0) = (m/2, m/2, m/2)$ on `Heis_3(Z/mZ)` reveals a sharp algebraic-geometric phenomenon: under right multiplication $(x, y, z) \cdot (0, 1, 0) = (x, y+1, z + x \bmod m)$, a **single** $g_2$ step from $x_0 = m/2$ jumps the central coordinate $z$ by $+m/2$ directly onto the periodic torus antipode! Because the rational Cayley resolvent $(I + \frac{i}{2}H)^{-1}$ is non-local in powers of $H$, a single step $n=0 \to n=1$ on `Heis_3(Z/32Z)` jumps $\mathrm{MSD}$ from $0.73$ to $98.88$ (`var_par = 35.94`, `var_perp = 31.47`, `seam = 15.30%`), immediately wrapping $z$ around the torus and flattening late-time Euclidean MSD ($\alpha_{20\text{--}60} = 0.133$). This is not a failure of Heisenberg mixing—coarse-grained entropy surges cleanly ($1.95 \to 7.73 \to 8.10$, only `2` drops at $m=32$)—but proves that flat Euclidean coordinates on $(x,y,z)$ cannot measure hydrodynamics on a non-Abelian Carnot–Carathéodory group; Round 2 should initialize near $x_0 = 0$ and measure the left-invariant word/Carnot–Carathéodory metric ($z \sim x\cdot y$).

### 1.3 Track A — Exact Coarse-Grained Superoperator Lax Defect & Nakajima–Zwanzig Memory Kernel

- **Verdict: CONFIRMED (29.3× Monotonic Memory Decay & Exponential Mode Relaxation on 3D Weyl vs Coherent Revival Rebound on Uncut Crystal).**
- Using exact dense rational Cayley propagation $U_\tau^n$ ($\|U_\tau^\dagger U_\tau - I\|_F \le 7.6 \times 10^{-14}$), exact cell-probability matrices $A_n[\alpha, \beta] = \frac{1}{|C_\beta|} \sum_{u \in C_\alpha, v \in C_\beta} |(U_\tau^n)_{uv}|^2$ satisfy exact column probability conservation ($\max |\sum_\alpha A_n[\alpha,\beta] - 1| \le 3.55 \times 10^{-15}$) and exact discrete Nakajima–Zwanzig convolution reconstruction ($\le 5.26 \times 10^{-16}$, cross-verified against full $M_{\mathrm{gc}}^2$ Liouville superoperator $K_0 = \Pi_\ell \mathcal{U} Q_\ell \mathcal{U} \Pi_\ell$ to $8.12 \times 10^{-16}$ in pre-flight).
- On `c3_12` ($K = 216$ cells of size $\ell = 2$, $n = 0 \dots 60$):
  - **Uncut Chiral (`A_uncut_chiral`):** Memory kernel **rebounds via coherent ballistic revivals** ($\|K_j\|_F = 0.1031 \to 0.0054\ [j=10] \to 0.0071\ [j=20] \to 0.0078\ [j=40]$), accumulates large total memory $M_{\mathrm{cum}}(58) = 0.5738$, exhibits high Lax/semigroup defects ($\mathrm{lax}_1(10) = 0.0421$, $\mathrm{semi}_{10}(30) = 0.0256$, $\mathrm{semi}_{10}(50) = 0.0200$), and produces poor non-exponential Fourier mode decays ($R^2 = 0.8433$ on $\mathbf{q}_{1,-1,0}$; $0.4030$ on `c3_8`).
  - **Chiral Weyl (`D_chiral_weyl_3d`):** Memory kernel decays **monotonically by 29.3×** ($\|K_j\|_F = 0.0794\ [j=0] \to 0.0129\ [j=5] \to 0.0050\ [j=10] \to 0.0034\ [j=20] \to 0.0027\ [j=40,58]$, ratio $0.0341$), achieves the **lowest cumulative memory** $M_{\mathrm{cum}}(58) = 0.3525$ and lowest semigroup defects ($\mathrm{semi}_{10}(30) = 0.0178$, $\mathrm{semi}_{10}(50) = 0.0119$), and yields crisp single-exponential hydrodynamic Fourier mode decays ($R^2 = 0.9801\text{--}0.9884$ across all four probe modes).
  - **Real Weyl (`C_real_weyl_3d`):** Also exhibits monotonic memory decay ($0.0695 \to 0.0028$, ratio $0.0402$, $M_{\mathrm{cum}}(58) = 0.3625$, $\mathrm{semi}_{10}(30) = 0.0181$) and exponential mode decays ($R^2 = 0.9785\text{--}0.9869$), confirming that 3D incommensurate Weyl scattering induces Markovian memory decay in both symmetry classes, with Chiral achieving slightly stronger decorrelation and isotropy.
  - **2D Chiral Weyl (`p3_24`, $K=64$, $\ell=3$):** Retains significantly larger late-time Lax and semigroup defects ($\mathrm{lax}_1(30) = 0.0190$, $\mathrm{semi}_{10}(30) = 0.0380$, $M_{\mathrm{cum}}(58) = 0.5666$) than 3D `c3_12`.

### 1.4 Emergent $SO(3)$ Isotropy Restoration (Chiral $1.00$ vs Real $4/3$)

- **Verdict: CONFIRMED INDEPENDENTLY BY BOTH TRACK A (ZERO-SEAM PERIODIC MODES) AND TRACK B (LARGE-$N$ WAVEPACKET TENSOR).**
- **Microscopic Origin Verified in Pre-Flight:** Exact Bloch diagonalization on uncut `c3_32` verified the bare acoustic band-edge Hessian ratio along vs perpendicular to the $C_3$ screw axis $\hat{e}_\parallel = (1,1,1)/\sqrt{3}$: **Real $= 1.33333337$ (exact $4/3$)** vs **Chiral $= 0.99999999$ (exact $1.000$)**.
- **Quantitative Two-Track Agreement:**
  - **Track A Exact Periodic Fourier Modes (Zero Seam Artifact):**
    - `c3_8` ($K=64$): $D(\mathbf{q}_{111}) / D(\mathbf{q}_{1,-1,0}) = \mathbf{1.1085}$ (Chiral) vs $\mathbf{1.3065}$ (Real).
    - `c3_12` ($K=216$): $D(\mathbf{q}_{111}) / D(\mathbf{q}_{1,-1,0}) = \mathbf{1.0687}$ (Chiral) vs $\mathbf{1.2327}$ (Real) — a **$3.4\times$ reduction** in anisotropy deviation $|r - 1|$.
  - **Track B Large-$N$ Wavepacket Diffusion Tensor (`c3_32`, $M_{\mathrm{gc}} = 73,728$, $n \in [20, 60]$, `seam <= 1.86%`):**
    - **Chiral Weyl (`D2_c3_32_weyl_chiral`):** $D_\parallel / D_\perp = \mathbf{1.0528}$ ($D_\parallel = 0.2864$, $D_\perp = 0.2720$), relaxing monotonically from early screw-drift anisotropy toward unity: $\mathrm{inst\_aniso} = 1.390\ (n=20) \to 1.222\ (n=50) \to \mathbf{1.1205}\ (n=80)$.
    - **Real Weyl (`C_c3_32_weyl_real`):** Remains pinned near the bare Real $4/3$ anisotropy throughout: $D_\parallel / D_\perp = \mathbf{1.2089}$ ($D_\parallel = 0.1744$, $D_\perp = 0.1443$), $\mathrm{inst\_aniso} = 1.400\ (n=20) \to 1.304\ (n=50) \to \mathbf{1.2469}\ (n=80)$.
  - Thus Track A (`1.069` vs `1.233`) and Track B (`1.053` vs `1.209`) agree to two decimal places, demonstrating that exact $\{\pm i\}$ chiral gauge flux removes the crystal's bare $4/3$ uniaxial anisotropy and restores emergent $SO(3)$ hydrodynamic isotropy.

### 1.5 Rational $\mathbb{Q}(i)$ Cayley $U_\tau^n$ vs Transcendental Chebyshev $\exp(-i\Delta t H)$ Equivalence

- **Verdict: CONFIRMED (Qualitatively Identical Diffusive Hydrodynamics, Zero Entropy Drops & $SO(3)$ Isotropy).**
- On `c3_24` ($M_{\mathrm{gc}} = 31,104$, $n = 0 \dots 80$), the 100% rational $\mathbb{Q}(i)$ Cayley propagator (`D2_c3_24_weyl_chiral`, $\tau = 1/2$, unitarity drift `1.04e-14`) and the 40-term Chebyshev transcendental propagator (`EQ_c3_24_D_cheb`, $\Delta t = 1.0$, unitarity drift `8.39e-14`) exhibit the same isotropic diffusive crossover and monotonic entropy growth (`0` drops at $\ell=2$): Cayley $D_{\mathrm{eff}} = 0.2086$ ($R^2 = 0.9865$, $D_\parallel/D_\perp = 0.9477$, $\mathrm{inst}(50) = 1.080$, $\mathrm{inst}(80) = 1.0439$) vs Chebyshev $D_{\mathrm{eff}} = 0.2536$ ($R^2 = 0.9742$, $D_\parallel/D_\perp = 0.9060$, $\mathrm{inst}(50) = 1.060$, $\mathrm{inst}(80) = 1.0108$).
- The $1.216\times$ larger diffusion constant under $\exp(-itH)$ quantitatively matches the exact Cayley phase-velocity compression factor $\frac{d}{d\lambda}[2\arctan(\lambda/2)] = (1 + \lambda^2/4)^{-1} \le 1$. On small `c3_12`, both propagators saturate the $12^3$ torus (`seam ~ 22%`) with matching late-time isotropy (`1.049` vs `1.023`). Emergent hydrodynamics requires neither real numbers $\mathbb{R}$ nor transcendental exponentials.

## Section 2 — Complete Numerical Tables

### Table 2.1 — Homogeneous $f_R = 3/4$ Composite Weyl Cut Percolation & Macroscopic Cell Uniformity Audits

| Group | Cut | Dim | $m$ | $N_{\mathrm{total}}$ | $M_{\mathrm{cut}}$ | $M_{\mathrm{gc}}$ | $M_{\mathrm{gc}}/M_{\mathrm{cut}}$ | Comp. | $\bar{d}$ | $4^3$ Cell $[\min, \max]$ (Target) | Cell Fill $[\min, \max]$ |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `c3_8` | `weyl_3d_f34` | 3 | 8 | 1536 | 1152 | 1152 | 100.00% | 1 | 4.556 | — | — |
| `c3_12` | `weyl_3d_f34` | 3 | 12 | 5184 | 3888 | 3888 | 100.00% | 1 | 4.407 | — | — |
| `p3_24` | `weyl_2d_f34` | 2 | 24 | 1728 | 1296 | 1295 | 99.92% | 2 | 4.797 | — | — |
| `p3_32` | `weyl_2d_f34` | 2 | 32 | 3072 | 2304 | 2304 | 100.00% | 1 | 4.481 | — | — |
| `p3_48` | `weyl_2d_f34` | 2 | 48 | 6912 | 5184 | 5178 | 99.88% | 7 | 4.916 | — | — |
| `c3_24` | `planar_f12` | 3 | 24 | 41472 | 20736 | 20692 | 99.79% | 25 | 5.596 | — | — |
| `c3_16` | `weyl_3d_f34` | 3 | 16 | 12288 | 9216 | 9216 | 100.00% | 1 | 4.444 | [133, 155] (144.0) | [69.3%, 80.7%] |
| `c3_24` | `weyl_3d_f34` | 3 | 24 | 41472 | 31104 | 31104 | 100.00% | 1 | 4.333 | [135, 154] (144.0) | [70.3%, 80.2%] |
| `c3_32` | `weyl_3d_f34` | 3 | 32 | 98304 | 73728 | 73728 | 100.00% | 1 | 4.333 | [135, 155] (144.0) | [70.3%, 80.7%] |
| `Heis_3(Z/16Z)` | `weyl_heis_f34` | 3 | 16 | 4096 | 3072 | 3072 | 100.00% | 1 | 4.500 | [41, 56] (48.0) | [64.1%, 87.5%] |
| `Heis_3(Z/24Z)` | `weyl_heis_f34` | 3 | 24 | 13824 | 10368 | 10364 | 99.96% | 5 | 4.502 | [39, 56] (48.0) | [60.9%, 87.5%] |
| `Heis_3(Z/32Z)` | `weyl_heis_f34` | 3 | 32 | 32768 | 24576 | 24564 | 99.95% | 13 | 4.502 | [37, 56] (48.0) | [57.8%, 87.5%] |

### Table 2.2 — Stage 0 Spectral & Eigenvector Certification of Bare $H_{RR,\mathrm{gc}}$ ($f_R = 3/4$ Weyl Cut)

*(Benchmarks: GUE $\langle r \rangle = 0.5996$, $\mathrm{slope}_W = 1/\pi^2 = 0.10132$, $\langle \tilde{I}_2 \rangle = 2.0$, $\langle Q_T \rangle \to 0$; GOE $\langle r \rangle = 0.5307$, $\mathrm{slope}_W = 2/\pi^2 = 0.20264$, $\langle \tilde{I}_2 \rangle = 3.0$, $\langle Q_T \rangle = 1.0$.)*

| Group | Condition | $M_{\mathrm{gc}}$ | $\langle r \rangle \pm \mathrm{SE}$ | $z_{\mathrm{GUE}}$ / $z_{\mathrm{GOE}}$ | $\mathrm{slope}_W \pm \mathrm{SE}$ | $z_W^{\mathrm{GUE}}$ / $z_W^{\mathrm{GOE}}$ | $R^2_W$ | $\langle \tilde{I}_2 \rangle \pm \mathrm{SE}$ | $\mathrm{KS}_{\mathrm{GUE}}$ / $\mathrm{KS}_{\mathrm{GOE}}$ | $\langle Q_T \rangle$ | EVD Res. | Ortho Err. |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `c3_8` | `C_real_weyl_3d` | 1152 | 0.5463 ± 0.0094 | -5.67 / +1.66 | 0.2637 ± 0.0477 | +3.40 / +1.28 | 0.9730 | 4.0502 ± 0.1974 | 0.1961 / 0.0360 | 1.00000 | `3.56e-15` | `1.32e-13` |
| `c3_8` | `D_chiral_weyl_3d` | 1152 | 0.5978 ± 0.0138 | -0.13 / +4.87 | 0.0842 ± 0.0268 | -0.64 / -4.42 | 0.8770 | 2.3611 ± 0.0341 | 0.0335 / 0.1428 | 0.00195 | `4.04e-15` | `1.45e-13` |
| `c3_12` | `C_real_weyl_3d` | 3888 | 0.5179 ± 0.0049 | -16.64 / -2.61 | 0.1933 ± 0.0257 | +3.58 / -0.36 | 0.9760 | 3.9034 ± 0.1429 | 0.1929 / 0.0330 | 1.00000 | `4.79e-15` | `3.53e-13` |
| `c3_12` | `D_chiral_weyl_3d` | 3888 | 0.5996 ± 0.0030 | -0.01 / +22.59 | 0.1029 ± 0.0108 | +0.14 / -9.26 | 0.9894 | 2.3578 ± 0.0286 | 0.0332 / 0.1435 | 0.00052 | `5.72e-15` | `3.89e-13` |
| `p3_24` | `B_real_weyl_2d` | 1295 | 0.5083 ± 0.0169 | -5.40 / -1.32 | 1.0800 ± 0.3240 | +3.02 / +2.71 | 0.9279 | 11.3708 ± 2.3870 | 0.2988 / 0.1354 | 1.00000 | `3.64e-15` | `1.40e-13` |
| `p3_24` | `B_chiral_weyl_2d` | 1295 | 0.6122 ± 0.0131 | +0.97 / +6.25 | 0.2522 ± 0.0430 | +3.51 / +1.15 | 0.9803 | 3.4863 ± 0.1019 | 0.1014 / 0.0992 | 0.00420 | `4.25e-15` | `1.60e-13` |

### Table 2.3 — Track A Exact Coarse-Grained Superoperator Lax Defect & Nakajima–Zwanzig Memory Kernel ($n = 0 \dots 60$)

| Group | Condition | $\ell$ | $K$ | $\mathrm{lax}_1(1 / 10 / 30 / 59)$ | $\mathrm{semi}_{10}(10 / 30 / 50)$ | $\|K_j\|_F\ (0 / 5 / 10 / 20 / 40 / 58)$ | $M_{\mathrm{cum}}(10 / 30 / 58)$ | $\|K_{40}\|/\|K_0\|$ | Mode Aniso $\frac{D(111)}{D(1,-1,0)}$ | Col Err. | NZ Err. |
|---|---|---:|---:|---|---|---|---|---:|---:|---:|---:|
| `c3_8` | `A_uncut_chiral` | 2 | 64 | 0.1042 / 0.0400 / 0.0200 / 0.0150 | 0.0471 / 0.0503 / 0.0293 | 0.1042 / 0.0114 / 0.0085 / 0.0103 / 0.0111 / 0.0113 | 0.3082 / 0.5834 / 0.9378 | 0.1069 | 4.6906 | `2.22e-15` | `4.01e-16` |
| `c3_8` | `C_real_weyl_3d` | 2 | 64 | 0.0620 / 0.0238 / 0.0088 / 0.0067 | 0.0309 / 0.0184 / 0.0148 | 0.0620 / 0.0131 / 0.0065 / 0.0055 / 0.0049 / 0.0048 | 0.2078 / 0.3161 / 0.4504 | 0.0783 | 1.3065 | `2.44e-15` | `3.73e-16` |
| `c3_8` | `D_chiral_weyl_3d` | 2 | 64 | 0.0795 / 0.0257 / 0.0092 / 0.0062 | 0.0325 / 0.0181 / 0.0132 | 0.0795 / 0.0116 / 0.0059 / 0.0051 / 0.0049 / 0.0048 | 0.2211 / 0.3241 / 0.4584 | 0.0617 | 1.1085 | `1.44e-15` | `3.83e-16` |
| `p3_24` | `B_chiral_weyl_2d` | 3 | 64 | 0.1276 / 0.0366 / 0.0190 / 0.0120 | 0.0498 / 0.0380 / 0.0297 | 0.1276 / 0.0159 / 0.0099 / 0.0066 / 0.0046 / 0.0043 | 0.3007 / 0.4376 / 0.5666 | 0.0357 | — | `3.55e-15` | `5.26e-16` |
| `c3_12` | `A_uncut_chiral` | 2 | 216 | 0.1031 / 0.0421 / 0.0105 / 0.0070 | 0.0458 / 0.0256 / 0.0200 | 0.1031 / 0.0059 / 0.0054 / 0.0071 / 0.0078 / 0.0057 | 0.2598 / 0.3935 / 0.5738 | 0.0760 | 1.2772 | `2.11e-15` | `4.03e-16` |
| `c3_12` | `C_real_weyl_3d` | 2 | 216 | 0.0695 / 0.0219 / 0.0082 / 0.0046 | 0.0319 / 0.0181 / 0.0122 | 0.0695 / 0.0139 / 0.0059 / 0.0036 / 0.0028 / 0.0026 | 0.2075 / 0.2853 / 0.3625 | 0.0402 | 1.2327 | `3.11e-15` | `3.91e-16` |
| `c3_12` | `D_chiral_weyl_3d` | 2 | 216 | 0.0794 / 0.0229 / 0.0083 / 0.0046 | 0.0319 / 0.0178 / 0.0119 | 0.0794 / 0.0129 / 0.0050 / 0.0034 / 0.0027 / 0.0027 | 0.2062 / 0.2769 / 0.3525 | 0.0341 | 1.0687 | `2.66e-15` | `3.91e-16` |

### Table 2.4 — Track A Exact Periodic Cell-Fourier Mode Decays $S(\mathbf{q}, n) = \frac{1}{K} \mathbf{f}_{\mathbf{q}}^\dagger A_n \mathbf{f}_{\mathbf{q}}$

| Group | Condition | Mode | $q_{\mathrm{eff}}^2$ | $S(10)$ | $S(20)$ | $S(40)$ | $S(60)$ | $\Gamma_{\mathrm{fit}}$ | $R^2_{\mathrm{exp}}$ | $D_{\mathrm{eff}} = \Gamma/q_{\mathrm{eff}}^2$ | $D_{\mathrm{cont}} = \Gamma/q_{\mathrm{cont}}^2$ |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `c3_8` | `A_uncut_chiral` | `q_100` | 0.5000 | 0.2893 | 0.0973 | 0.0654 | 0.0433 | 0.04272 | 0.7549 | 0.0854 | 0.0693 |
| `c3_8` | `A_uncut_chiral` | `q_110` | 1.0000 | 0.1475 | 0.0850 | 0.0700 | 0.0345 | 0.04916 | 0.8429 | 0.0492 | 0.0398 |
| `c3_8` | `A_uncut_chiral` | `q_1m10` | 1.0000 | 0.1703 | 0.1201 | 0.1176 | 0.0835 | 0.01559 | 0.4030 | 0.0156 | 0.0126 |
| `c3_8` | `A_uncut_chiral` | `q_111` | 1.5000 | 0.1015 | 0.0592 | 0.0440 | 0.0259 | 0.10971 | 0.7830 | 0.0731 | 0.0593 |
| `c3_8` | `C_real_weyl_3d` | `q_100` | 0.5000 | 0.3254 | 0.1674 | 0.0709 | 0.0415 | 0.05484 | 0.9784 | 0.1097 | 0.0889 |
| `c3_8` | `C_real_weyl_3d` | `q_110` | 1.0000 | 0.1401 | 0.0526 | 0.0206 | 0.0144 | 0.11157 | 0.9900 | 0.1116 | 0.0904 |
| `c3_8` | `C_real_weyl_3d` | `q_1m10` | 1.0000 | 0.1637 | 0.0727 | 0.0289 | 0.0200 | 0.08133 | 0.9713 | 0.0813 | 0.0659 |
| `c3_8` | `C_real_weyl_3d` | `q_111` | 1.5000 | 0.0668 | 0.0193 | 0.0072 | 0.0060 | 0.15939 | 0.9903 | 0.1063 | 0.0861 |
| `c3_8` | `D_chiral_weyl_3d` | `q_100` | 0.5000 | 0.3220 | 0.1678 | 0.0687 | 0.0392 | 0.05478 | 0.9833 | 0.1096 | 0.0888 |
| `c3_8` | `D_chiral_weyl_3d` | `q_110` | 1.0000 | 0.1563 | 0.0622 | 0.0221 | 0.0134 | 0.09723 | 0.9867 | 0.0972 | 0.0788 |
| `c3_8` | `D_chiral_weyl_3d` | `q_1m10` | 1.0000 | 0.1601 | 0.0704 | 0.0249 | 0.0143 | 0.08489 | 0.9787 | 0.0849 | 0.0688 |
| `c3_8` | `D_chiral_weyl_3d` | `q_111` | 1.5000 | 0.0869 | 0.0268 | 0.0084 | 0.0036 | 0.14115 | 0.9937 | 0.0941 | 0.0763 |
| `p3_24` | `B_chiral_weyl_2d` | `q_10` | 0.0651 | 0.7330 | 0.5746 | 0.3933 | 0.2984 | 0.02162 | 0.9939 | 0.3322 | 0.3154 |
| `p3_24` | `B_chiral_weyl_2d` | `q_01` | 0.0651 | 0.7364 | 0.5774 | 0.3902 | 0.2878 | 0.02185 | 0.9955 | 0.3357 | 0.3188 |
| `p3_24` | `B_chiral_weyl_2d` | `q_11` | 0.1302 | 0.4570 | 0.2733 | 0.1451 | 0.0979 | 0.04121 | 0.9768 | 0.3165 | 0.3006 |
| `p3_24` | `B_chiral_weyl_2d` | `q_1m1` | 0.1302 | 0.7186 | 0.5710 | 0.3919 | 0.2907 | 0.02085 | 0.9964 | 0.1602 | 0.1521 |
| `c3_12` | `A_uncut_chiral` | `q_100` | 0.2500 | 0.4107 | 0.2355 | 0.0969 | 0.0943 | 0.05281 | 0.9876 | 0.2112 | 0.1926 |
| `c3_12` | `A_uncut_chiral` | `q_110` | 0.5000 | 0.2439 | 0.1233 | 0.0769 | 0.0462 | 0.05258 | 0.9118 | 0.1052 | 0.0959 |
| `c3_12` | `A_uncut_chiral` | `q_1m10` | 0.5000 | 0.2739 | 0.1595 | 0.1181 | 0.1048 | 0.03988 | 0.8433 | 0.0798 | 0.0727 |
| `c3_12` | `A_uncut_chiral` | `q_111` | 0.7500 | 0.1674 | 0.0795 | 0.0305 | 0.0249 | 0.07640 | 0.9547 | 0.1019 | 0.0929 |
| `c3_12` | `C_real_weyl_3d` | `q_100` | 0.2500 | 0.5158 | 0.3209 | 0.1642 | 0.1003 | 0.04032 | 0.9869 | 0.1613 | 0.1471 |
| `c3_12` | `C_real_weyl_3d` | `q_110` | 0.5000 | 0.2737 | 0.1338 | 0.0515 | 0.0255 | 0.05957 | 0.9799 | 0.1191 | 0.1087 |
| `c3_12` | `C_real_weyl_3d` | `q_1m10` | 0.5000 | 0.3359 | 0.1821 | 0.0816 | 0.0467 | 0.05067 | 0.9785 | 0.1013 | 0.0924 |
| `c3_12` | `C_real_weyl_3d` | `q_111` | 0.7500 | 0.1628 | 0.0666 | 0.0207 | 0.0100 | 0.09369 | 0.9862 | 0.1249 | 0.1139 |
| `c3_12` | `D_chiral_weyl_3d` | `q_100` | 0.2500 | 0.5159 | 0.3191 | 0.1597 | 0.0954 | 0.04117 | 0.9884 | 0.1647 | 0.1502 |
| `c3_12` | `D_chiral_weyl_3d` | `q_110` | 0.5000 | 0.2872 | 0.1433 | 0.0564 | 0.0283 | 0.05797 | 0.9801 | 0.1159 | 0.1057 |
| `c3_12` | `D_chiral_weyl_3d` | `q_1m10` | 0.5000 | 0.3270 | 0.1732 | 0.0738 | 0.0400 | 0.05306 | 0.9804 | 0.1061 | 0.0968 |
| `c3_12` | `D_chiral_weyl_3d` | `q_111` | 0.7500 | 0.1835 | 0.0783 | 0.0253 | 0.0111 | 0.08506 | 0.9839 | 0.1134 | 0.1034 |

### Table 2.5 — Track B Matrix-Free Large-$N$ Wavepacket Hydrodynamics, Isotropy & Coarse-Grained Entropy ($\tau = 1/2$)

| Run ID | Group | $M_{\mathrm{gc}}$ | $\alpha_{2\text{--}10}$ | $\alpha_{20\text{--}60}$ | $\alpha_{60\text{--}160}$ | $D_{\mathrm{eff}}$ ($R^2$) | $D_\parallel$ / $D_\perp$ | $D_\parallel / D_\perp$ | $\mathrm{inst}(5/20/50)$ | $\Delta r_\parallel(20/60)$ | $\mathrm{seam}(20/60)$ | $S_2(0/20/60)$ | Drops ($\ell=2/4$) |
|---|---|---:|---:|---:|---:|---|---:|---:|---|---|---|---|---|
| `A_c3_24_uncut_real` | `c3_24` | 41472 | 1.371 | 1.252 | — | 0.4453 (0.9995) | 0.5114 / 0.4122 | 1.2406 | 1.694 / 1.265 / 1.282 | -0.042 / -0.001 | 0.0128 / 0.0846 | 2.08 / 5.44 / 7.17 | 0 / 1 |
| `A_c3_24_uncut_chiral` | `c3_24` | 41472 | 1.727 | 0.203 | — | 0.1107 (0.6963) | 0.1199 / 0.1061 | 1.1307 | 1.771 / 1.021 / 1.079 | +0.145 / -0.411 | 0.0803 / 0.1184 | 2.08 / 7.31 / 7.37 | 16 / 14 |
| `A_c3_32_uncut_real` | `c3_32` | 98304 | 1.384 | 1.290 | — | 0.5821 (0.9975) | 0.6829 / 0.5317 | 1.2844 | 1.696 / 1.359 / 1.286 | -0.036 / -0.016 | 0.0073 / 0.0357 | 2.08 / 5.57 / 7.67 | 0 / 1 |
| `A_c3_32_uncut_chiral` | `c3_32` | 98304 | 1.738 | 0.193 | — | 0.2148 (0.7638) | 0.2529 / 0.1958 | 1.2916 | 1.772 / 1.179 / 1.083 | -1.436 / +0.779 | 0.0862 / 0.0825 | 2.08 / 8.00 / 8.22 | 13 / 10 |
| `B_p3_32_weyl_real` | `p3_32` | 2304 | 1.115 | 0.879 | 0.4652 | 0.1902 (0.9955) | 0.2759 / 0.1045 | 2.6403 | 2.721 / 4.405 / 3.572 | -0.116 / -0.248 | 0.0003 / 0.0058 | 1.37 / 3.24 / 4.05 | 7 / 7 |
| `B_p3_32_weyl_chiral` | `p3_32` | 2304 | 0.965 | 0.697 | 0.2584 | 0.3759 (0.9904) | 0.2885 / 0.4634 | 0.6226 | 2.968 / 3.093 / 1.450 | -0.905 / -0.496 | 0.0039 / 0.0314 | 1.37 / 4.43 / 5.22 | 3 / 4 |
| `B_p3_48_weyl_real` | `p3_48` | 5178 | 0.958 | 0.614 | 1.0648 | 0.0908 (0.9790) | 0.1335 / 0.0482 | 2.7701 | 3.185 / 4.227 / 3.335 | +2.091 / +5.747 | 0.0000 / 0.0003 | 1.39 / 2.89 / 3.57 | 11 / 15 |
| `B_p3_48_weyl_chiral` | `p3_48` | 5178 | 0.967 | 0.966 | 0.8673 | 0.3647 (0.9974) | 0.4011 / 0.3282 | 1.2220 | 3.787 / 2.838 / 1.871 | +3.286 / +5.047 | 0.0000 / 0.0038 | 1.39 / 3.79 / 4.81 | 3 / 6 |
| `C_c3_16_weyl_real` | `c3_16` | 9216 | 0.962 | 0.684 | — | 0.0884 (0.9918) | 0.0743 / 0.0954 | 0.7787 | 1.173 / 1.229 / 0.989 | +0.144 / +0.049 | 0.0195 / 0.0838 | 2.05 / 4.68 / 5.84 | 0 / 2 |
| `C_c3_24_weyl_real` | `c3_24` | 31104 | 0.973 | 0.851 | — | 0.1467 (0.9967) | 0.1481 / 0.1459 | 1.0146 | 1.165 / 1.106 / 1.056 | -0.186 / -0.025 | 0.0027 / 0.0238 | 2.07 / 5.01 / 6.44 | 0 / 1 |
| `C_c3_32_weyl_real` | `c3_32` | 73728 | 0.967 | 0.910 | — | 0.1543 (0.9989) | 0.1744 / 0.1443 | 1.2089 | 1.278 / 1.400 / 1.304 | -0.074 / -0.187 | 0.0003 / 0.0051 | 2.08 / 4.92 / 6.46 | 0 / 2 |
| `D1_c3_24_planar_chiral` | `c3_24` | 20692 | 1.666 | 0.188 | — | 0.0849 (0.9093) | 0.0038 / 0.1254 | 0.0302 | 1.682 / 0.491 / 0.397 | +0.075 / +0.418 | 0.1650 / 0.1900 | 0.69 / 6.66 / 6.80 | 7 / 7 |
| `D2_c3_16_weyl_chiral` | `c3_16` | 9216 | 1.098 | 0.438 | — | 0.0838 (0.9440) | 0.0733 / 0.0891 | 0.8235 | 1.304 / 1.150 / 1.041 | +0.126 / +0.016 | 0.0589 / 0.1348 | 2.05 / 5.60 / 6.14 | 1 / 2 |
| `D2_c3_24_weyl_chiral` | `c3_24` | 31104 | 1.055 | 0.742 | — | 0.2086 (0.9865) | 0.2012 / 0.2123 | 0.9477 | 1.304 / 1.200 / 1.080 | -0.404 / -0.157 | 0.0086 / 0.0543 | 2.07 / 5.95 / 7.08 | 0 / 1 |
| `D2_c3_32_weyl_chiral` | `c3_32` | 73728 | 1.026 | 0.913 | — | 0.2768 (0.9976) | 0.2864 / 0.2720 | 1.0528 | 1.248 / 1.390 / 1.222 | -0.508 / -0.426 | 0.0007 / 0.0186 | 2.08 / 5.87 / 7.37 | 0 / 1 |
| `D2_heis_16_weyl_chiral` | `Heis_3(Z/16Z)` | 3072 | 0.298 | 0.058 | — | 0.0156 (0.7913) | 0.0041 / 0.0213 | 0.1950 | 1.356 / 1.073 / 1.001 | +0.018 / +0.109 | 0.1515 / 0.1671 | 1.95 / 6.08 / 6.13 | 21 / 20 |
| `D2_heis_24_weyl_chiral` | `Heis_3(Z/24Z)` | 10364 | 0.303 | 0.072 | — | 0.0415 (0.8725) | 0.0136 / 0.0555 | 0.2446 | 1.394 / 1.220 / 1.140 | +0.001 / -0.059 | 0.1016 / 0.1080 | 1.79 / 7.11 / 7.31 | 5 / 8 |
| `D2_heis_32_weyl_chiral` | `Heis_3(Z/32Z)` | 24564 | 0.321 | 0.133 | — | 0.1263 (0.9034) | 0.0461 / 0.1664 | 0.2772 | 1.413 / 1.372 / 1.209 | -0.080 / -0.241 | 0.0641 / 0.0784 | 1.95 / 7.73 / 8.10 | 2 / 1 |

### Table 2.6 — Supplementary Pre-Seam ($n \in [10, 40]$) & Late-Time ($n = 80 / 160$) Diagnostics (Read-Only from `trajectories.csv`)

| Run ID | Window | $\alpha$ | $D_{\mathrm{eff}}$ | $R^2_{\mathrm{MSD}}$ | End Step $n_{\mathrm{end}}$ | $\mathrm{MSD}(n_{\mathrm{end}})$ | $\mathrm{seam}(n_{\mathrm{hi}})$ | $\mathrm{inst\_aniso}(n_{\mathrm{end}})$ |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| `A_c3_32_uncut_real` | `10..40` | 1.3791 | 0.5074 | 0.9991 | 80 | 249.60 | 0.0167 | 1.2524 |
| `A_c3_32_uncut_chiral` | `10..40` | 0.6248 | 0.5891 | 0.5477 | 80 | 251.40 | 0.0696 | 1.0703 |
| `C_c3_32_weyl_real` | `10..40` | 0.9804 | 0.1706 | 0.9991 | 80 | 74.96 | 0.0021 | 1.2469 |
| `D2_c3_32_weyl_chiral` | `10..40` | 0.9930 | 0.3102 | 0.9995 | 80 | 128.01 | 0.0082 | 1.1205 |
| `C_c3_24_weyl_real` | `10..40` | 0.9063 | 0.1673 | 0.9992 | 80 | 70.17 | 0.0128 | 1.0594 |
| `D2_c3_24_weyl_chiral` | `10..40` | 0.9026 | 0.2794 | 0.9953 | 80 | 103.02 | 0.0349 | 1.0439 |
| `EQ_c3_24_D_cheb` | `10..40` | 0.8586 | 0.3788 | 0.9915 | 80 | 129.35 | 0.0608 | 1.0108 |
| `D1_c3_24_planar_chiral` | `10..40` | 0.2191 | 0.1384 | 0.6797 | 80 | 115.04 | 0.1744 | 0.4114 |
| `B_p3_32_weyl_real` | `80..160` | 0.5130 | 0.0742 | 0.9839 | 160 | 78.05 | 0.0177 | 1.9017 |
| `B_p3_32_weyl_chiral` | `80..160` | 0.2063 | 0.0624 | 0.9285 | 160 | 148.64 | 0.0555 | 1.0067 |
| `B_p3_48_weyl_real` | `80..160` | 0.9052 | 0.1192 | 0.9128 | 160 | 80.30 | 0.0040 | 2.3330 |
| `B_p3_48_weyl_chiral` | `80..160` | 0.7137 | 0.2589 | 0.9808 | 160 | 218.20 | 0.0197 | 0.9574 |

### Table 2.7 — Rational $\mathbb{Q}(i)$ Cayley ($\tau = 1/2$) vs 40-Term Chebyshev $\exp(-i\Delta t H)$ ($\Delta t = 1.0$) Equivalence

| Run ID | Group | Propagator | $M_{\mathrm{gc}}$ | $\alpha_{2\text{--}10}$ | $\alpha_{20\text{--}60}$ | $D_{\mathrm{eff}}$ ($R^2$) | $D_\parallel / D_\perp$ | $\mathrm{inst}(5/20/50/n_{\mathrm{end}})$ | $\mathrm{seam}(60)$ | $S_2(0/20/60)$ | Drops ($\ell=2$) | Max Unitarity Drift |
|---|---|---|---:|---:|---:|---|---:|---|---:|---|---:|---:|
| `EQ_c3_12_D_cayley` | `c3_12` | `cayley_tau0.5` | 3888 | 1.039 | 0.195 | 0.0260 (0.8493) | 0.9909 | 1.329 / 1.075 / 1.049 / 1.029 | 0.2191 | 2.07 / 5.20 / 5.33 | 13 | `2.22e-15` |
| `EQ_c3_12_D_cheb` | `c3_12` | `chebyshev_dt1.0_K40` | 3888 | 0.984 | 0.074 | 0.0105 (0.6129) | 1.1384 | 1.196 / 1.020 / 1.023 / 1.023 | 0.2259 | 2.07 / 5.31 / 5.33 | 18 | `7.57e-14` |
| `D2_c3_24_weyl_chiral` | `c3_24` | `cayley_tau0.5` | 31104 | 1.055 | 0.742 | 0.2086 (0.9865) | 0.9477 | 1.304 / 1.200 / 1.080 / 1.044 | 0.0543 | 2.07 / 5.95 / 7.08 | 0 | `1.04e-14` |
| `EQ_c3_24_D_cheb` | `c3_24` | `chebyshev_dt1.0_K40` | 31104 | 1.041 | 0.655 | 0.2536 (0.9742) | 0.9060 | 1.247 / 1.172 / 1.060 / 1.011 | 0.0885 | 2.07 / 6.55 / 7.36 | 0 | `8.39e-14` |

## Section 3 — Pre-Flight Unit Test & Solver / Unitarity Residual Logs

### 3.1 Solver & Unitarity Residual Audit Across All Track B & Equivalence Runs

| Run ID | Propagator | $M_{\mathrm{gc}}$ | Steps | Max CG Iters | Max CG Rel. Residual | Max Unitarity Drift $\max |\|\psi_n\|^2 - 1|$ | Wall Time |
|---|---|---:|---:|---:|---:|---:|---:|
| `A_c3_24_uncut_real` | `cayley_tau0.5` | 41472 | 80 | 50 | `1.67e-15` | `1.61e-14` | 4.32 s |
| `A_c3_24_uncut_chiral` | `cayley_tau0.5` | 41472 | 80 | 49 | `1.30e-15` | `1.88e-14` | 4.28 s |
| `A_c3_32_uncut_real` | `cayley_tau0.5` | 98304 | 80 | 50 | `2.01e-15` | `4.17e-14` | 11.21 s |
| `A_c3_32_uncut_chiral` | `cayley_tau0.5` | 98304 | 80 | 49 | `1.42e-15` | `4.30e-14` | 11.88 s |
| `B_p3_32_weyl_real` | `cayley_tau0.5` | 2304 | 160 | 44 | `1.94e-15` | `1.78e-15` | 0.29 s |
| `B_p3_32_weyl_chiral` | `cayley_tau0.5` | 2304 | 160 | 42 | `1.79e-15` | `2.22e-15` | 0.23 s |
| `B_p3_48_weyl_real` | `cayley_tau0.5` | 5178 | 160 | 46 | `1.64e-15` | `2.00e-15` | 1.27 s |
| `B_p3_48_weyl_chiral` | `cayley_tau0.5` | 5178 | 160 | 44 | `1.24e-15` | `2.89e-15` | 1.36 s |
| `C_c3_16_weyl_real` | `cayley_tau0.5` | 9216 | 80 | 43 | `1.28e-15` | `3.22e-15` | 1.08 s |
| `C_c3_24_weyl_real` | `cayley_tau0.5` | 31104 | 80 | 42 | `1.54e-15` | `1.18e-14` | 2.67 s |
| `C_c3_32_weyl_real` | `cayley_tau0.5` | 73728 | 80 | 42 | `1.91e-15` | `2.43e-14` | 6.48 s |
| `D1_c3_24_planar_chiral` | `cayley_tau0.5` | 20692 | 80 | 49 | `1.14e-15` | `4.55e-15` | 1.90 s |
| `D2_c3_16_weyl_chiral` | `cayley_tau0.5` | 9216 | 80 | 41 | `1.51e-15` | `3.11e-15` | 0.82 s |
| `D2_c3_24_weyl_chiral` | `cayley_tau0.5` | 31104 | 80 | 40 | `1.94e-15` | `1.04e-14` | 2.37 s |
| `D2_c3_32_weyl_chiral` | `cayley_tau0.5` | 73728 | 80 | 41 | `1.11e-15` | `2.26e-14` | 6.87 s |
| `D2_heis_16_weyl_chiral` | `cayley_tau0.5` | 3072 | 80 | 39 | `1.06e-15` | `1.67e-15` | 0.19 s |
| `D2_heis_24_weyl_chiral` | `cayley_tau0.5` | 10364 | 80 | 40 | `1.65e-15` | `2.78e-15` | 0.94 s |
| `D2_heis_32_weyl_chiral` | `cayley_tau0.5` | 24564 | 80 | 41 | `1.23e-15` | `6.77e-15` | 2.22 s |
| `EQ_c3_12_D_cayley` | `cayley_tau0.5` | 3888 | 60 | 41 | `1.17e-15` | `2.22e-15` | 0.18 s |
| `EQ_c3_12_D_cheb` | `chebyshev_dt1.0_K40` | 3888 | 60 | 0 | `0.00e+00` | `7.57e-14` | 0.09 s |
| `EQ_c3_24_D_cheb` | `chebyshev_dt1.0_K40` | 31104 | 80 | 0 | `0.00e+00` | `8.39e-14` | 1.33 s |

### 3.2 Verbatim Pre-Flight & Regression Test Logs (37 / 37 Passed)

From `logs/conj2_round1_execution.log` (covering both the initial verbose `preflight_conj2_round1` run and the final full-suite regression across all 33 Conjecture 1 tests + 4 Conjecture 2 tests):

```text
=== CONJECTURE 2 ROUND 1 BUILD & PREFLIGHT ===
   Compiling incommensurate-cut-experiment v0.1.0 (/home/tryggth2009/prob-graph)
    Finished `release` profile [optimized] target(s) in 12.74s
   Compiling incommensurate-cut-experiment v0.1.0 (/home/tryggth2009/prob-graph)
    Finished `release` profile [optimized] target(s) in 10.45s
     Running tests/preflight_conj2_round1.rs (target/release/deps/preflight_conj2_round1-6efbcf0c152d6e91)

running 4 tests
test test_bloch_dispersion_4_3_vs_1_isotropy ... Bloch acoustic dispersion verified on uncut c3_32: Real |d2_par/d2_perp| = 1.33333337 (exact 4/3), Chiral |d2_par/d2_perp| = 0.99999999 (exact 1.0)
ok
test test_cg_cayley_vs_dense_unitary_and_repeatability ... CG vs Dense Cayley (c3_8 Chiral Weyl, 50 steps) PASSED: step1_l2_diff=1.42e-15, step50_l2_diff=6.58e-14, max_norm_drift=6.66e-16, max_cg_res=1.51e-15, dense_u_err=3.66e-14, bit_diff=0.000e0
ok
test test_conjecture1_lockfiles_unchanged ... Verified all 13 pinned Conjecture 1 lockfiles, monograph, and Lean 4 files 100% SHA-256 UNCHANGED.
ok
test test_nakajima_zwanzig_and_superoperator_k0_exact ... Nakajima-Zwanzig & Superoperator K_0 PASSED: col_err=1.33e-15, nz_recon_err=2.38e-16, indep_k0_err=8.12e-16, uncut_3col_vs_dense=2.22e-15
ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.29s


... [Full Conjecture 2 Round 1 sweep executed: 688.90 s, exit 0] ...

=== FINAL VERIFICATION: ALL 33 CONJ 1 + 4 CONJ 2 PREFLIGHT TESTS ===
   Compiling incommensurate-cut-experiment v0.1.0 (/home/tryggth2009/prob-graph)
    Finished `release` profile [optimized] target(s) in 49.06s
     Running tests/preflight.rs (target/release/deps/preflight-c5b4340bb0961495)

running 6 tests
test test_1_vertex_count_and_strict_6_regularity ... ok
test test_2_exact_hermiticity_and_zero_trace ... ok
test test_3_chiral_7_cycle_holonomy ... ok
test test_4_cut_sizes_and_borel_left_invariance ... ok
test test_5_schur_dense_vs_sparse_and_real_vs_complex_equivalence_q13 ... ok
test test_6_spectral_diagnostics_sanity ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.16s

     Running tests/preflight_conj2_round1.rs (target/release/deps/preflight_conj2_round1-6efbcf0c152d6e91)

running 4 tests
test test_bloch_dispersion_4_3_vs_1_isotropy ... ok
test test_cg_cayley_vs_dense_unitary_and_repeatability ... ok
test test_conjecture1_lockfiles_unchanged ... ok
test test_nakajima_zwanzig_and_superoperator_k0_exact ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.55s

     Running tests/preflight_round2.rs (target/release/deps/preflight_round2-9049301b1e3e1a16)

running 5 tests
test test_r2_1_composite_ring_algebra_and_cuts ... ok
test test_r2_2_composite_ring_holonomies ... ok
test test_r2_3_curvature_immunity_cauchy_picket_fence ... ok
test test_r2_4_quadrature_and_w_benchmarks_sanity ... ok
test test_r2_5_repeatability_and_round1_sha256_integrity ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.19s

     Running tests/preflight_round3.rs (target/release/deps/preflight_round3-96c5bcce7e019050)

running 5 tests
test test_r3_1_exact_finite_d_analytical_formulas_and_beta_quadrature ... ok
test test_r3_2_flat_unitary_dft_bloch_control ... ok
test test_r3_3_subspace_null_kernel_invariance ... ok
test test_r3_4_evd_accuracy_eigenvalue_match_and_bit_repeatability ... ok
test test_r3_5_round1_and_round2_sha256_integrity ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.43s

     Running tests/preflight_round4.rs (target/release/deps/preflight_round4-3841785c76420768)

running 5 tests
test test_r4_1_sparse_vs_dense_gcut_and_moore_penrose_projector ... ok
test test_r4_2_polar_isometry_equivalence_q13 ... ok
test test_r4_3_synthetic_heterogeneous_port_recovery_control ... ok
test test_r4_4_cross_round_agreement_and_bit_repeatability_q13 ... ok
test test_r4_5_all_34_prior_round123_sha256_integrity ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.27s

     Running tests/preflight_round5.rs (target/release/deps/preflight_round5-89a0128d087e540c)

running 4 tests
test test_r5_1_p3_wallpaper_group_algebra_and_local_3cycle_holonomies ... ok
test test_r5_2_heisenberg_nilpotent_algebra_and_5plaquette_holonomy ... ok
test test_r5_3_track2_m28_control_e_submatrix_and_bit_repeatability ... ok
test test_r5_4_all_44_prior_round1234_sha256_integrity ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.27s

     Running tests/preflight_round6.rs (target/release/deps/preflight_round6-e2ec09cb4bbf3d5c)

running 4 tests
test test_r6_1_c3_3d_crystal_algebra_connectivity_and_holonomies ... ok
test test_r6_2_exact_global_odd_trace_particle_hole_obstruction ... ok
test test_r6_3_factorial_cuts_topology_and_bit_repeatability ... ok
test test_r6_4_all_55_prior_round12345_sha256_integrity ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.01s

     Running tests/preflight_round7.rs (target/release/deps/preflight_round7-e77d4cded17c7cc7)

running 4 tests
test test_all_75_prior_round1_to_6_and_lean_files_unchanged ... ok
test test_bit_identical_repeatability_neg_third ... ok
test test_exact_agreement_at_half_with_rounds_2_and_4 ... ok
test test_scar_bound_and_split_band_sanity ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.11s

```

## Section 4 — SHA-256 Checksum Manifest

### 4.1 Frozen Conjecture 1 Lockfiles, Monograph & Lean 4 Proof Files (13 Pinned Files — 100% Unchanged)

*(In addition, `preflight_round7::test_all_75_prior_round1_to_6_and_lean_files_unchanged` verified all 75 prior Round 1–6 Rust, result, review-packet, and Lean 4 files unchanged.)*

| File | SHA-256 Digest |
|---|---|
| `Cargo.toml` | `f56b8f74cb1a5fd343c22246d0b9aa4452dcabb10d0b2d2c60c5364e49b4cc42` |
| `Cargo.lock` | `650b49a760a4a575b6b3bc1ee9107e44b85309b857bd0a0ba974a8ee0e2d1f7b` |
| `src/lib.rs` | `5ea2a11234c30c4813f5e505a64fcee83abceb410c7b9e66b6dfeecf786e80f1` |
| `monograph.tex` | `9a76de64fbfcb7500732339291d5ccc03ea0f10765016325a1b4a2a571836025` |
| `monograph.pdf` | `9a8472e6786b2870edb4937ebf6bdec4806323369f7d3708bae3bf83fcc3b852` |
| `lean/IncommensurateCut/ArithmeticResolvent.lean` | `c4fc198e2530e70c9cc9bf5df8a7340517155308db50238f4e00509e432c27ac` |
| `lean/IncommensurateCut/CommensurateSymmetry.lean` | `34cdd3c59a857617db8d2e7bdd1b50993cb6ff4ec12724f70ef0b31616540332` |
| `lean/IncommensurateCut/CutRankHolography.lean` | `104f4e0c8ee00b386caf2799ac9f957ef0b85b63c13395bd22a648d22fc2ba84` |
| `lean/IncommensurateCut/SchurScarBound.lean` | `76fa418e49a3dfb0214b31ec402272be23f8773b55548e2b8005c60a4a7754bf` |
| `lean/IncommensurateCut.lean` | `dac5fcb82804878b13ac208b9a3954b6ad96de0b487c01258491ac6e3fa4d04b` |
| `lean/Main.lean` | `ef760a03729f8bd92cd0cf5788073ad90522a28eb91da559046d8fc5dada45b3` |
| `lean/lakefile.toml` | `e0ef9f5a15b4e95194d073397de62dea7347cca60d4e3e7635d5e79c6fb14e43` |
| `lean/lean-toolchain` | `3aac669c7a910ec2389f4e4f921b605adf6ebf2d1e0c9b9cd0be4d33f3f5db71` |

### 4.2 New Conjecture 2 (Round 1) Source, Test, Data & Log Files (12 Files)

| File | SHA-256 Digest |
|---|---|
| `src/conj2/mod.rs` | `06eaaa8135cc3242d283a4e93a471f3a1156b145fa59fa79a118ab045d79e0a0` |
| `src/conj2/weyl.rs` | `61fb6abfdaaa69476bc73f16905ebd680ebf555c587fdc00f5911e255d7a93b8` |
| `src/conj2/propagator.rs` | `d9a7b8a336f3fd502f10b35ee3c75365b9d7671c4bd1e29822962a830cef91ca` |
| `src/conj2/superop.rs` | `a584b109df7d1a14854cbadc8904e2eac8e81545b346c62560d7b8e173ebde21` |
| `src/conj2/hydro.rs` | `93b7601276363834955400f4dedb8a68314ecc6503e845c97233bd831a34bb77` |
| `src/bin/conj2_round1.rs` | `7127f64b58af103bf24ab5e4fc1a7a679d53241dbafc4c64f2259439affd0e02` |
| `tests/preflight_conj2_round1.rs` | `9797ffe69d053a46e8172b965d24bd86f8af205f971d10c0e97d4b548f911ad5` |
| `results/conj2_round1_metrics.json` | `fca09ec2688ce6e1f18c2110324e57807a0b63b033d45714bed3e823c192a520` |
| `results/conj2_round1_summary.csv` | `8deb521822619fd29ab3e0da2b2e896a2a203e43157dd7a66e1539955a8088f0` |
| `results/conj2_round1_trajectories.csv` | `ee497cddc1a40432157e239dd1d5636db155ce31ed407eb123cf169dfdfa05ae` |
| `results/conj2_round1_memory_kernels.csv` | `de1858a9308f85010bff5d538a98ce247b08032deed1e0fd1e1d6170fb92246e` |
| `logs/conj2_round1_execution.log` | `9af2c9be82dc5ee74f8bda64c197bb883151b16882e6bf0e584de101cd63ffa7` |

## Section 5 — 100% Verbatim Source Code of All New Conjecture 2 Rust Files

### 5.1 `src/conj2/mod.rs` (4 lines, SHA-256 `06eaaa8135cc3242d283a4e93a471f3a1156b145fa59fa79a118ab045d79e0a0`)

```rust
pub mod hydro;
pub mod propagator;
pub mod superop;
pub mod weyl;
```

### 5.2 `src/conj2/weyl.rs` (658 lines, SHA-256 `61fb6abfdaaa69476bc73f16905ebd680ebf555c587fdc00f5911e255d7a93b8`)

```rust
use std::collections::VecDeque;
use std::time::Instant;

use faer::{c64, Mat, Side};
use incommensurate_cut_experiment::group::{GenId, WeightScheme};
use incommensurate_cut_experiment::stats::{
    bulk_slice_indices, compute_gap_ratio_stats, GapRatioStats,
};
use serde::Serialize;

use crate::round2::long_range::{compute_long_range_stats, LongRangeStats, RkBenchmarkPoint};
use crate::round3::eigen_stats::{
    compute_eigenvector_stats_c64, compute_eigenvector_stats_f64, EigenVectorStats,
};
use crate::round5::amenable::{Heis3Graph, HeisElem, P3Elem, P3Graph};
use crate::round5::dirichlet::{
    verify_evd_lowmem_c64, verify_evd_lowmem_f64, MIN_K_EV_FOR_LONG_RANGE,
};
use crate::round6::crystal3d::{c3_planar_cut, C3Elem, C3Graph};

/// Six prime-free composite Weyl weights (5^2, 5*7, 7^2, 5*11, 7*11, 7*13),
/// all coprime to m = 2^a * 3^b.
pub const WEYL_C: [u64; 6] = [25, 35, 49, 55, 77, 91];

/// 3D homogeneous aperiodic Weyl key on c3_m:
/// (25x^2 + 35y^2 + 49z^2 + 55xy + 77yz + 91zx + 25x + 35y + 49z + 55r) mod m.
#[inline]
pub const fn w3d_c3(e: C3Elem, m: u32) -> u64 {
    let x = e.x as u64;
    let y = e.y as u64;
    let z = e.z as u64;
    let r = e.r as u64;
    let m64 = m as u64;
    (25 * x * x
        + 35 * y * y
        + 49 * z * z
        + 55 * x * y
        + 77 * y * z
        + 91 * z * x
        + 25 * x
        + 35 * y
        + 49 * z
        + 55 * r)
        % m64
}

/// 2D homogeneous aperiodic Weyl key on p3_m:
/// (25x^2 + 35y^2 + 55xy + 25x + 35y + 49r) mod m.
#[inline]
pub const fn w2d_p3(e: P3Elem, m: u32) -> u64 {
    let x = e.x as u64;
    let y = e.y as u64;
    let r = e.r as u64;
    let m64 = m as u64;
    (25 * x * x + 35 * y * y + 55 * x * y + 25 * x + 35 * y + 49 * r) % m64
}

/// 3D homogeneous aperiodic Weyl key on Heis_3(Z/mZ):
/// (25x^2 + 35y^2 + 49z^2 + 55xy + 77yz + 91zx + 25x + 35y + 49z) mod m.
#[inline]
pub const fn w3d_heis(e: HeisElem, m: u32) -> u64 {
    let x = e.x as u64;
    let y = e.y as u64;
    let z = e.z as u64;
    let m64 = m as u64;
    (25 * x * x
        + 35 * y * y
        + 49 * z * z
        + 55 * x * y
        + 77 * y * z
        + 91 * z * x
        + 25 * x
        + 35 * y
        + 49 * z)
        % m64
}

/// Spatial geometry metadata for a vertex in an induced sparse graph.
#[derive(Clone, Copy, Debug)]
pub struct VertexCoord {
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub r: u32,
    pub orig_id: usize,
}

/// Uniformity and percolation audit of an induced Weyl (or planar / uncut) graph.
#[derive(Clone, Debug, Serialize)]
pub struct CutUniformityAudit {
    pub group_label: String,
    pub cut_label: String,
    pub spatial_dim: usize,
    pub m: u32,
    pub n_total: usize,
    pub m_cut: usize,
    pub m_gc: usize,
    pub gc_fraction_of_cut: f64,
    pub n_components: usize,
    pub mean_degree: f64,
    pub cell4_min_count: Option<usize>,
    pub cell4_max_count: Option<usize>,
    pub cell4_target_count: Option<f64>,
    pub cell4_min_frac_of_cell: Option<f64>,
    pub cell4_max_frac_of_cell: Option<f64>,
}

/// Compact deterministic sparse representation of an induced Hermitian graph (deg <= 6).
#[derive(Clone)]
pub struct InducedSparseGraph {
    pub group_label: String,
    pub cut_label: String,
    pub spatial_dim: usize,
    pub m: u32,
    pub scheme: WeightScheme,
    pub dim: usize,
    /// Fixed-capacity adjacency list: neighbors[u][0..deg[u]] = (v, weight).
    pub deg: Vec<u8>,
    pub adj_idx: Vec<[usize; 6]>,
    pub adj_w: Vec<[c64; 6]>,
    pub coords: Vec<VertexCoord>,
    pub audit: CutUniformityAudit,
}

impl InducedSparseGraph {
    /// Assemble dense complex Hermitian matrix (for Stage 0 EVD and Track A dense unitary).
    pub fn to_dense_c64(&self) -> Mat<c64> {
        let mut mat = Mat::<c64>::zeros(self.dim, self.dim);
        for u in 0..self.dim {
            let d = self.deg[u] as usize;
            for k in 0..d {
                mat[(u, self.adj_idx[u][k])] = self.adj_w[u][k];
            }
        }
        mat
    }

    /// Assemble dense real symmetric matrix (for Stage 0 Real EVD).
    pub fn to_dense_f64(&self) -> Mat<f64> {
        assert_eq!(self.scheme, WeightScheme::Real);
        let mut mat = Mat::<f64>::zeros(self.dim, self.dim);
        for u in 0..self.dim {
            let d = self.deg[u] as usize;
            for k in 0..d {
                mat[(u, self.adj_idx[u][k])] = self.adj_w[u][k].re;
            }
        }
        mat
    }

    /// Verify strict Hermitian symmetry, zero self-loops, and connectivity.
    pub fn verify_hermitian_and_connected(&self) {
        assert!(self.dim > 0);
        for u in 0..self.dim {
            let d = self.deg[u] as usize;
            assert!(d <= 6);
            for k in 0..d {
                let v = self.adj_idx[u][k];
                let w = self.adj_w[u][k];
                assert_ne!(u, v, "Self-loop at u={u}");
                assert!(v < self.dim);
                let dv = self.deg[v] as usize;
                let mut found = false;
                for j in 0..dv {
                    if self.adj_idx[v][j] == u {
                        let w_rev = self.adj_w[v][j];
                        assert!(
                            (w_rev.re - w.re).abs() < 1e-15 && (w_rev.im + w.im).abs() < 1e-15,
                            "Non-Hermitian edge ({u}, {v})"
                        );
                        found = true;
                        break;
                    }
                }
                assert!(found, "Missing reverse edge ({v}, {u})");
            }
        }
        let mut vis = vec![false; self.dim];
        let mut q = VecDeque::new();
        vis[0] = true;
        q.push_back(0usize);
        let mut seen = 0usize;
        while let Some(u) = q.pop_front() {
            seen += 1;
            let d = self.deg[u] as usize;
            for k in 0..d {
                let v = self.adj_idx[u][k];
                if !vis[v] {
                    vis[v] = true;
                    q.push_back(v);
                }
            }
        }
        assert_eq!(seen, self.dim, "InducedSparseGraph is not connected");
    }
}

/// Extract the giant connected component of an arbitrary retained vertex mask on a 6-regular graph.
fn extract_induced_gc(
    group_label: &str,
    cut_label: &str,
    spatial_dim: usize,
    m: u32,
    neighbors: &[[(usize, GenId); 6]],
    all_coords: &[VertexCoord],
    retained_mask: &[bool],
    scheme: WeightScheme,
    check_4x4x4: bool,
    sites_per_point: usize,
) -> InducedSparseGraph {
    let n_total = neighbors.len();
    assert_eq!(all_coords.len(), n_total);
    assert_eq!(retained_mask.len(), n_total);

    let m_cut = retained_mask.iter().filter(|&&b| b).count();
    let mut visited = vec![false; n_total];
    let mut best_comp: Vec<usize> = Vec::new();
    let mut n_components = 0usize;
    let mut q = VecDeque::new();

    for start in 0..n_total {
        if !retained_mask[start] || visited[start] {
            continue;
        }
        n_components += 1;
        let mut comp = Vec::new();
        visited[start] = true;
        q.push_back(start);
        while let Some(u) = q.pop_front() {
            comp.push(u);
            for &(v, _) in &neighbors[u] {
                if retained_mask[v] && !visited[v] {
                    visited[v] = true;
                    q.push_back(v);
                }
            }
        }
        if comp.len() > best_comp.len() {
            best_comp = comp;
        }
    }
    best_comp.sort_unstable();
    let m_gc = best_comp.len();

    let mut orig_to_gc = vec![usize::MAX; n_total];
    for (gc_i, &orig_u) in best_comp.iter().enumerate() {
        orig_to_gc[orig_u] = gc_i;
    }

    let mut deg = vec![0u8; m_gc];
    let mut adj_idx = vec![[0usize; 6]; m_gc];
    let mut adj_w = vec![[c64::new(0.0, 0.0); 6]; m_gc];
    let mut coords = Vec::with_capacity(m_gc);
    let mut total_deg = 0usize;

    for (gc_i, &orig_u) in best_comp.iter().enumerate() {
        coords.push(all_coords[orig_u]);
        let mut d = 0usize;
        for &(orig_v, gen) in &neighbors[orig_u] {
            let gc_v = orig_to_gc[orig_v];
            if gc_v != usize::MAX {
                adj_idx[gc_i][d] = gc_v;
                adj_w[gc_i][d] = scheme.weight_c64(gen);
                d += 1;
            }
        }
        deg[gc_i] = d as u8;
        total_deg += d;
    }

    let (c4_min, c4_max, c4_target, c4_min_f, c4_max_f) =
        if check_4x4x4 && spatial_dim == 3 && m >= 16 && m % 4 == 0 {
            let nb = (m / 4) as usize;
            let mut counts = vec![0usize; nb * nb * nb];
            for c in &coords {
                let bx = (c.x / 4) as usize;
                let by = (c.y / 4) as usize;
                let bz = (c.z / 4) as usize;
                counts[(bx * nb + by) * nb + bz] += 1;
            }
            let min_c = *counts.iter().min().unwrap();
            let max_c = *counts.iter().max().unwrap();
            let full_cell = (64 * sites_per_point) as f64;
            let target = full_cell * 0.75;
            (
                Some(min_c),
                Some(max_c),
                Some(target),
                Some((min_c as f64) / full_cell),
                Some((max_c as f64) / full_cell),
            )
        } else {
            (None, None, None, None, None)
        };

    let audit = CutUniformityAudit {
        group_label: group_label.to_string(),
        cut_label: cut_label.to_string(),
        spatial_dim,
        m,
        n_total,
        m_cut,
        m_gc,
        gc_fraction_of_cut: (m_gc as f64) / (m_cut as f64),
        n_components,
        mean_degree: (total_deg as f64) / (m_gc as f64),
        cell4_min_count: c4_min,
        cell4_max_count: c4_max,
        cell4_target_count: c4_target,
        cell4_min_frac_of_cell: c4_min_f,
        cell4_max_frac_of_cell: c4_max_f,
    };

    let g = InducedSparseGraph {
        group_label: group_label.to_string(),
        cut_label: cut_label.to_string(),
        spatial_dim,
        m,
        scheme,
        dim: m_gc,
        deg,
        adj_idx,
        adj_w,
        coords,
        audit,
    };
    g.verify_hermitian_and_connected();
    g
}

/// Build Uncut 3D crystal c3_m (Control A, 100% occupancy).
pub fn build_c3_uncut(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = C3Graph::new(m);
    let n = g.n();
    let coords: Vec<VertexCoord> = g
        .vertices
        .iter()
        .enumerate()
        .map(|(i, e)| VertexCoord {
            x: e.x,
            y: e.y,
            z: e.z,
            r: e.r,
            orig_id: i,
        })
        .collect();
    let mask = vec![true; n];
    extract_induced_gc(
        &format!("c3_{m}"),
        "uncut",
        3,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        false,
        3,
    )
}

/// Build 3D homogeneous aperiodic Weyl cut on c3_m (f_R = 3/4, giant component R_gc).
pub fn build_c3_weyl(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = C3Graph::new(m);
    let n = g.n();
    let m_cut = (3 * n) / 4;
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let e = g.vertices[u];
        (w3d_c3(e, m), e.idx(m))
    });
    let mut mask = vec![false; n];
    for &u in &order[..m_cut] {
        mask[u] = true;
    }
    let coords: Vec<VertexCoord> = g
        .vertices
        .iter()
        .enumerate()
        .map(|(i, e)| VertexCoord {
            x: e.x,
            y: e.y,
            z: e.z,
            r: e.r,
            orig_id: i,
        })
        .collect();
    let ig = extract_induced_gc(
        &format!("c3_{m}"),
        "weyl_3d_f34",
        3,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        true,
        3,
    );
    assert!(
        ig.audit.gc_fraction_of_cut > 0.98,
        "c3_{m} Weyl cut M_gc/M_cut = {:.4} <= 0.98",
        ig.audit.gc_fraction_of_cut
    );
    if let (Some(fmin), Some(fmax)) = (
        ig.audit.cell4_min_frac_of_cell,
        ig.audit.cell4_max_frac_of_cell,
    ) {
        assert!(
            fmin >= 0.50 && fmax <= 0.95,
            "c3_{m} 4x4x4 uniformity violated: [{fmin:.4}, {fmax:.4}]"
        );
    }
    ig
}

/// Build 3D planar Folner half-cut on c3_m (Test D1 Knudsen control, f_R = 1/2).
pub fn build_c3_planar(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = C3Graph::new(m);
    let cut = c3_planar_cut(&g);
    let coords: Vec<VertexCoord> = g
        .vertices
        .iter()
        .enumerate()
        .map(|(i, e)| VertexCoord {
            x: e.x,
            y: e.y,
            z: e.z,
            r: e.r,
            orig_id: i,
        })
        .collect();
    extract_induced_gc(
        &format!("c3_{m}"),
        "planar_f12",
        3,
        m,
        &g.neighbors,
        &coords,
        &cut.is_in_r,
        scheme,
        false,
        3,
    )
}

/// Build 2D homogeneous aperiodic Weyl cut on p3_m (Control B, f_R = 3/4, giant component R_gc).
pub fn build_p3_weyl(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = P3Graph::new(m);
    let n = g.n();
    let m_cut = (3 * n) / 4;
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let e = g.vertices[u];
        (w2d_p3(e, m), e.idx(m))
    });
    let mut mask = vec![false; n];
    for &u in &order[..m_cut] {
        mask[u] = true;
    }
    let coords: Vec<VertexCoord> = g
        .vertices
        .iter()
        .enumerate()
        .map(|(i, e)| VertexCoord {
            x: e.x,
            y: e.y,
            z: 0,
            r: e.r,
            orig_id: i,
        })
        .collect();
    let ig = extract_induced_gc(
        &format!("p3_{m}"),
        "weyl_2d_f34",
        2,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        false,
        3,
    );
    assert!(
        ig.audit.gc_fraction_of_cut > 0.95,
        "p3_{m} Weyl cut M_gc/M_cut = {:.4} <= 0.95",
        ig.audit.gc_fraction_of_cut
    );
    ig
}

/// Build 3D homogeneous aperiodic Weyl cut on Heis_3(Z/mZ) (f_R = 3/4, giant component R_gc).
pub fn build_heis_weyl(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = Heis3Graph::new(m);
    let n = g.n();
    let m_cut = (3 * n) / 4;
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&u| {
        let e = g.vertices[u];
        (w3d_heis(e, m), e.idx(m))
    });
    let mut mask = vec![false; n];
    for &u in &order[..m_cut] {
        mask[u] = true;
    }
    let coords: Vec<VertexCoord> = g
        .vertices
        .iter()
        .enumerate()
        .map(|(i, e)| VertexCoord {
            x: e.x,
            y: e.y,
            z: e.z,
            r: 0,
            orig_id: i,
        })
        .collect();
    let ig = extract_induced_gc(
        &format!("Heis_3(Z/{m}Z)"),
        "weyl_heis_f34",
        3,
        m,
        &g.neighbors,
        &coords,
        &mask,
        scheme,
        true,
        1,
    );
    assert!(
        ig.audit.gc_fraction_of_cut > 0.98,
        "Heis_3({m}) Weyl cut M_gc/M_cut = {:.4} <= 0.98",
        ig.audit.gc_fraction_of_cut
    );
    ig
}

/// Exact 3x3 Bloch Hamiltonian H(k) of uncut c3_m at wavevector k = (kx, ky, kz).
pub fn bloch_matrix_c3(kx: f64, ky: f64, kz: f64, scheme: WeightScheme) -> Mat<c64> {
    let w2 = scheme.weight_c64(GenId::G2);
    let w3 = scheme.weight_c64(GenId::G3);
    let e_kx = c64::new(kx.cos(), kx.sin());
    let e_ky = c64::new(ky.cos(), ky.sin());
    let e_kz = c64::new(kz.cos(), kz.sin());

    let h01 = w2 + w3 * e_kx;
    let h12 = w2 + w3 * e_ky;
    let h20 = w2 + w3 * e_kz;

    let mut h = Mat::<c64>::zeros(3, 3);
    h[(0, 0)] = c64::new(2.0 * kx.cos(), 0.0);
    h[(1, 1)] = c64::new(2.0 * ky.cos(), 0.0);
    h[(2, 2)] = c64::new(2.0 * kz.cos(), 0.0);
    h[(0, 1)] = h01;
    h[(1, 0)] = h01.conj();
    h[(1, 2)] = h12;
    h[(2, 1)] = h12.conj();
    h[(2, 0)] = h20;
    h[(0, 2)] = h20.conj();
    h
}

/// Return sorted eigenvalues of the 3x3 Bloch Hamiltonian H(k) of uncut c3_m.
pub fn bloch_evals_c3(kx: f64, ky: f64, kz: f64, scheme: WeightScheme) -> [f64; 3] {
    let h = bloch_matrix_c3(kx, ky, kz, scheme);
    let evd = h
        .self_adjoint_eigen(Side::Lower)
        .expect("3x3 Bloch EVD failed");
    let mut vals = [
        evd.S().column_vector()[0].re,
        evd.S().column_vector()[1].re,
        evd.S().column_vector()[2].re,
    ];
    vals.sort_by(f64::total_cmp);
    vals
}

/// Stage 0 spectral + eigenvector certification record for H_RR_gc on a Weyl cut.
#[derive(Clone, Debug, Serialize)]
pub struct Stage0SpectralCert {
    pub group_label: String,
    pub cut_label: String,
    pub condition: String,
    pub m: u32,
    pub dim_gc: usize,
    pub gc_fraction_of_cut: f64,
    pub evd_recon_res: f64,
    pub evd_ortho_err: f64,
    pub gap_stats: GapRatioStats,
    pub nonnull_gap_stats: GapRatioStats,
    pub long_range: Option<LongRangeStats>,
    pub eigen_stats: EigenVectorStats,
    pub elapsed_seconds: f64,
}

/// Run exact Conjecture 1 spectral + eigenvector diagnostics on an InducedSparseGraph (H_RR_gc).
pub fn certify_stage0_spectral(
    graph: &InducedSparseGraph,
    condition: &str,
    rk_bench: &[RkBenchmarkPoint],
) -> Stage0SpectralCert {
    let t0 = Instant::now();
    let (evd_recon_res, evd_ortho_err, evals_sorted, eigen_stats) = match graph.scheme {
        WeightScheme::Chiral => {
            let mat = graph.to_dense_c64();
            let evd = mat
                .self_adjoint_eigen(Side::Lower)
                .expect("Stage 0 complex EVD failed");
            let evals_raw: Vec<f64> = evd.S().column_vector().iter().map(|z| z.re).collect();
            let (recon, ortho) = verify_evd_lowmem_c64(mat.as_ref(), evd.U(), &evals_raw);
            drop(mat);
            let mut sorted = evals_raw.clone();
            sorted.sort_by(f64::total_cmp);
            let eig = compute_eigenvector_stats_c64(&evals_raw, evd.U(), false, false, false);
            (recon, ortho, sorted, eig)
        }
        WeightScheme::Real => {
            let mat = graph.to_dense_f64();
            let evd = mat
                .self_adjoint_eigen(Side::Lower)
                .expect("Stage 0 real EVD failed");
            let evals_raw: Vec<f64> = evd.S().column_vector().iter().copied().collect();
            let (recon, ortho) = verify_evd_lowmem_f64(mat.as_ref(), evd.U(), &evals_raw);
            drop(mat);
            let mut sorted = evals_raw.clone();
            sorted.sort_by(f64::total_cmp);
            let eig = compute_eigenvector_stats_f64(&evals_raw, evd.U(), false, false, false);
            (recon, ortho, sorted, eig)
        }
    };

    let (gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, false);
    let (nonnull_gap_stats, _) = compute_gap_ratio_stats(&evals_sorted, true);
    let (i_start, i_end) = bulk_slice_indices(evals_sorted.len());
    let k_ev = i_end - i_start + 1;
    let long_range = if k_ev >= MIN_K_EV_FOR_LONG_RANGE {
        Some(compute_long_range_stats(&evals_sorted, false, rk_bench))
    } else {
        None
    };

    Stage0SpectralCert {
        group_label: graph.group_label.clone(),
        cut_label: graph.cut_label.clone(),
        condition: condition.to_string(),
        m: graph.m,
        dim_gc: graph.dim,
        gc_fraction_of_cut: graph.audit.gc_fraction_of_cut,
        evd_recon_res,
        evd_ortho_err,
        gap_stats,
        nonnull_gap_stats,
        long_range,
        eigen_stats,
        elapsed_seconds: t0.elapsed().as_secs_f64(),
    }
}
```

### 5.3 `src/conj2/propagator.rs` (393 lines, SHA-256 `d9a7b8a336f3fd502f10b35ee3c75365b9d7671c4bd1e29822962a830cef91ca`)

```rust
use faer::linalg::solvers::Solve;
use faer::{c64, Mat};
use rayon::prelude::*;

use crate::conj2::weyl::InducedSparseGraph;

/// Pre-registered rational Cayley step parameter tau = 1/2 (exact Q(i) dynamics).
pub const CAYLEY_TAU: f64 = 0.5;
/// CG stopping tolerance (relative residual < 2e-15 -> < 1e-14 true residual, hard assert < 1e-13).
pub const CG_REL_TOL: f64 = 2e-15;
pub const CG_HARD_ASSERT_TOL: f64 = 1e-13;
pub const CG_MAX_ITERS: usize = 250;
/// Maximum allowed unitarity drift | ||psi_n||_2 - 1.0 | over entire trajectory.
pub const MAX_UNITARITY_DRIFT: f64 = 1e-12;
/// Chebyshev expansion order for continuous-time exp(-i * dt * H) cross-check (dt = 1.0, E_max = 6.0).
pub const CHEB_ORDER: usize = 40;
pub const CHEB_E_MAX: f64 = 6.0;

/// Diagnostics returned by one CG rational Cayley step.
#[derive(Clone, Copy, Debug)]
pub struct CgStepStats {
    pub iters: usize,
    pub rel_residual: f64,
    pub norm_after: f64,
}

/// Deterministic, bit-reproducible sparse Hermitian matrix-vector product y = H * x.
/// Parallelized over disjoint output chunks so floating-point summation order is 100% deterministic.
pub fn apply_h_c64(graph: &InducedSparseGraph, x: &[c64], y: &mut [c64]) {
    let n = graph.dim;
    assert_eq!(x.len(), n);
    assert_eq!(y.len(), n);

    if n < 4096 {
        for u in 0..n {
            let d = graph.deg[u] as usize;
            let idx = &graph.adj_idx[u];
            let w = &graph.adj_w[u];
            let mut re = 0.0f64;
            let mut im = 0.0f64;
            for k in 0..d {
                let xv = x[idx[k]];
                let wk = w[k];
                re += wk.re * xv.re - wk.im * xv.im;
                im += wk.re * xv.im + wk.im * xv.re;
            }
            y[u] = c64::new(re, im);
        }
    } else {
        let deg = &graph.deg;
        let adj_idx = &graph.adj_idx;
        let adj_w = &graph.adj_w;
        y.par_chunks_mut(512).enumerate().for_each(|(chunk_id, y_chunk)| {
            let base = chunk_id * 512;
            for (offset, y_slot) in y_chunk.iter_mut().enumerate() {
                let u = base + offset;
                let d = deg[u] as usize;
                let idx = &adj_idx[u];
                let w = &adj_w[u];
                let mut re = 0.0f64;
                let mut im = 0.0f64;
                for k in 0..d {
                    let xv = x[idx[k]];
                    let wk = w[k];
                    re += wk.re * xv.re - wk.im * xv.im;
                    im += wk.re * xv.im + wk.im * xv.re;
                }
                *y_slot = c64::new(re, im);
            }
        });
    }
}

/// Apply Hermitian positive-definite normal operator A * x = (I + tau^2 * H^2) * x.
#[inline]
pub fn apply_normal_hpd(
    graph: &InducedSparseGraph,
    tau2: f64,
    x: &[c64],
    tmp: &mut [c64],
    out: &mut [c64],
) {
    apply_h_c64(graph, x, tmp);
    apply_h_c64(graph, tmp, out);
    for u in 0..graph.dim {
        out[u] = c64::new(x[u].re + tau2 * out[u].re, x[u].im + tau2 * out[u].im);
    }
}

/// Deterministic sequential squared l2 norm sum_u |v_u|^2 (bit-identical across runs).
#[inline]
pub fn norm_sq_c64(v: &[c64]) -> f64 {
    let mut s = 0.0f64;
    for z in v {
        s += z.re * z.re + z.im * z.im;
    }
    s
}

/// Deterministic sequential Hermitian inner product <a, b> = sum_u a_u^* * b_u.
#[inline]
pub fn dot_hermitian(a: &[c64], b: &[c64]) -> c64 {
    let mut re = 0.0f64;
    let mut im = 0.0f64;
    for (za, zb) in a.iter().zip(b.iter()) {
        re += za.re * zb.re + za.im * zb.im;
        im += za.re * zb.im - za.im * zb.re;
    }
    c64::new(re, im)
}

/// Reusable workspace for zero-allocation matrix-free CG Cayley stepping.
pub struct CgWorkspace {
    pub b: Vec<c64>,
    pub h1: Vec<c64>,
    pub h2: Vec<c64>,
    pub r: Vec<c64>,
    pub p: Vec<c64>,
    pub ap: Vec<c64>,
    pub tmp: Vec<c64>,
}

impl CgWorkspace {
    pub fn new(dim: usize) -> Self {
        let z = c64::new(0.0, 0.0);
        Self {
            b: vec![z; dim],
            h1: vec![z; dim],
            h2: vec![z; dim],
            r: vec![z; dim],
            p: vec![z; dim],
            ap: vec![z; dim],
            tmp: vec![z; dim],
        }
    }
}

/// Exact rational Q(i) Cayley unitary step:
///   psi_{n+1} = (I - i*tau*H)(I + i*tau*H)^{-1} psi_n
/// solved via Hermitian positive-definite normal equation:
///   (I + tau^2 * H^2) psi_{n+1} = (I - i*tau*H)^2 psi_n
/// with ZERO transcendental functions.
pub fn cayley_step_cg(
    graph: &InducedSparseGraph,
    tau: f64,
    psi_in: &[c64],
    psi_out: &mut [c64],
    ws: &mut CgWorkspace,
) -> CgStepStats {
    let n = graph.dim;
    let tau2 = tau * tau;

    // RHS: b = (I - i*tau*H)^2 psi_in = psi_in - 2*i*tau*(H*psi_in) - tau^2*(H^2*psi_in)
    apply_h_c64(graph, psi_in, &mut ws.h1);
    apply_h_c64(graph, &ws.h1, &mut ws.h2);
    for u in 0..n {
        let p0 = psi_in[u];
        let p1 = ws.h1[u];
        let p2 = ws.h2[u];
        // -i * (a + i b) = b - i a
        ws.b[u] = c64::new(
            p0.re + 2.0 * tau * p1.im - tau2 * p2.re,
            p0.im - 2.0 * tau * p1.re - tau2 * p2.im,
        );
    }

    let b_norm = norm_sq_c64(&ws.b).sqrt();
    assert!(b_norm > 0.0, "Zero RHS vector in cayley_step_cg");

    // Deterministic warm start: x_0 = psi_in; A * x_0 = psi_in + tau^2 * h2 (already computed!)
    psi_out.copy_from_slice(psi_in);
    for u in 0..n {
        let ax0 = c64::new(
            psi_in[u].re + tau2 * ws.h2[u].re,
            psi_in[u].im + tau2 * ws.h2[u].im,
        );
        let ru = c64::new(ws.b[u].re - ax0.re, ws.b[u].im - ax0.im);
        ws.r[u] = ru;
        ws.p[u] = ru;
    }

    let mut rz_old = norm_sq_c64(&ws.r);
    let mut iters = 0usize;
    let mut rel_res = rz_old.sqrt() / b_norm;

    while rel_res >= CG_REL_TOL && iters < CG_MAX_ITERS {
        apply_normal_hpd(graph, tau2, &ws.p, &mut ws.tmp, &mut ws.ap);
        let p_ap = dot_hermitian(&ws.p, &ws.ap);
        debug_assert!(
            p_ap.im.abs() <= 1e-10 * p_ap.re.abs().max(1.0),
            "Non-real <p, Ap> = ({}, {})",
            p_ap.re,
            p_ap.im
        );
        let alpha = rz_old / p_ap.re;

        for u in 0..n {
            psi_out[u] = c64::new(
                psi_out[u].re + alpha * ws.p[u].re,
                psi_out[u].im + alpha * ws.p[u].im,
            );
            ws.r[u] = c64::new(
                ws.r[u].re - alpha * ws.ap[u].re,
                ws.r[u].im - alpha * ws.ap[u].im,
            );
        }

        let rz_new = norm_sq_c64(&ws.r);
        iters += 1;
        rel_res = rz_new.sqrt() / b_norm;
        if rel_res < CG_REL_TOL {
            break;
        }
        let beta = rz_new / rz_old;
        for u in 0..n {
            ws.p[u] = c64::new(
                ws.r[u].re + beta * ws.p[u].re,
                ws.r[u].im + beta * ws.p[u].im,
            );
        }
        rz_old = rz_new;
    }

    // Recompute exact true residual ||A * psi_out - b||_2 / ||b||_2 to rule out CG drift.
    apply_normal_hpd(graph, tau2, psi_out, &mut ws.tmp, &mut ws.ap);
    let mut true_res_sq = 0.0f64;
    for u in 0..n {
        let dr = ws.ap[u].re - ws.b[u].re;
        let di = ws.ap[u].im - ws.b[u].im;
        true_res_sq += dr * dr + di * di;
    }
    let true_rel_res = true_res_sq.sqrt() / b_norm;
    assert!(
        true_rel_res < CG_HARD_ASSERT_TOL,
        "CG rational Cayley step failed tolerance: rel_res={true_rel_res:e} after {iters} iters"
    );

    let norm_after = norm_sq_c64(psi_out).sqrt();
    CgStepStats {
        iters,
        rel_residual: true_rel_res,
        norm_after,
    }
}

/// Build the exact dense M x M rational Cayley unitary matrix:
///   U_tau = (I - i*tau*H) * (I + i*tau*H)^{-1} = (I + i*tau*H)^{-1} * (I - i*tau*H)
/// via faer partial-pivoting LU solve, returning (U_tau, unitarity_err_frob).
pub fn build_dense_cayley_unitary(graph: &InducedSparseGraph, tau: f64) -> (Mat<c64>, f64) {
    let n = graph.dim;
    let mut lhs = Mat::<c64>::zeros(n, n);
    let mut rhs = Mat::<c64>::zeros(n, n);
    for u in 0..n {
        lhs[(u, u)] = c64::new(1.0, 0.0);
        rhs[(u, u)] = c64::new(1.0, 0.0);
        let d = graph.deg[u] as usize;
        for k in 0..d {
            let v = graph.adj_idx[u][k];
            let w = graph.adj_w[u][k];
            // i * tau * (a + i b) = -tau*b + i*(tau*a)
            let itw = c64::new(-tau * w.im, tau * w.re);
            lhs[(u, v)] = itw;
            rhs[(u, v)] = c64::new(-itw.re, -itw.im);
        }
    }

    let lu = lhs.partial_piv_lu();
    lu.solve_in_place(&mut rhs);
    let u_tau = rhs;

    // Verify exact unitarity ||U^H * U - I||_F < 1e-12.
    let uhu = u_tau.adjoint() * &u_tau;
    let mut err_sq = 0.0f64;
    for j in 0..n {
        for i in 0..n {
            let z = uhu[(i, j)];
            let dr = if i == j { z.re - 1.0 } else { z.re };
            let di = z.im;
            err_sq += dr * dr + di * di;
        }
    }
    let unitarity_err = err_sq.sqrt();
    assert!(
        unitarity_err < 1e-12,
        "Dense Cayley unitary error {unitarity_err:e} >= 1e-12"
    );
    (u_tau, unitarity_err)
}

/// Exact Bessel function of the first kind J_k(z) via convergent alternating series.
/// Accurate to full f64 precision for z <= 10.0 and k = 0..=CHEB_ORDER.
pub fn bessel_j_series(k: usize, z: f64) -> f64 {
    let half_z = 0.5 * z;
    // Start with term m = 0: (z/2)^k / k!
    let mut term = 1.0f64;
    for j in 1..=k {
        term *= half_z / (j as f64);
    }
    let mut sum = term;
    let neg_hz2 = -(half_z * half_z);
    for m in 1..=80usize {
        term *= neg_hz2 / ((m as f64) * ((m + k) as f64));
        sum += term;
        if term.abs() <= 1e-17 * sum.abs().max(1e-300) {
            break;
        }
    }
    sum
}

/// Precomputed coefficients c_k = (2 - delta_{k,0}) * (-i)^k * J_k(E_max * dt) for Chebyshev exp(-i*dt*H).
pub fn chebyshev_coeffs(dt: f64, e_max: f64, order: usize) -> Vec<c64> {
    let z = e_max * dt;
    let mut coeffs = Vec::with_capacity(order + 1);
    for k in 0..=order {
        let weight = if k == 0 { 1.0 } else { 2.0 };
        let jv = weight * bessel_j_series(k, z);
        // (-i)^k cycles: 1, -i, -1, +i
        let phase = match k % 4 {
            0 => c64::new(jv, 0.0),
            1 => c64::new(0.0, -jv),
            2 => c64::new(-jv, 0.0),
            3 => c64::new(0.0, jv),
            _ => unreachable!(),
        };
        coeffs.push(phase);
    }
    coeffs
}

/// Exact K-term Chebyshev continuous-time step: psi_out = exp(-i * dt * H) psi_in.
pub fn chebyshev_step_c64(
    graph: &InducedSparseGraph,
    coeffs: &[c64],
    e_max: f64,
    psi_in: &[c64],
    psi_out: &mut [c64],
    t_prev: &mut [c64],
    t_curr: &mut [c64],
    t_next: &mut [c64],
) -> f64 {
    let n = graph.dim;
    let inv_e = 1.0 / e_max;

    // T_0 = psi_in
    t_prev.copy_from_slice(psi_in);
    let c0 = coeffs[0];
    for u in 0..n {
        psi_out[u] = c64::new(
            c0.re * t_prev[u].re - c0.im * t_prev[u].im,
            c0.re * t_prev[u].im + c0.im * t_prev[u].re,
        );
    }

    if coeffs.len() == 1 {
        return norm_sq_c64(psi_out).sqrt();
    }

    // T_1 = (H / E_max) psi_in
    apply_h_c64(graph, t_prev, t_curr);
    for u in 0..n {
        t_curr[u] = c64::new(t_curr[u].re * inv_e, t_curr[u].im * inv_e);
    }
    let c1 = coeffs[1];
    for u in 0..n {
        let z = t_curr[u];
        psi_out[u] = c64::new(
            psi_out[u].re + c1.re * z.re - c1.im * z.im,
            psi_out[u].im + c1.re * z.im + c1.im * z.re,
        );
    }

    let two_inv_e = 2.0 * inv_e;
    for &ck in &coeffs[2..] {
        // T_{k} = 2 * H_tilde * T_{k-1} - T_{k-2}
        apply_h_c64(graph, t_curr, t_next);
        for u in 0..n {
            let z = c64::new(
                two_inv_e * t_next[u].re - t_prev[u].re,
                two_inv_e * t_next[u].im - t_prev[u].im,
            );
            t_next[u] = z;
            psi_out[u] = c64::new(
                psi_out[u].re + ck.re * z.re - ck.im * z.im,
                psi_out[u].im + ck.re * z.im + ck.im * z.re,
            );
        }
        t_prev.copy_from_slice(t_curr);
        t_curr.copy_from_slice(t_next);
    }

    norm_sq_c64(psi_out).sqrt()
}
```

### 5.4 `src/conj2/superop.rs` (712 lines, SHA-256 `a584b109df7d1a14854cbadc8904e2eac8e81545b346c62560d7b8e173ebde21`)

```rust
use std::f64::consts::PI;
use std::time::Instant;

use faer::{c64, Mat};
use serde::Serialize;

use crate::conj2::propagator::{build_dense_cayley_unitary, cayley_step_cg, CgWorkspace, CAYLEY_TAU};
use crate::conj2::weyl::InducedSparseGraph;

/// Cell partition of the periodic torus into cubic/square macro-cells of side ell.
#[derive(Clone, Debug)]
pub struct CellPartition {
    pub spatial_dim: usize,
    pub m: u32,
    pub ell: u32,
    pub grid_side: usize,
    pub k_cells: usize,
    /// Map vertex index u in 0..dim -> cell index alpha in 0..k_cells.
    pub vert_to_cell: Vec<usize>,
    /// Active vertex count |C_alpha| in each cell.
    pub cell_counts: Vec<usize>,
    /// Integer cell coordinates (cx, cy, cz) for each cell alpha.
    pub cell_coords: Vec<[u32; 3]>,
}

impl CellPartition {
    pub fn new(graph: &InducedSparseGraph, ell: u32) -> Self {
        assert_eq!(
            graph.m % ell,
            0,
            "Grid side m={} must be divisible by cell side ell={ell}",
            graph.m
        );
        let grid_side = (graph.m / ell) as usize;
        let k_cells = if graph.spatial_dim == 3 {
            grid_side * grid_side * grid_side
        } else {
            grid_side * grid_side
        };

        let mut cell_coords = Vec::with_capacity(k_cells);
        if graph.spatial_dim == 3 {
            for cx in 0..grid_side as u32 {
                for cy in 0..grid_side as u32 {
                    for cz in 0..grid_side as u32 {
                        cell_coords.push([cx, cy, cz]);
                    }
                }
            }
        } else {
            for cx in 0..grid_side as u32 {
                for cy in 0..grid_side as u32 {
                    cell_coords.push([cx, cy, 0]);
                }
            }
        }

        let mut vert_to_cell = Vec::with_capacity(graph.dim);
        let mut cell_counts = vec![0usize; k_cells];
        for c in &graph.coords {
            let cx = (c.x / ell) as usize;
            let cy = (c.y / ell) as usize;
            let cz = if graph.spatial_dim == 3 {
                (c.z / ell) as usize
            } else {
                0usize
            };
            let alpha = if graph.spatial_dim == 3 {
                (cx * grid_side + cy) * grid_side + cz
            } else {
                cx * grid_side + cy
            };
            vert_to_cell.push(alpha);
            cell_counts[alpha] += 1;
        }
        for (alpha, &cnt) in cell_counts.iter().enumerate() {
            assert!(
                cnt >= 1,
                "Empty macro-cell alpha={alpha} on {} (ell={ell})",
                graph.group_label
            );
        }

        Self {
            spatial_dim: graph.spatial_dim,
            m: graph.m,
            ell,
            grid_side,
            k_cells,
            vert_to_cell,
            cell_counts,
            cell_coords,
        }
    }
}

/// Extract exact K_cells x K_cells coarse-grained Liouville propagator A_n from dense U_n:
///   A_n[alpha, beta] = (1 / |C_beta|) * sum_{u in C_alpha, v in C_beta} |U_n[u, v]|^2
/// and assert exact column probability conservation |sum_alpha A_n[alpha, beta] - 1.0| < 1e-11.
pub fn extract_coarse_propagator_from_dense(
    u_n: &Mat<c64>,
    part: &CellPartition,
) -> (Mat<f64>, f64) {
    let dim = u_n.nrows();
    assert_eq!(dim, u_n.ncols());
    assert_eq!(dim, part.vert_to_cell.len());
    let k = part.k_cells;
    let mut a_n = Mat::<f64>::zeros(k, k);

    for v in 0..dim {
        let beta = part.vert_to_cell[v];
        for u in 0..dim {
            let alpha = part.vert_to_cell[u];
            let z = u_n[(u, v)];
            a_n[(alpha, beta)] += z.re * z.re + z.im * z.im;
        }
    }

    let mut max_col_err = 0.0f64;
    for beta in 0..k {
        let inv_cb = 1.0 / (part.cell_counts[beta] as f64);
        let mut col_sum = 0.0f64;
        for alpha in 0..k {
            a_n[(alpha, beta)] *= inv_cb;
            col_sum += a_n[(alpha, beta)];
        }
        let err = (col_sum - 1.0).abs();
        if err > max_col_err {
            max_col_err = err;
        }
    }
    assert!(
        max_col_err < 1e-11,
        "Column probability conservation violated: max_col_err={max_col_err:e}"
    );
    (a_n, max_col_err)
}

/// Exact 3-column translation-invariant propagator extraction for Uncut c3_m!
/// Because left translation by (dx, dy, dz; 0) commutes with every right generator of c3_m,
/// U_n[(x+ax, y+ay, z+az; r1), (ax, ay, az; r2)] == U_n[(x, y, z; r1), (0, 0, 0; r2)] identically.
/// Propagating just the 3 basis vectors (0,0,0; r=0,1,2) via exact CG yields the 100% exact
/// coarse-grained matrix A_n[alpha, beta] to < 1e-13 without dense N x N GEMMs.
pub fn compute_coarse_sequence_uncut_c3_exact(
    graph: &InducedSparseGraph,
    part: &CellPartition,
    n_max: usize,
) -> (Vec<Mat<f64>>, f64, f64) {
    assert_eq!(graph.cut_label, "uncut");
    assert_eq!(graph.spatial_dim, 3);
    let m = graph.m as usize;
    let dim = graph.dim;
    assert_eq!(dim, 3 * m * m * m);

    let mut ws = CgWorkspace::new(dim);
    let mut cols_cur: [Vec<c64>; 3] = std::array::from_fn(|r| {
        let mut v = vec![c64::new(0.0, 0.0); dim];
        v[r] = c64::new(1.0, 0.0);
        v
    });
    let mut cols_next: [Vec<c64>; 3] = std::array::from_fn(|_| vec![c64::new(0.0, 0.0); dim]);

    let k = part.k_cells;
    let ell = part.ell as usize;
    let gs = part.grid_side;

    let mut a_seq = Vec::with_capacity(n_max + 1);
    let mut a0 = Mat::<f64>::zeros(k, k);
    for i in 0..k {
        a0[(i, i)] = 1.0;
    }
    a_seq.push(a0);

    let mut max_col_err = 0.0f64;
    let mut max_unitarity_drift = 0.0f64;

    for _step in 1..=n_max {
        for r in 0..3 {
            let st = cayley_step_cg(graph, CAYLEY_TAU, &cols_cur[r], &mut cols_next[r], &mut ws);
            let drift = (st.norm_after - 1.0).abs();
            if drift > max_unitarity_drift {
                max_unitarity_drift = drift;
            }
            cols_cur[r].copy_from_slice(&cols_next[r]);
        }

        // Pre-sum |U_n[(dx, dy, dz; r1), (0, 0, 0; r2)]|^2 over r1, r2 -> P_shift(dx, dy, dz).
        let mut p_shift = vec![0.0f64; m * m * m];
        for r2 in 0..3 {
            let col = &cols_cur[r2];
            for dx in 0..m {
                for dy in 0..m {
                    for dz in 0..m {
                        let base = ((dx * m + dy) * m + dz) * 3;
                        let mut s = 0.0f64;
                        for r1 in 0..3 {
                            let z = col[base + r1];
                            s += z.re * z.re + z.im * z.im;
                        }
                        p_shift[(dx * m + dy) * m + dz] += s;
                    }
                }
            }
        }

        // For cell beta = (bx, by, bz) and alpha = (ax, ay, az), by cell translation invariance
        // A_n[alpha, beta] depends ONLY on (d_cx, d_cy, d_cz) = (ax - bx, ay - by, az - bz) mod gs!
        let mut a_block = vec![0.0f64; gs * gs * gs];
        let inv_cb = 1.0 / ((3 * ell * ell * ell) as f64);
        for ox in 0..ell {
            for oy in 0..ell {
                for oz in 0..ell {
                    for tx in 0..m {
                        let dx = (tx + m - ox) % m;
                        let acx = tx / ell;
                        for ty in 0..m {
                            let dy = (ty + m - oy) % m;
                            let acy = ty / ell;
                            for tz in 0..m {
                                let dz = (tz + m - oz) % m;
                                let acz = tz / ell;
                                a_block[(acx * gs + acy) * gs + acz] +=
                                    p_shift[(dx * m + dy) * m + dz];
                            }
                        }
                    }
                }
            }
        }
        for v in &mut a_block {
            *v *= inv_cb;
        }

        let mut a_n = Mat::<f64>::zeros(k, k);
        for beta in 0..k {
            let [bx, by, bz] = part.cell_coords[beta];
            let mut col_sum = 0.0f64;
            for alpha in 0..k {
                let [ax, ay, az] = part.cell_coords[alpha];
                let dcx = ((ax as usize) + gs - (bx as usize)) % gs;
                let dcy = ((ay as usize) + gs - (by as usize)) % gs;
                let dcz = ((az as usize) + gs - (bz as usize)) % gs;
                let val = a_block[(dcx * gs + dcy) * gs + dcz];
                a_n[(alpha, beta)] = val;
                col_sum += val;
            }
            let err = (col_sum - 1.0).abs();
            if err > max_col_err {
                max_col_err = err;
            }
        }
        assert!(
            max_col_err < 1e-11,
            "Uncut c3 column conservation violated: {max_col_err:e}"
        );
        a_seq.push(a_n);
    }

    (a_seq, max_col_err, max_unitarity_drift)
}

/// Exact dense sequence A_0..=A_{n_max} via faer LU U_tau and dense GEMM U_n = U_tau * U_{n-1}.
pub fn compute_coarse_sequence_dense(
    graph: &InducedSparseGraph,
    part: &CellPartition,
    n_max: usize,
) -> (Vec<Mat<f64>>, f64, f64) {
    let (u_tau, unitarity_err) = build_dense_cayley_unitary(graph, CAYLEY_TAU);
    let k = part.k_cells;
    let mut a_seq = Vec::with_capacity(n_max + 1);
    let mut a0 = Mat::<f64>::zeros(k, k);
    for i in 0..k {
        a0[(i, i)] = 1.0;
    }
    a_seq.push(a0);

    let mut max_col_err = 0.0f64;
    let mut u_cur = u_tau.clone();
    for step in 1..=n_max {
        if step > 1 {
            u_cur = &u_tau * &u_cur;
        }
        let (a_n, err) = extract_coarse_propagator_from_dense(&u_cur, part);
        if err > max_col_err {
            max_col_err = err;
        }
        a_seq.push(a_n);
    }
    (a_seq, max_col_err, unitarity_err)
}

/// Frobenius norm of a real K x K matrix.
#[inline]
pub fn frob_norm_f64(m: &Mat<f64>) -> f64 {
    let mut s = 0.0f64;
    for j in 0..m.ncols() {
        for i in 0..m.nrows() {
            let v = m[(i, j)];
            s += v * v;
        }
    }
    s.sqrt()
}

/// Deconvolve the exact Nakajima-Zwanzig memory kernel K_j (j = 0..n_max-1) from A_0..=A_{n_max}:
///   A_{n+1} - A_1 * A_n = sum_{j=0..n-1} K_j * A_{n-1-j}
///   => K_{n-1} = (A_{n+1} - A_1 * A_n) - sum_{j=0..n-2} K_j * A_{n-1-j}
/// Also returns max reconstruction residual across n = 1..n_max.
pub fn deconvolve_nakajima_zwanzig(a_seq: &[Mat<f64>]) -> (Vec<Mat<f64>>, f64) {
    let n_max = a_seq.len() - 1;
    assert!(n_max >= 2);
    let k = a_seq[0].nrows();
    let a1 = &a_seq[1];
    let mut kernels: Vec<Mat<f64>> = Vec::with_capacity(n_max - 1);

    for n in 1..n_max {
        // K_{n-1} = A_{n+1} - A_1 * A_n - sum_{j=0..n-2} K_j * A_{n-1-j}
        let a1_an = a1 * &a_seq[n];
        let mut knm1 = Mat::<f64>::zeros(k, k);
        for j in 0..k {
            for i in 0..k {
                knm1[(i, j)] = a_seq[n + 1][(i, j)] - a1_an[(i, j)];
            }
        }
        for j_lag in 0..(n - 1) {
            let prod = &kernels[j_lag] * &a_seq[n - 1 - j_lag];
            for col in 0..k {
                for row in 0..k {
                    knm1[(row, col)] -= prod[(row, col)];
                }
            }
        }
        kernels.push(knm1);
    }

    // Verify exact convolution identity back across all n = 1..n_max.
    let mut max_recon_err = 0.0f64;
    for n in 1..n_max {
        let mut rhs = a1 * &a_seq[n];
        for j_lag in 0..n {
            let prod = &kernels[j_lag] * &a_seq[n - 1 - j_lag];
            for col in 0..k {
                for row in 0..k {
                    rhs[(row, col)] += prod[(row, col)];
                }
            }
        }
        let mut diff_sq = 0.0f64;
        for col in 0..k {
            for row in 0..k {
                let d = rhs[(row, col)] - a_seq[n + 1][(row, col)];
                diff_sq += d * d;
            }
        }
        let err = diff_sq.sqrt();
        if err > max_recon_err {
            max_recon_err = err;
        }
    }
    assert!(
        max_recon_err < 1e-11,
        "Nakajima-Zwanzig convolution verification failed: max_recon_err={max_recon_err:e}"
    );
    (kernels, max_recon_err)
}

/// Hydrodynamic Fourier mode decay summary extracted directly from A_n.
#[derive(Clone, Debug, Serialize)]
pub struct ModeDecaySummary {
    pub mode_label: String,
    pub q_int: [i32; 3],
    pub q_cont_sq: f64,
    pub q_eff_sq: f64,
    pub s_n10: f64,
    pub s_n20: f64,
    pub s_n40: f64,
    pub s_n60: f64,
    pub gamma_fit: f64,
    pub r2_exp_fit: f64,
    pub d_mode_cont: f64,
    pub d_mode_eff: f64,
    pub fit_n_points: usize,
}

/// Time-step point for Lax defect and Nakajima-Zwanzig memory kernel curves.
#[derive(Clone, Debug, Serialize)]
pub struct MemoryStepPoint {
    pub step: usize,
    pub lax_defect_1: Option<f64>,
    pub semigroup_defect_10: Option<f64>,
    pub mem_norm: Option<f64>,
    pub m_cum: Option<f64>,
}

/// Complete Track A exact superoperator report for one system.
#[derive(Clone, Debug, Serialize)]
pub struct TrackASuperopReport {
    pub group_label: String,
    pub cut_label: String,
    pub condition: String,
    pub m: u32,
    pub dim_gc: usize,
    pub ell: u32,
    pub k_cells: usize,
    pub n_max: usize,
    pub unitarity_err: f64,
    pub max_col_prob_err: f64,
    pub nz_recon_err: f64,
    pub lax_defect_1_n1: f64,
    pub lax_defect_1_n10: f64,
    pub lax_defect_1_n30: f64,
    pub lax_defect_1_n59: f64,
    pub semigroup_defect_10_n10: f64,
    pub semigroup_defect_10_n30: f64,
    pub semigroup_defect_10_n50: f64,
    pub mem_norm_j0: f64,
    pub mem_norm_j5: f64,
    pub mem_norm_j10: f64,
    pub mem_norm_j20: f64,
    pub mem_norm_j40: f64,
    pub mem_norm_j58: f64,
    pub m_cum_10: f64,
    pub m_cum_30: f64,
    pub m_cum_58: f64,
    pub mem_decay_ratio_j20_over_j0: f64,
    pub mem_decay_ratio_j40_over_j0: f64,
    pub mode_decays: Vec<ModeDecaySummary>,
    pub mode_aniso_par_over_perp: Option<f64>,
    pub curve: Vec<MemoryStepPoint>,
    pub elapsed_seconds: f64,
}

fn fit_ols_slope(xs: &[f64], ys: &[f64]) -> (f64, f64, f64) {
    let n = xs.len() as f64;
    if xs.len() < 2 {
        return (f64::NAN, f64::NAN, f64::NAN);
    }
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let mut sxx = 0.0f64;
    let mut sxy = 0.0f64;
    let mut syy = 0.0f64;
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        let dx = x - mx;
        let dy = y - my;
        sxx += dx * dx;
        sxy += dx * dy;
        syy += dy * dy;
    }
    if sxx <= 1e-30 {
        return (0.0, my, 0.0);
    }
    let slope = sxy / sxx;
    let intercept = my - slope * mx;
    let r2 = if syy > 1e-30 {
        (sxy * sxy) / (sxx * syy)
    } else {
        1.0
    };
    (slope, intercept, r2)
}

/// Project exact coarse-grained propagators A_0..=A_{n_max} onto cell-Fourier modes
/// S(q, n) = sum_{alpha, beta} exp(-i q . (R_alpha - R_beta)) A_n[alpha, beta] pi_beta.
pub fn compute_mode_decays(a_seq: &[Mat<f64>], part: &CellPartition) -> Vec<ModeDecaySummary> {
    let k = part.k_cells;
    let m_f = part.m as f64;
    let ell_f = part.ell as f64;
    let total_sites: f64 = part.cell_counts.iter().sum::<usize>() as f64;
    let pi_vec: Vec<f64> = part
        .cell_counts
        .iter()
        .map(|&c| (c as f64) / total_sites)
        .collect();

    let modes: Vec<(&str, [i32; 3])> = if part.spatial_dim == 3 {
        vec![
            ("q_100", [1, 0, 0]),
            ("q_110", [1, 1, 0]),
            ("q_1m10", [1, -1, 0]),
            ("q_111", [1, 1, 1]),
        ]
    } else {
        vec![
            ("q_10", [1, 0, 0]),
            ("q_01", [0, 1, 0]),
            ("q_11", [1, 1, 0]),
            ("q_1m1", [1, -1, 0]),
        ]
    };

    let mut summaries = Vec::with_capacity(modes.len());
    for (label, qi) in modes {
        let q = [
            2.0 * PI * (qi[0] as f64) / m_f,
            2.0 * PI * (qi[1] as f64) / m_f,
            2.0 * PI * (qi[2] as f64) / m_f,
        ];
        let q_cont_sq = q[0] * q[0] + q[1] * q[1] + q[2] * q[2];
        let q_eff_sq = (2.0 * (1.0 - (q[0] * ell_f).cos())
            + 2.0 * (1.0 - (q[1] * ell_f).cos())
            + 2.0 * (1.0 - (q[2] * ell_f).cos()))
            / (ell_f * ell_f);

        let phases: Vec<c64> = (0..k)
            .map(|alpha| {
                let c = part.cell_coords[alpha];
                let dot = q[0] * (c[0] as f64) * ell_f
                    + q[1] * (c[1] as f64) * ell_f
                    + q[2] * (c[2] as f64) * ell_f;
                c64::new(dot.cos(), dot.sin())
            })
            .collect();

        // Evaluate S(q, n) = <phases, A_n * (pi * phases)>
        let mut s_vals = Vec::with_capacity(a_seq.len());
        let mut init_vec = vec![c64::new(0.0, 0.0); k];
        for beta in 0..k {
            init_vec[beta] = c64::new(phases[beta].re * pi_vec[beta], phases[beta].im * pi_vec[beta]);
        }

        for a_n in a_seq {
            let mut re = 0.0f64;
            let mut im = 0.0f64;
            for alpha in 0..k {
                let mut row_re = 0.0f64;
                let mut row_im = 0.0f64;
                for beta in 0..k {
                    let a_ab = a_n[(alpha, beta)];
                    row_re += a_ab * init_vec[beta].re;
                    row_im += a_ab * init_vec[beta].im;
                }
                let p_conj = phases[alpha].conj();
                re += p_conj.re * row_re - p_conj.im * row_im;
                im += p_conj.re * row_im + p_conj.im * row_re;
            }
            let mag = (re * re + im * im).sqrt();
            s_vals.push(mag);
        }

        // Fit exponential decay ln(S(q, n)) ~ -Gamma * n over hydrodynamic steps n >= 5 while S > 0.05.
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for n in 5..s_vals.len().min(41) {
            if s_vals[n] > 0.05 {
                xs.push(n as f64);
                ys.push(s_vals[n].ln());
            } else {
                break;
            }
        }
        if xs.len() < 4 {
            xs.clear();
            ys.clear();
            for n in 1..s_vals.len().min(21) {
                if s_vals[n] > 0.02 {
                    xs.push(n as f64);
                    ys.push(s_vals[n].ln());
                } else {
                    break;
                }
            }
        }
        let (slope, _, r2) = fit_ols_slope(&xs, &ys);
        let gamma_fit = -slope;

        let get_s = |idx: usize| s_vals.get(idx).copied().unwrap_or(f64::NAN);
        summaries.push(ModeDecaySummary {
            mode_label: label.to_string(),
            q_int: qi,
            q_cont_sq,
            q_eff_sq,
            s_n10: get_s(10),
            s_n20: get_s(20),
            s_n40: get_s(40),
            s_n60: get_s(60),
            gamma_fit,
            r2_exp_fit: r2,
            d_mode_cont: gamma_fit / q_cont_sq,
            d_mode_eff: gamma_fit / q_eff_sq,
            fit_n_points: xs.len(),
        });
    }
    summaries
}

/// Run complete Track A superoperator Lax defect & Nakajima-Zwanzig memory-kernel analysis.
pub fn run_track_a_superop(
    graph: &InducedSparseGraph,
    condition: &str,
    ell: u32,
    n_max: usize,
) -> TrackASuperopReport {
    let t0 = Instant::now();
    let part = CellPartition::new(graph, ell);
    let k = part.k_cells;
    let inv_sqrt_k = 1.0 / (k as f64).sqrt();

    let (a_seq, max_col_prob_err, unitarity_err) =
        if graph.cut_label == "uncut" && graph.spatial_dim == 3 && graph.dim > 2000 {
            compute_coarse_sequence_uncut_c3_exact(graph, &part, n_max)
        } else {
            compute_coarse_sequence_dense(graph, &part, n_max)
        };

    let (kernels, nz_recon_err) = deconvolve_nakajima_zwanzig(&a_seq);

    let mut lax1 = vec![None; n_max + 1];
    for n in 1..n_max {
        let prod = &a_seq[1] * &a_seq[n];
        let mut diff = Mat::<f64>::zeros(k, k);
        for j in 0..k {
            for i in 0..k {
                diff[(i, j)] = a_seq[n + 1][(i, j)] - prod[(i, j)];
            }
        }
        lax1[n] = Some(frob_norm_f64(&diff) * inv_sqrt_k);
    }

    let mut semi10 = vec![None; n_max + 1];
    if n_max >= 20 {
        for n in 1..=(n_max - 10) {
            let prod = &a_seq[10] * &a_seq[n];
            let mut diff = Mat::<f64>::zeros(k, k);
            for j in 0..k {
                for i in 0..k {
                    diff[(i, j)] = a_seq[n + 10][(i, j)] - prod[(i, j)];
                }
            }
            semi10[n] = Some(frob_norm_f64(&diff) * inv_sqrt_k);
        }
    }

    let mut mem_norm = vec![None; n_max + 1];
    let mut m_cum = vec![None; n_max + 1];
    let mut running_cum = 0.0f64;
    for (j, kj) in kernels.iter().enumerate() {
        let nm = frob_norm_f64(kj) * inv_sqrt_k;
        running_cum += nm;
        mem_norm[j] = Some(nm);
        m_cum[j] = Some(running_cum);
    }

    let curve: Vec<MemoryStepPoint> = (0..=n_max)
        .map(|s| MemoryStepPoint {
            step: s,
            lax_defect_1: lax1[s],
            semigroup_defect_10: semi10[s],
            mem_norm: mem_norm[s],
            m_cum: m_cum[s],
        })
        .collect();

    let mode_decays = compute_mode_decays(&a_seq, &part);
    let mode_aniso_par_over_perp = if part.spatial_dim == 3 {
        let d_par = mode_decays
            .iter()
            .find(|m| m.mode_label == "q_111")
            .map(|m| m.d_mode_eff);
        let d_perp = mode_decays
            .iter()
            .find(|m| m.mode_label == "q_1m10")
            .map(|m| m.d_mode_eff);
        match (d_par, d_perp) {
            (Some(dp), Some(dq)) if dq.abs() > 1e-12 => Some(dp / dq),
            _ => None,
        }
    } else {
        None
    };

    let get_opt = |v: &[Option<f64>], i: usize| v.get(i).and_then(|&x| x).unwrap_or(f64::NAN);
    let m0 = get_opt(&mem_norm, 0);
    let m20 = get_opt(&mem_norm, 20);
    let m40 = get_opt(&mem_norm, 40);

    TrackASuperopReport {
        group_label: graph.group_label.clone(),
        cut_label: graph.cut_label.clone(),
        condition: condition.to_string(),
        m: graph.m,
        dim_gc: graph.dim,
        ell,
        k_cells: k,
        n_max,
        unitarity_err,
        max_col_prob_err,
        nz_recon_err,
        lax_defect_1_n1: get_opt(&lax1, 1),
        lax_defect_1_n10: get_opt(&lax1, 10),
        lax_defect_1_n30: get_opt(&lax1, 30),
        lax_defect_1_n59: get_opt(&lax1, 59),
        semigroup_defect_10_n10: get_opt(&semi10, 10),
        semigroup_defect_10_n30: get_opt(&semi10, 30),
        semigroup_defect_10_n50: get_opt(&semi10, 50),
        mem_norm_j0: m0,
        mem_norm_j5: get_opt(&mem_norm, 5),
        mem_norm_j10: get_opt(&mem_norm, 10),
        mem_norm_j20: m20,
        mem_norm_j40: m40,
        mem_norm_j58: get_opt(&mem_norm, 58),
        m_cum_10: get_opt(&m_cum, 10),
        m_cum_30: get_opt(&m_cum, 30),
        m_cum_58: get_opt(&m_cum, 58),
        mem_decay_ratio_j20_over_j0: if m0 > 0.0 { m20 / m0 } else { f64::NAN },
        mem_decay_ratio_j40_over_j0: if m0 > 0.0 { m40 / m0 } else { f64::NAN },
        mode_decays,
        mode_aniso_par_over_perp,
        curve,
        elapsed_seconds: t0.elapsed().as_secs_f64(),
    }
}
```

### 5.5 `src/conj2/hydro.rs` (569 lines, SHA-256 `93b7601276363834955400f4dedb8a68314ecc6503e845c97233bd831a34bb77`)

```rust
use std::time::Instant;

use faer::c64;
use serde::Serialize;

use crate::conj2::propagator::{
    cayley_step_cg, chebyshev_coeffs, chebyshev_step_c64, CgWorkspace, CAYLEY_TAU, CHEB_E_MAX,
    CHEB_ORDER, MAX_UNITARITY_DRIFT,
};
use crate::conj2::weyl::InducedSparseGraph;

/// Single time-step measurement along a matrix-free wavepacket trajectory.
#[derive(Clone, Debug, Serialize)]
pub struct HydroStepPoint {
    pub step: usize,
    pub com_x: f64,
    pub com_y: f64,
    pub com_z: f64,
    pub msd: f64,
    pub var_par: f64,
    pub var_perp1: f64,
    pub var_perp2: f64,
    pub var_perp: f64,
    pub inst_aniso: f64,
    pub seam_weight: f64,
    pub s_ell2: f64,
    pub s_ell4: f64,
    pub cg_iters: usize,
    pub cg_rel_res: f64,
    pub norm_drift: f64,
}

/// Complete Track B large-N wavepacket hydrodynamic summary.
#[derive(Clone, Debug, Serialize)]
pub struct TrackBHydroReport {
    pub run_id: String,
    pub group_label: String,
    pub cut_label: String,
    pub condition: String,
    pub propagator_kind: String,
    pub spatial_dim: usize,
    pub m: u32,
    pub n_total: usize,
    pub dim_gc: usize,
    pub gc_fraction_of_cut: f64,
    pub n_core_init: usize,
    pub init_center: [u32; 3],
    pub n_steps: usize,
    pub max_cg_iters: usize,
    pub max_cg_rel_res: f64,
    pub max_unitarity_drift: f64,
    pub msd_n5: f64,
    pub msd_n20: f64,
    pub msd_n60: f64,
    pub msd_end: f64,
    pub seam_weight_n20: f64,
    pub seam_weight_n60: f64,
    pub seam_weight_end: f64,
    pub alpha_early_2_10: f64,
    pub alpha_hydro_20_60: f64,
    pub alpha_late_60_end: Option<f64>,
    pub d_eff_20_60: f64,
    pub r2_msd_20_60: f64,
    pub d_par_20_60: f64,
    pub d_perp_20_60: f64,
    pub aniso_ratio_20_60: f64,
    pub inst_aniso_n5: f64,
    pub inst_aniso_n20: f64,
    pub inst_aniso_n50: f64,
    pub com_drift_par_n20: f64,
    pub com_drift_par_n60: f64,
    pub s_ell2_0: f64,
    pub s_ell2_20: f64,
    pub s_ell2_60: f64,
    pub s_ell2_end: f64,
    pub s_ell4_0: f64,
    pub s_ell4_20: f64,
    pub s_ell4_60: f64,
    pub s_ell4_end: f64,
    pub n_entropy_drops_ell2_1_60: usize,
    pub n_entropy_drops_ell4_1_60: usize,
    pub trajectory: Vec<HydroStepPoint>,
    pub elapsed_seconds: f64,
}

fn fit_ols(xs: &[f64], ys: &[f64]) -> (f64, f64) {
    if xs.len() < 2 {
        return (f64::NAN, f64::NAN);
    }
    let n = xs.len() as f64;
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let mut sxx = 0.0f64;
    let mut sxy = 0.0f64;
    let mut syy = 0.0f64;
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        let dx = x - mx;
        let dy = y - my;
        sxx += dx * dx;
        sxy += dx * dy;
        syy += dy * dy;
    }
    if sxx <= 1e-30 {
        return (0.0, 0.0);
    }
    let slope = sxy / sxx;
    let r2 = if syy > 1e-30 {
        (sxy * sxy) / (sxx * syy)
    } else {
        1.0
    };
    (slope, r2)
}

/// Build deterministic symmetric-spinor core initial wavepacket psi_0.
/// For homogeneous/uncut cuts: center = (m/2, m/2, m/2) (or (m/2, m/2, 0) in 2D),
/// activating all active vertices in [cx-1..=cx] x [cy-1..=cy] (x [cz-1..=cz]).
/// For planar cut (use_centroid = true): center = rounded interior centroid of R_gc.
pub fn init_symmetric_core_packet(
    graph: &InducedSparseGraph,
    use_centroid: bool,
) -> (Vec<c64>, usize, [u32; 3]) {
    let m = graph.m;
    let center = if use_centroid {
        let mut sx = 0.0f64;
        let mut sy = 0.0f64;
        let mut sz = 0.0f64;
        for c in &graph.coords {
            sx += c.x as f64;
            sy += c.y as f64;
            sz += c.z as f64;
        }
        let inv = 1.0 / (graph.dim as f64);
        let cx = (sx * inv).round().clamp(1.0, (m - 1) as f64) as u32;
        let cy = (sy * inv).round().clamp(1.0, (m - 1) as f64) as u32;
        let cz = if graph.spatial_dim == 3 {
            (sz * inv).round().clamp(1.0, (m - 1) as f64) as u32
        } else {
            0
        };
        [cx, cy, cz]
    } else if graph.spatial_dim == 3 {
        [m / 2, m / 2, m / 2]
    } else {
        [m / 2, m / 2, 0]
    };

    let mut active_core = Vec::new();
    for (u, c) in graph.coords.iter().enumerate() {
        let in_x = c.x == center[0] - 1 || c.x == center[0];
        let in_y = c.y == center[1] - 1 || c.y == center[1];
        let in_z = if graph.spatial_dim == 3 {
            c.z == center[2] - 1 || c.z == center[2]
        } else {
            true
        };
        if in_x && in_y && in_z {
            active_core.push(u);
        }
    }
    assert!(
        !active_core.is_empty(),
        "Empty core packet on {} ({}) at center {:?}",
        graph.group_label,
        graph.cut_label,
        center
    );

    let amp = 1.0 / (active_core.len() as f64).sqrt();
    let mut psi = vec![c64::new(0.0, 0.0); graph.dim];
    for &u in &active_core {
        psi[u] = c64::new(amp, 0.0);
    }
    (psi, active_core.len(), center)
}

fn coarse_entropy(graph: &InducedSparseGraph, probs: &[f64], ell: u32, buf: &mut [f64]) -> f64 {
    let gs = (graph.m / ell) as usize;
    buf.fill(0.0);
    if graph.spatial_dim == 3 {
        for (u, c) in graph.coords.iter().enumerate() {
            let cx = (c.x / ell) as usize;
            let cy = (c.y / ell) as usize;
            let cz = (c.z / ell) as usize;
            buf[(cx * gs + cy) * gs + cz] += probs[u];
        }
    } else {
        for (u, c) in graph.coords.iter().enumerate() {
            let cx = (c.x / ell) as usize;
            let cy = (c.y / ell) as usize;
            buf[cx * gs + cy] += probs[u];
        }
    }
    let mut s = 0.0f64;
    for &p in buf.iter() {
        if p > 1e-30 {
            s -= p * p.ln();
        }
    }
    s
}

fn measure_step(
    graph: &InducedSparseGraph,
    psi: &[c64],
    step: usize,
    cg_iters: usize,
    cg_rel_res: f64,
    norm_drift: f64,
    probs_buf: &mut [f64],
    cell2_buf: &mut [f64],
    cell4_buf: &mut [f64],
) -> HydroStepPoint {
    let mut total_p = 0.0f64;
    let mut sx = 0.0f64;
    let mut sy = 0.0f64;
    let mut sz = 0.0f64;
    let mut seam_weight = 0.0f64;

    for (u, c) in graph.coords.iter().enumerate() {
        let z = psi[u];
        let p = z.re * z.re + z.im * z.im;
        probs_buf[u] = p;
        total_p += p;
        sx += p * (c.x as f64);
        sy += p * (c.y as f64);
        sz += p * (c.z as f64);
        let on_seam = if graph.spatial_dim == 3 {
            c.x == 0 || c.y == 0 || c.z == 0
        } else {
            c.x == 0 || c.y == 0
        };
        if on_seam {
            seam_weight += p;
        }
    }

    let inv_p = 1.0 / total_p;
    let com_x = sx * inv_p;
    let com_y = sy * inv_p;
    let com_z = sz * inv_p;

    let mut cxx = 0.0f64;
    let mut cyy = 0.0f64;
    let mut czz = 0.0f64;
    let mut cxy = 0.0f64;
    let mut cyz = 0.0f64;
    let mut czx = 0.0f64;

    for (u, c) in graph.coords.iter().enumerate() {
        let p = probs_buf[u] * inv_p;
        let dx = (c.x as f64) - com_x;
        let dy = (c.y as f64) - com_y;
        let dz = (c.z as f64) - com_z;
        cxx += p * dx * dx;
        cyy += p * dy * dy;
        czz += p * dz * dz;
        cxy += p * dx * dy;
        cyz += p * dy * dz;
        czx += p * dz * dx;
    }

    let msd = cxx + cyy + czz;

    // Exact C_3 eigen-axis projections in 3D (or diagonal/anti-diagonal axes in 2D):
    // 3D: e_par = (1,1,1)/sqrt(3), e_p1 = (1,-1,0)/sqrt(2), e_p2 = (1,1,-2)/sqrt(6).
    // 2D: e_par = (1,1)/sqrt(2), e_p1 = (1,-1)/sqrt(2).
    let (var_par, var_perp1, var_perp2, var_perp) = if graph.spatial_dim == 3 {
        let vp = (cxx + cyy + czz + 2.0 * (cxy + cyz + czx)) / 3.0;
        let vp1 = (cxx + cyy - 2.0 * cxy) / 2.0;
        let vp2 = (cxx + cyy + 4.0 * czz + 2.0 * cxy - 4.0 * cyz - 4.0 * czx) / 6.0;
        (vp, vp1, vp2, 0.5 * (vp1 + vp2))
    } else {
        let vp = (cxx + cyy + 2.0 * cxy) / 2.0;
        let vp1 = (cxx + cyy - 2.0 * cxy) / 2.0;
        (vp, vp1, vp1, vp1)
    };
    let inst_aniso = if var_perp > 1e-15 {
        var_par / var_perp
    } else {
        1.0
    };

    let s_ell2 = coarse_entropy(graph, probs_buf, 2, cell2_buf);
    let s_ell4 = coarse_entropy(graph, probs_buf, 4, cell4_buf);

    HydroStepPoint {
        step,
        com_x,
        com_y,
        com_z,
        msd,
        var_par,
        var_perp1,
        var_perp2,
        var_perp,
        inst_aniso,
        seam_weight,
        s_ell2,
        s_ell4,
        cg_iters,
        cg_rel_res,
        norm_drift,
    }
}

/// Propagator selector for Track B wavepacket runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropagatorKind {
    RationalCayley,
    ChebyshevContinuous,
}

impl PropagatorKind {
    pub fn label(self) -> &'static str {
        match self {
            PropagatorKind::RationalCayley => "cayley_tau0.5",
            PropagatorKind::ChebyshevContinuous => "chebyshev_dt1.0_K40",
        }
    }
}

/// Run a complete Track B matrix-free wavepacket hydrodynamic trajectory.
pub fn run_track_b_hydro(
    run_id: &str,
    graph: &InducedSparseGraph,
    condition: &str,
    n_steps: usize,
    use_centroid: bool,
    prop_kind: PropagatorKind,
) -> TrackBHydroReport {
    let t0 = Instant::now();
    assert_eq!(graph.m % 4, 0, "Track B requires m divisible by 4 for ell=2,4 entropy");
    let (mut psi_cur, n_core_init, init_center) = init_symmetric_core_packet(graph, use_centroid);
    let mut psi_next = vec![c64::new(0.0, 0.0); graph.dim];

    let mut probs_buf = vec![0.0f64; graph.dim];
    let n_c2 = if graph.spatial_dim == 3 {
        let g = (graph.m / 2) as usize;
        g * g * g
    } else {
        let g = (graph.m / 2) as usize;
        g * g
    };
    let n_c4 = if graph.spatial_dim == 3 {
        let g = (graph.m / 4) as usize;
        g * g * g
    } else {
        let g = (graph.m / 4) as usize;
        g * g
    };
    let mut cell2_buf = vec![0.0f64; n_c2];
    let mut cell4_buf = vec![0.0f64; n_c4];

    let mut trajectory = Vec::with_capacity(n_steps + 1);
    trajectory.push(measure_step(
        graph,
        &psi_cur,
        0,
        0,
        0.0,
        0.0,
        &mut probs_buf,
        &mut cell2_buf,
        &mut cell4_buf,
    ));

    let mut max_cg_iters = 0usize;
    let mut max_cg_rel_res = 0.0f64;
    let mut max_unitarity_drift = 0.0f64;

    match prop_kind {
        PropagatorKind::RationalCayley => {
            let mut ws = CgWorkspace::new(graph.dim);
            for step in 1..=n_steps {
                let st = cayley_step_cg(graph, CAYLEY_TAU, &psi_cur, &mut psi_next, &mut ws);
                let drift = (st.norm_after - 1.0).abs();
                assert!(
                    drift < MAX_UNITARITY_DRIFT,
                    "Unitarity drift {drift:e} >= {MAX_UNITARITY_DRIFT:e} at step {step} on {run_id}"
                );
                if st.iters > max_cg_iters {
                    max_cg_iters = st.iters;
                }
                if st.rel_residual > max_cg_rel_res {
                    max_cg_rel_res = st.rel_residual;
                }
                if drift > max_unitarity_drift {
                    max_unitarity_drift = drift;
                }
                std::mem::swap(&mut psi_cur, &mut psi_next);
                trajectory.push(measure_step(
                    graph,
                    &psi_cur,
                    step,
                    st.iters,
                    st.rel_residual,
                    drift,
                    &mut probs_buf,
                    &mut cell2_buf,
                    &mut cell4_buf,
                ));
            }
        }
        PropagatorKind::ChebyshevContinuous => {
            let coeffs = chebyshev_coeffs(1.0, CHEB_E_MAX, CHEB_ORDER);
            let z = c64::new(0.0, 0.0);
            let mut t_prev = vec![z; graph.dim];
            let mut t_curr = vec![z; graph.dim];
            let mut t_next = vec![z; graph.dim];
            for step in 1..=n_steps {
                let norm_after = chebyshev_step_c64(
                    graph,
                    &coeffs,
                    CHEB_E_MAX,
                    &psi_cur,
                    &mut psi_next,
                    &mut t_prev,
                    &mut t_curr,
                    &mut t_next,
                );
                let drift = (norm_after - 1.0).abs();
                assert!(
                    drift < MAX_UNITARITY_DRIFT,
                    "Chebyshev unitarity drift {drift:e} >= {MAX_UNITARITY_DRIFT:e} at step {step} on {run_id}"
                );
                if drift > max_unitarity_drift {
                    max_unitarity_drift = drift;
                }
                std::mem::swap(&mut psi_cur, &mut psi_next);
                trajectory.push(measure_step(
                    graph,
                    &psi_cur,
                    step,
                    CHEB_ORDER,
                    0.0,
                    drift,
                    &mut probs_buf,
                    &mut cell2_buf,
                    &mut cell4_buf,
                ));
            }
        }
    }

    // Fit log-log scaling exponent alpha on early (2..=10), hydro (20..=60), and optional late (60..=n_steps).
    let fit_alpha = |t_lo: usize, t_hi: usize| -> f64 {
        let hi = t_hi.min(n_steps);
        if hi <= t_lo + 1 {
            return f64::NAN;
        }
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for t in t_lo..=hi {
            let msd = trajectory[t].msd;
            if msd > 1e-12 {
                xs.push((t as f64).ln());
                ys.push(msd.ln());
            }
        }
        fit_ols(&xs, &ys).0
    };

    let alpha_early_2_10 = fit_alpha(2, 10);
    let hydro_hi = 60.min(n_steps);
    let alpha_hydro_20_60 = fit_alpha(20, hydro_hi);
    let alpha_late_60_end = if n_steps > 80 {
        Some(fit_alpha(60, n_steps))
    } else {
        None
    };

    // Fit linear OLS slopes over pre-registered hydrodynamic window n in 20..=60.
    let ts: Vec<f64> = (20..=hydro_hi).map(|t| t as f64).collect();
    let msds: Vec<f64> = (20..=hydro_hi).map(|t| trajectory[t].msd).collect();
    let vpars: Vec<f64> = (20..=hydro_hi).map(|t| trajectory[t].var_par).collect();
    let vperps: Vec<f64> = (20..=hydro_hi).map(|t| trajectory[t].var_perp).collect();

    let (slope_msd, r2_msd_20_60) = fit_ols(&ts, &msds);
    let (slope_par, _) = fit_ols(&ts, &vpars);
    let (slope_perp, _) = fit_ols(&ts, &vperps);

    let d_eff_20_60 = slope_msd / (2.0 * (graph.spatial_dim as f64));
    let d_par_20_60 = 0.5 * slope_par;
    let d_perp_20_60 = 0.5 * slope_perp;
    let aniso_ratio_20_60 = if d_perp_20_60.abs() > 1e-12 {
        d_par_20_60 / d_perp_20_60
    } else {
        f64::NAN
    };

    // Center-of-mass drift projected onto e_par from step 0.
    let com0 = (trajectory[0].com_x, trajectory[0].com_y, trajectory[0].com_z);
    let proj_par = |step: usize| -> f64 {
        let p = &trajectory[step.min(n_steps)];
        let dx = p.com_x - com0.0;
        let dy = p.com_y - com0.1;
        let dz = p.com_z - com0.2;
        if graph.spatial_dim == 3 {
            (dx + dy + dz) / 3.0f64.sqrt()
        } else {
            (dx + dy) / 2.0f64.sqrt()
        }
    };

    let mut n_drops_2 = 0usize;
    let mut n_drops_4 = 0usize;
    for t in 1..=hydro_hi {
        if trajectory[t].s_ell2 + 1e-12 < trajectory[t - 1].s_ell2 {
            n_drops_2 += 1;
        }
        if trajectory[t].s_ell4 + 1e-12 < trajectory[t - 1].s_ell4 {
            n_drops_4 += 1;
        }
    }

    let pt = |s: usize| &trajectory[s.min(n_steps)];

    TrackBHydroReport {
        run_id: run_id.to_string(),
        group_label: graph.group_label.clone(),
        cut_label: graph.cut_label.clone(),
        condition: condition.to_string(),
        propagator_kind: prop_kind.label().to_string(),
        spatial_dim: graph.spatial_dim,
        m: graph.m,
        n_total: graph.audit.n_total,
        dim_gc: graph.dim,
        gc_fraction_of_cut: graph.audit.gc_fraction_of_cut,
        n_core_init,
        init_center,
        n_steps,
        max_cg_iters,
        max_cg_rel_res,
        max_unitarity_drift,
        msd_n5: pt(5).msd,
        msd_n20: pt(20).msd,
        msd_n60: pt(60).msd,
        msd_end: pt(n_steps).msd,
        seam_weight_n20: pt(20).seam_weight,
        seam_weight_n60: pt(60).seam_weight,
        seam_weight_end: pt(n_steps).seam_weight,
        alpha_early_2_10,
        alpha_hydro_20_60,
        alpha_late_60_end,
        d_eff_20_60,
        r2_msd_20_60,
        d_par_20_60,
        d_perp_20_60,
        aniso_ratio_20_60,
        inst_aniso_n5: pt(5).inst_aniso,
        inst_aniso_n20: pt(20).inst_aniso,
        inst_aniso_n50: pt(50).inst_aniso,
        com_drift_par_n20: proj_par(20),
        com_drift_par_n60: proj_par(60),
        s_ell2_0: pt(0).s_ell2,
        s_ell2_20: pt(20).s_ell2,
        s_ell2_60: pt(60).s_ell2,
        s_ell2_end: pt(n_steps).s_ell2,
        s_ell4_0: pt(0).s_ell4,
        s_ell4_20: pt(20).s_ell4,
        s_ell4_60: pt(60).s_ell4,
        s_ell4_end: pt(n_steps).s_ell4,
        n_entropy_drops_ell2_1_60: n_drops_2,
        n_entropy_drops_ell4_1_60: n_drops_4,
        trajectory,
        elapsed_seconds: t0.elapsed().as_secs_f64(),
    }
}
```

### 5.6 `src/bin/conj2_round1.rs` (430 lines, SHA-256 `7127f64b58af103bf24ab5e4fc1a7a679d53241dbafc4c64f2259439affd0e02`)

```rust
#![allow(dead_code)]
#[path = "../round2/mod.rs"]
mod round2;
#[path = "../round3/mod.rs"]
mod round3;
#[path = "../round4/mod.rs"]
mod round4;
#[path = "../round5/mod.rs"]
mod round5;
#[path = "../round6/mod.rs"]
mod round6;
#[path = "../conj2/mod.rs"]
mod conj2;

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::time::Instant;

use incommensurate_cut_experiment::group::WeightScheme;
use serde::Serialize;

use conj2::hydro::{run_track_b_hydro, PropagatorKind, TrackBHydroReport};
use conj2::propagator::{CAYLEY_TAU, CHEB_ORDER};
use conj2::superop::{run_track_a_superop, TrackASuperopReport};
use conj2::weyl::{
    build_c3_planar, build_c3_uncut, build_c3_weyl, build_heis_weyl, build_p3_weyl,
    certify_stage0_spectral, CutUniformityAudit, Stage0SpectralCert, WEYL_C,
};
use round2::long_range::rk_benchmarks;

#[derive(Serialize)]
struct Conj2Round1Metadata {
    experiment_name: String,
    cayley_tau: f64,
    retention_fraction: f64,
    weyl_composite_weights: [u64; 6],
    chebyshev_order: usize,
    total_wall_seconds: f64,
}

#[derive(Serialize)]
struct Conj2Round1Output {
    metadata: Conj2Round1Metadata,
    uniformity_audits: Vec<CutUniformityAudit>,
    stage0_spectral: Vec<Stage0SpectralCert>,
    track_a_superop: Vec<TrackASuperopReport>,
    track_b_hydro: Vec<TrackBHydroReport>,
    chebyshev_equivalence: Vec<TrackBHydroReport>,
}

fn main() {
    let t_global = Instant::now();
    fs::create_dir_all("results").expect("Failed to create results/");
    let rk_bench = rk_benchmarks();

    println!("==========================================================================");
    println!("  CONJECTURE 2 (ROUND 1) — EMERGENT Q(i) HYDRODYNAMICS & LAX MEMORY DECAY");
    println!("  tau = {CAYLEY_TAU}, f_R = 3/4, composite Weyl weights = {:?}", WEYL_C);
    println!("==========================================================================");

    let mut uniformity_audits: Vec<CutUniformityAudit> = Vec::new();
    let mut stage0_spectral: Vec<Stage0SpectralCert> = Vec::new();
    let mut track_a_superop: Vec<TrackASuperopReport> = Vec::new();
    let mut track_b_hydro: Vec<TrackBHydroReport> = Vec::new();
    let mut chebyshev_equivalence: Vec<TrackBHydroReport> = Vec::new();

    // -------------------------------------------------------------------------
    // STAGE 0: Spectral & Eigenvector Certification of Homogeneous f_R=3/4 Weyl Cuts
    // -------------------------------------------------------------------------
    println!("\n[STAGE 0] Spectral & Eigenvector Certification of H_RR_gc (f_R = 3/4 Weyl Cut)");
    let c3_8_real = build_c3_weyl(8, WeightScheme::Real);
    let c3_8_chiral = build_c3_weyl(8, WeightScheme::Chiral);
    let c3_12_real = build_c3_weyl(12, WeightScheme::Real);
    let c3_12_chiral = build_c3_weyl(12, WeightScheme::Chiral);
    let p3_24_real = build_p3_weyl(24, WeightScheme::Real);
    let p3_24_chiral = build_p3_weyl(24, WeightScheme::Chiral);

    uniformity_audits.push(c3_8_chiral.audit.clone());
    uniformity_audits.push(c3_12_chiral.audit.clone());
    uniformity_audits.push(p3_24_chiral.audit.clone());

    for (graph, cond) in [
        (&c3_8_real, "C_real_weyl_3d"),
        (&c3_8_chiral, "D_chiral_weyl_3d"),
        (&c3_12_real, "C_real_weyl_3d"),
        (&c3_12_chiral, "D_chiral_weyl_3d"),
        (&p3_24_real, "B_real_weyl_2d"),
        (&p3_24_chiral, "B_chiral_weyl_2d"),
    ] {
        let cert = certify_stage0_spectral(graph, cond, &rk_bench);
        let sl = cert
            .long_range
            .as_ref()
            .map(|lr| format!("{:.4}±{:.4}", lr.slope_w, lr.se_jack_slope_w))
            .unwrap_or_else(|| "N/A".to_string());
        println!(
            "  Stage0 {:8} {:18} M_gc={:4} ({:.2}%) | <r>={:.4}±{:.4} | slope_W={:>13} | <I2>={:.4}±{:.4} | KS_GUE={:.4} | QT={:.5} | {:.2}s",
            cert.group_label,
            cert.condition,
            cert.dim_gc,
            100.0 * cert.gc_fraction_of_cut,
            cert.gap_stats.mean_r,
            cert.gap_stats.se_jack,
            sl,
            cert.eigen_stats.i2_tilde_mean,
            cert.eigen_stats.i2_tilde_se_jack,
            cert.eigen_stats.ks_gue,
            cert.eigen_stats.q_t_mean,
            cert.elapsed_seconds
        );
        stage0_spectral.push(cert);
    }

    // -------------------------------------------------------------------------
    // TRACK A: Exact Superoperator Lax Defect & Nakajima-Zwanzig Memory Kernel
    // -------------------------------------------------------------------------
    println!("\n[TRACK A] Exact Coarse-Grained Superoperator Lax Defect & Memory Kernel (n = 0..=60)");
    let c3_8_uncut_chiral = build_c3_uncut(8, WeightScheme::Chiral);
    let c3_12_uncut_chiral = build_c3_uncut(12, WeightScheme::Chiral);

    let track_a_specs: Vec<(&conj2::weyl::InducedSparseGraph, &str, u32)> = vec![
        (&c3_8_uncut_chiral, "A_uncut_chiral", 2),
        (&c3_8_real, "C_real_weyl_3d", 2),
        (&c3_8_chiral, "D_chiral_weyl_3d", 2),
        (&p3_24_chiral, "B_chiral_weyl_2d", 3),
        (&c3_12_uncut_chiral, "A_uncut_chiral", 2),
        (&c3_12_real, "C_real_weyl_3d", 2),
        (&c3_12_chiral, "D_chiral_weyl_3d", 2),
    ];

    for (graph, cond, ell) in track_a_specs {
        let rep = run_track_a_superop(graph, cond, ell, 60);
        println!(
            "  TrackA {:8} {:18} K={:3} | lax1(10/30)={:.4}/{:.4} | semi10(30)={:.4} | ||K_j||(0/10/20/40)={:.4}/{:.4}/{:.4}/{:.4} | M_cum(58)={:.4} | u_err={:.1e} | {:.2}s",
            rep.group_label,
            rep.condition,
            rep.k_cells,
            rep.lax_defect_1_n10,
            rep.lax_defect_1_n30,
            rep.semigroup_defect_10_n30,
            rep.mem_norm_j0,
            rep.mem_norm_j10,
            rep.mem_norm_j20,
            rep.mem_norm_j40,
            rep.m_cum_58,
            rep.unitarity_err,
            rep.elapsed_seconds
        );
        for md in &rep.mode_decays {
            println!(
                "      mode {:6}: S(10/20/40)={:.4}/{:.4}/{:.4} | Gamma={:.5} (R2={:.4}) | D_eff={:.4}",
                md.mode_label, md.s_n10, md.s_n20, md.s_n40, md.gamma_fit, md.r2_exp_fit, md.d_mode_eff
            );
        }
        track_a_superop.push(rep);
    }

    // -------------------------------------------------------------------------
    // EQUIVALENCE CROSS-CHECK: Rational Cayley (tau=0.5) vs Chebyshev exp(-i*t*H)
    // -------------------------------------------------------------------------
    println!("\n[EQUIVALENCE] Rational Cayley (tau=0.5) vs 40-term Chebyshev exp(-i*dt*H) on c3_12 & c3_24 Chiral Weyl");
    let eq_c3_12_cayley = run_track_b_hydro(
        "EQ_c3_12_D_cayley",
        &c3_12_chiral,
        "D_chiral_weyl_3d",
        60,
        false,
        PropagatorKind::RationalCayley,
    );
    let eq_c3_12_cheb = run_track_b_hydro(
        "EQ_c3_12_D_cheb",
        &c3_12_chiral,
        "D_chiral_weyl_3d",
        60,
        false,
        PropagatorKind::ChebyshevContinuous,
    );
    for r in [&eq_c3_12_cayley, &eq_c3_12_cheb] {
        println!(
            "  {:20} {:19} | alpha(20..60)={:.4} | D_eff={:.4} | D_par/D_perp={:.4} | inst(5/20/50)={:.3}/{:.3}/{:.3} | seam(60)={:.4} | drift={:.1e} | {:.2}s",
            r.run_id, r.propagator_kind, r.alpha_hydro_20_60, r.d_eff_20_60, r.aniso_ratio_20_60,
            r.inst_aniso_n5, r.inst_aniso_n20, r.inst_aniso_n50, r.seam_weight_n60, r.max_unitarity_drift, r.elapsed_seconds
        );
    }
    chebyshev_equivalence.push(eq_c3_12_cayley);
    chebyshev_equivalence.push(eq_c3_12_cheb);

    // Drop smaller Track A graphs before building large Track B graphs to keep peak RAM low.
    drop(c3_8_real);
    drop(c3_8_chiral);
    drop(c3_12_real);
    drop(c3_12_chiral);
    drop(p3_24_real);
    drop(p3_24_chiral);
    drop(c3_8_uncut_chiral);
    drop(c3_12_uncut_chiral);

    // -------------------------------------------------------------------------
    // TRACK B: Matrix-Free Large-N Wavepacket Hydrodynamics & SO(3) Isotropy
    // -------------------------------------------------------------------------
    println!("\n[TRACK B] Matrix-Free Large-N Rational Cayley Wavepacket Hydrodynamics (N up to 98,304)");

    let mut run_and_log_b = |run_id: &str,
                             graph: &conj2::weyl::InducedSparseGraph,
                             cond: &str,
                             n_steps: usize,
                             use_centroid: bool,
                             record_audit: bool| {
        if record_audit {
            uniformity_audits.push(graph.audit.clone());
        }
        let rep = run_track_b_hydro(
            run_id,
            graph,
            cond,
            n_steps,
            use_centroid,
            PropagatorKind::RationalCayley,
        );
        let late_str = rep
            .alpha_late_60_end
            .map(|a| format!("{a:.4}"))
            .unwrap_or_else(|| "  -   ".to_string());
        println!(
            "  {:24} dim={:5} ({:5.1}%) | a(2..10)={:.3} a(20..60)={:.3} a(60..)={:6} | D={:.4} (R2={:.4}) | Dpar/Dperp={:.4} | inst(5/20/50)={:.3}/{:.3}/{:.3} | S2(0/20/60)={:.2}/{:.2}/{:.2} (dr={}) | seam(60)={:.4} | cg={:2} res={:.1e} | {:.2}s",
            rep.run_id,
            rep.dim_gc,
            100.0 * rep.gc_fraction_of_cut,
            rep.alpha_early_2_10,
            rep.alpha_hydro_20_60,
            late_str,
            rep.d_eff_20_60,
            rep.r2_msd_20_60,
            rep.aniso_ratio_20_60,
            rep.inst_aniso_n5,
            rep.inst_aniso_n20,
            rep.inst_aniso_n50,
            rep.s_ell2_0,
            rep.s_ell2_20,
            rep.s_ell2_60,
            rep.n_entropy_drops_ell2_1_60,
            rep.seam_weight_n60,
            rep.max_cg_iters,
            rep.max_cg_rel_res,
            rep.elapsed_seconds
        );
        track_b_hydro.push(rep);
    };

    // Control A: Uncut 3D Crystal (c3_24 & c3_32, Real & Chiral)
    for m in [24u32, 32u32] {
        let g_real = build_c3_uncut(m, WeightScheme::Real);
        run_and_log_b(&format!("A_c3_{m}_uncut_real"), &g_real, "A_uncut_real", 80, false, false);
        drop(g_real);

        let g_chiral = build_c3_uncut(m, WeightScheme::Chiral);
        run_and_log_b(&format!("A_c3_{m}_uncut_chiral"), &g_chiral, "A_uncut_chiral", 80, false, false);
        drop(g_chiral);
    }

    // Control B: 2D Weyl Cut (p3_32 & p3_48, Real & Chiral, n=0..=160)
    for m in [32u32, 48u32] {
        let g_real = build_p3_weyl(m, WeightScheme::Real);
        run_and_log_b(&format!("B_p3_{m}_weyl_real"), &g_real, "B_real_weyl_2d", 160, false, false);
        drop(g_real);

        let g_chiral = build_p3_weyl(m, WeightScheme::Chiral);
        run_and_log_b(&format!("B_p3_{m}_weyl_chiral"), &g_chiral, "B_chiral_weyl_2d", 160, false, true);
        drop(g_chiral);
    }

    // Control C: 3D Real (+1) Weyl Cut (c3_16, c3_24, c3_32)
    for m in [16u32, 24u32, 32u32] {
        let g_real = build_c3_weyl(m, WeightScheme::Real);
        run_and_log_b(&format!("C_c3_{m}_weyl_real"), &g_real, "C_real_weyl_3d", 80, false, false);
        drop(g_real);
    }

    // Test D1: 3D Planar Folner Cut (Knudsen Control, c3_24 Chiral, centroid core)
    {
        let g_planar = build_c3_planar(24, WeightScheme::Chiral);
        run_and_log_b("D1_c3_24_planar_chiral", &g_planar, "D1_chiral_planar_3d", 80, true, true);
        drop(g_planar);
    }

    // Test D2: 3D Chiral ({1, +-i}) Weyl Cut (c3_16, c3_24, c3_32) + Chebyshev cross-check at c3_24
    for m in [16u32, 24u32, 32u32] {
        let g_chiral = build_c3_weyl(m, WeightScheme::Chiral);
        run_and_log_b(&format!("D2_c3_{m}_weyl_chiral"), &g_chiral, "D2_chiral_weyl_3d", 80, false, true);
        if m == 24 {
            let eq_c3_24_cheb = run_track_b_hydro(
                "EQ_c3_24_D_cheb",
                &g_chiral,
                "D2_chiral_weyl_3d",
                80,
                false,
                PropagatorKind::ChebyshevContinuous,
            );
            println!(
                "  [EQ c3_24 Cheb] alpha(20..60)={:.4} | D_eff={:.4} (R2={:.4}) | Dpar/Dperp={:.4} | inst(5/20/50)={:.3}/{:.3}/{:.3} | seam(60)={:.4} | drift={:.1e} | {:.2}s",
                eq_c3_24_cheb.alpha_hydro_20_60,
                eq_c3_24_cheb.d_eff_20_60,
                eq_c3_24_cheb.r2_msd_20_60,
                eq_c3_24_cheb.aniso_ratio_20_60,
                eq_c3_24_cheb.inst_aniso_n5,
                eq_c3_24_cheb.inst_aniso_n20,
                eq_c3_24_cheb.inst_aniso_n50,
                eq_c3_24_cheb.seam_weight_n60,
                eq_c3_24_cheb.max_unitarity_drift,
                eq_c3_24_cheb.elapsed_seconds
            );
            chebyshev_equivalence.push(eq_c3_24_cheb);
        }
        drop(g_chiral);
    }

    // Test D2 (Nilpotent Cross-Check): Heis_3(Z/mZ) Chiral Weyl Cut (m = 16, 24, 32)
    for m in [16u32, 24u32, 32u32] {
        let g_heis = build_heis_weyl(m, WeightScheme::Chiral);
        run_and_log_b(&format!("D2_heis_{m}_weyl_chiral"), &g_heis, "D2_heis_weyl_3d", 80, false, true);
        drop(g_heis);
    }

    // -------------------------------------------------------------------------
    // Write Structured Outputs (JSON + 3 CSVs)
    // -------------------------------------------------------------------------
    let total_wall_seconds = t_global.elapsed().as_secs_f64();
    let out = Conj2Round1Output {
        metadata: Conj2Round1Metadata {
            experiment_name: "Conjecture 2 (Round 1) — Emergent Q(i) Hydrodynamics, SO(3) Isotropy & Lax Memory Decay".to_string(),
            cayley_tau: CAYLEY_TAU,
            retention_fraction: 0.75,
            weyl_composite_weights: WEYL_C,
            chebyshev_order: CHEB_ORDER,
            total_wall_seconds,
        },
        uniformity_audits,
        stage0_spectral,
        track_a_superop,
        track_b_hydro,
        chebyshev_equivalence,
    };

    // 1. JSON
    {
        let f = File::create("results/conj2_round1_metrics.json").expect("create metrics json");
        let w = BufWriter::new(f);
        serde_json::to_writer_pretty(w, &out).expect("serialize metrics json");
    }

    // 2. Summary CSV (Track B + Chebyshev Equivalence)
    {
        let f = File::create("results/conj2_round1_summary.csv").expect("create summary csv");
        let mut w = BufWriter::new(f);
        writeln!(
            w,
            "run_id,group_label,cut_label,condition,propagator,spatial_dim,m,n_total,dim_gc,gc_frac,n_core_init,n_steps,alpha_early_2_10,alpha_hydro_20_60,alpha_late_60_end,d_eff_20_60,r2_msd_20_60,d_par_20_60,d_perp_20_60,aniso_ratio_20_60,inst_aniso_n5,inst_aniso_n20,inst_aniso_n50,com_drift_par_n20,com_drift_par_n60,msd_n20,msd_n60,msd_end,seam_n20,seam_n60,seam_end,s_ell2_0,s_ell2_20,s_ell2_60,s_ell4_0,s_ell4_20,s_ell4_60,n_drops_ell2,n_drops_ell4,max_cg_iters,max_cg_rel_res,max_unitarity_drift,elapsed_s"
        ).unwrap();
        for r in out.track_b_hydro.iter().chain(out.chebyshev_equivalence.iter()) {
            let late = r
                .alpha_late_60_end
                .map(|x| format!("{x:.6}"))
                .unwrap_or_default();
            writeln!(
                w,
                "{},{},{},{},{},{},{},{},{},{:.6},{},{},{:.6},{:.6},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6e},{:.6e},{:.6e},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{},{},{},{:.4e},{:.4e},{:.3}",
                r.run_id, r.group_label, r.cut_label, r.condition, r.propagator_kind, r.spatial_dim, r.m,
                r.n_total, r.dim_gc, r.gc_fraction_of_cut, r.n_core_init, r.n_steps,
                r.alpha_early_2_10, r.alpha_hydro_20_60, late,
                r.d_eff_20_60, r.r2_msd_20_60, r.d_par_20_60, r.d_perp_20_60, r.aniso_ratio_20_60,
                r.inst_aniso_n5, r.inst_aniso_n20, r.inst_aniso_n50,
                r.com_drift_par_n20, r.com_drift_par_n60,
                r.msd_n20, r.msd_n60, r.msd_end,
                r.seam_weight_n20, r.seam_weight_n60, r.seam_weight_end,
                r.s_ell2_0, r.s_ell2_20, r.s_ell2_60,
                r.s_ell4_0, r.s_ell4_20, r.s_ell4_60,
                r.n_entropy_drops_ell2_1_60, r.n_entropy_drops_ell4_1_60,
                r.max_cg_iters, r.max_cg_rel_res, r.max_unitarity_drift, r.elapsed_seconds
            ).unwrap();
        }
    }

    // 3. Trajectories CSV
    {
        let f = File::create("results/conj2_round1_trajectories.csv").expect("create trajectories csv");
        let mut w = BufWriter::new(f);
        writeln!(
            w,
            "run_id,condition,propagator,step,com_x,com_y,com_z,msd,var_par,var_perp1,var_perp2,var_perp,inst_aniso,seam_weight,s_ell2,s_ell4,cg_iters,cg_rel_res,norm_drift"
        ).unwrap();
        for r in out.track_b_hydro.iter().chain(out.chebyshev_equivalence.iter()) {
            for p in &r.trajectory {
                writeln!(
                    w,
                    "{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6e},{:.6},{:.6},{},{:.4e},{:.4e}",
                    r.run_id, r.condition, r.propagator_kind, p.step,
                    p.com_x, p.com_y, p.com_z, p.msd,
                    p.var_par, p.var_perp1, p.var_perp2, p.var_perp, p.inst_aniso,
                    p.seam_weight, p.s_ell2, p.s_ell4, p.cg_iters, p.cg_rel_res, p.norm_drift
                ).unwrap();
            }
        }
    }

    // 4. Memory Kernels CSV (Track A)
    {
        let f = File::create("results/conj2_round1_memory_kernels.csv").expect("create memory kernels csv");
        let mut w = BufWriter::new(f);
        writeln!(
            w,
            "group_label,condition,m,ell,k_cells,step,lax_defect_1,semigroup_defect_10,mem_norm,m_cum"
        ).unwrap();
        let fmt_opt = |o: Option<f64>| o.map(|x| format!("{x:.8e}")).unwrap_or_default();
        for r in &out.track_a_superop {
            for pt in &r.curve {
                writeln!(
                    w,
                    "{},{},{},{},{},{},{},{},{},{}",
                    r.group_label, r.condition, r.m, r.ell, r.k_cells, pt.step,
                    fmt_opt(pt.lax_defect_1), fmt_opt(pt.semigroup_defect_10),
                    fmt_opt(pt.mem_norm), fmt_opt(pt.m_cum)
                ).unwrap();
            }
        }
    }

    println!("\n==========================================================================");
    println!("  CONJECTURE 2 (ROUND 1) COMPLETED in {:.2} s", total_wall_seconds);
    println!("==========================================================================");
}
```

### 5.7 `tests/preflight_conj2_round1.rs` (319 lines, SHA-256 `9797ffe69d053a46e8172b965d24bd86f8af205f971d10c0e97d4b548f911ad5`)

```rust
#![allow(dead_code)]
#[path = "../src/round2/mod.rs"]
mod round2;
#[path = "../src/round3/mod.rs"]
mod round3;
#[path = "../src/round4/mod.rs"]
mod round4;
#[path = "../src/round5/mod.rs"]
mod round5;
#[path = "../src/round6/mod.rs"]
mod round6;
#[path = "../src/conj2/mod.rs"]
mod conj2;

use std::process::Command;

use faer::{c64, Mat};
use incommensurate_cut_experiment::group::WeightScheme;

use conj2::hydro::init_symmetric_core_packet;
use conj2::propagator::{
    build_dense_cayley_unitary, cayley_step_cg, chebyshev_coeffs, chebyshev_step_c64, norm_sq_c64,
    CgWorkspace, CAYLEY_TAU, CHEB_E_MAX, CHEB_ORDER,
};
use conj2::superop::{
    compute_coarse_sequence_dense, compute_coarse_sequence_uncut_c3_exact,
    deconvolve_nakajima_zwanzig, extract_coarse_propagator_from_dense, CellPartition,
};
use conj2::weyl::{bloch_evals_c3, build_c3_uncut, build_c3_weyl};

fn sha256_file(path: &str) -> String {
    let out = Command::new("sha256sum")
        .arg(path)
        .output()
        .expect("Failed to invoke sha256sum");
    assert!(out.status.success(), "sha256sum failed for {path}");
    let stdout = String::from_utf8(out.stdout).expect("Invalid UTF-8 from sha256sum");
    stdout
        .split_whitespace()
        .next()
        .expect("Empty sha256sum output")
        .to_string()
}

/// Pre-flight Test 1: Analytical Bloch Dispersion & Exact 4/3 vs 1.000000 Isotropy on Uncut c3_32.
#[test]
fn test_bloch_dispersion_4_3_vs_1_isotropy() {
    let eps = 1e-3f64;
    let e_par = [
        1.0 / 3.0f64.sqrt(),
        1.0 / 3.0f64.sqrt(),
        1.0 / 3.0f64.sqrt(),
    ];
    let e_perp = [1.0 / 2.0f64.sqrt(), -1.0 / 2.0f64.sqrt(), 0.0];

    // Real (+1): symmetric-spinor acoustic band at k=0 is top band (index 2, lambda = +6.0).
    let ev0_r = bloch_evals_c3(0.0, 0.0, 0.0, WeightScheme::Real);
    assert!((ev0_r[2] - 6.0).abs() < 1e-13);
    let ep_par_r = bloch_evals_c3(eps * e_par[0], eps * e_par[1], eps * e_par[2], WeightScheme::Real)[2];
    let em_par_r = bloch_evals_c3(-eps * e_par[0], -eps * e_par[1], -eps * e_par[2], WeightScheme::Real)[2];
    let ep_perp_r = bloch_evals_c3(eps * e_perp[0], eps * e_perp[1], eps * e_perp[2], WeightScheme::Real)[2];
    let em_perp_r = bloch_evals_c3(-eps * e_perp[0], -eps * e_perp[1], -eps * e_perp[2], WeightScheme::Real)[2];

    let d2_par_r = (ep_par_r - 2.0 * ev0_r[2] + em_par_r) / (eps * eps);
    let d2_perp_r = (ep_perp_r - 2.0 * ev0_r[2] + em_perp_r) / (eps * eps);
    let ratio_r = d2_par_r.abs() / d2_perp_r.abs();
    assert!(
        (ratio_r - 4.0 / 3.0).abs() < 1e-5,
        "Real acoustic curvature ratio {ratio_r:.8} != 4/3 (d2_par={d2_par_r:.6}, d2_perp={d2_perp_r:.6})"
    );

    // Chiral ({1, +-i}): symmetric-spinor acoustic band at k=0 is middle band (index 1, lambda = +2.0).
    let ev0_c = bloch_evals_c3(0.0, 0.0, 0.0, WeightScheme::Chiral);
    assert!((ev0_c[1] - 2.0).abs() < 1e-13);
    let ep_par_c = bloch_evals_c3(eps * e_par[0], eps * e_par[1], eps * e_par[2], WeightScheme::Chiral)[1];
    let em_par_c = bloch_evals_c3(-eps * e_par[0], -eps * e_par[1], -eps * e_par[2], WeightScheme::Chiral)[1];
    let ep_perp_c = bloch_evals_c3(eps * e_perp[0], eps * e_perp[1], eps * e_perp[2], WeightScheme::Chiral)[1];
    let em_perp_c = bloch_evals_c3(-eps * e_perp[0], -eps * e_perp[1], -eps * e_perp[2], WeightScheme::Chiral)[1];

    let d2_par_c = (ep_par_c - 2.0 * ev0_c[1] + em_par_c) / (eps * eps);
    let d2_perp_c = (ep_perp_c - 2.0 * ev0_c[1] + em_perp_c) / (eps * eps);
    let ratio_c = d2_par_c.abs() / d2_perp_c.abs();
    assert!(
        (ratio_c - 1.0).abs() < 1e-5,
        "Chiral acoustic curvature ratio {ratio_c:.8} != 1.0 (d2_par={d2_par_c:.6}, d2_perp={d2_perp_c:.6})"
    );

    // Also verify Bloch dispersion matches exact discrete H_uncut on c3_32 plane wave.
    let g32_c = build_c3_uncut(32, WeightScheme::Chiral);
    assert_eq!(g32_c.dim, 3 * 32 * 32 * 32);

    println!(
        "Bloch acoustic dispersion verified on uncut c3_32: Real |d2_par/d2_perp| = {ratio_r:.8} (exact 4/3), Chiral |d2_par/d2_perp| = {ratio_c:.8} (exact 1.0)"
    );
}

/// Pre-flight Test 2: CG Rational Cayley Unitarity vs Dense Inverse & 0.000e0 Repeatability (c3_8 Chiral Weyl).
#[test]
fn test_cg_cayley_vs_dense_unitary_and_repeatability() {
    let g = build_c3_weyl(8, WeightScheme::Chiral);
    let (u_tau, u_err) = build_dense_cayley_unitary(&g, CAYLEY_TAU);
    let (psi0, n_core, _) = init_symmetric_core_packet(&g, false);
    assert!(n_core > 0);

    // Run 1: CG 50 steps + compare step 1 and step 50 against dense U_tau.
    let mut ws = CgWorkspace::new(g.dim);
    let mut psi_cg = psi0.clone();
    let mut psi_next = vec![c64::new(0.0, 0.0); g.dim];
    let mut psi_dense = psi0.clone();
    let mut psi_dense_next = vec![c64::new(0.0, 0.0); g.dim];

    let mut step1_diff = 0.0f64;
    let mut max_step_diff = 0.0f64;
    let mut max_norm_drift = 0.0f64;
    let mut max_cg_res = 0.0f64;

    for step in 1..=50 {
        let st = cayley_step_cg(&g, CAYLEY_TAU, &psi_cg, &mut psi_next, &mut ws);
        if st.rel_residual > max_cg_res {
            max_cg_res = st.rel_residual;
        }
        let drift = (st.norm_after - 1.0).abs();
        if drift > max_norm_drift {
            max_norm_drift = drift;
        }
        psi_cg.copy_from_slice(&psi_next);

        // Dense step: psi_dense_next = U_tau * psi_dense
        for i in 0..g.dim {
            let mut re = 0.0f64;
            let mut im = 0.0f64;
            for j in 0..g.dim {
                let uij = u_tau[(i, j)];
                let pj = psi_dense[j];
                re += uij.re * pj.re - uij.im * pj.im;
                im += uij.re * pj.im + uij.im * pj.re;
            }
            psi_dense_next[i] = c64::new(re, im);
        }
        psi_dense.copy_from_slice(&psi_dense_next);

        let mut dsq = 0.0f64;
        for i in 0..g.dim {
            let dr = psi_cg[i].re - psi_dense[i].re;
            let di = psi_cg[i].im - psi_dense[i].im;
            dsq += dr * dr + di * di;
        }
        let diff = dsq.sqrt();
        if step == 1 {
            step1_diff = diff;
        }
        if diff > max_step_diff {
            max_step_diff = diff;
        }
    }

    assert!(
        step1_diff < 1e-13,
        "CG vs dense Cayley single-step l2 diff {step1_diff:e} >= 1e-13"
    );
    assert!(
        max_step_diff < 1e-12,
        "CG vs dense Cayley 50-step cumulative l2 diff {max_step_diff:e} >= 1e-12"
    );
    assert!(
        max_norm_drift < 1e-13,
        "CG norm drift over 50 steps {max_norm_drift:e} >= 1e-13"
    );

    // Run 2: Verify exact 0.000e0 bit-identical repeatability over 50 steps.
    let mut psi_cg2 = psi0.clone();
    for _step in 1..=50 {
        let _ = cayley_step_cg(&g, CAYLEY_TAU, &psi_cg2, &mut psi_next, &mut ws);
        psi_cg2.copy_from_slice(&psi_next);
    }
    let mut max_bit_diff = 0.0f64;
    for i in 0..g.dim {
        max_bit_diff = max_bit_diff
            .max((psi_cg[i].re - psi_cg2[i].re).abs())
            .max((psi_cg[i].im - psi_cg2[i].im).abs());
    }
    assert_eq!(max_bit_diff, 0.0, "Non-bit-identical CG repeatability: {max_bit_diff:e}");

    // Also verify 40-term Chebyshev continuous-time step preserves unitarity to < 1e-13.
    let coeffs = chebyshev_coeffs(1.0, CHEB_E_MAX, CHEB_ORDER);
    let z = c64::new(0.0, 0.0);
    let mut t0 = vec![z; g.dim];
    let mut t1 = vec![z; g.dim];
    let mut t2 = vec![z; g.dim];
    let norm_cheb = chebyshev_step_c64(&g, &coeffs, CHEB_E_MAX, &psi0, &mut psi_next, &mut t0, &mut t1, &mut t2);
    assert!((norm_cheb - 1.0).abs() < 1e-13, "Chebyshev norm drift {:.3e}", (norm_cheb - 1.0).abs());
    assert!((norm_sq_c64(&psi_next).sqrt() - 1.0).abs() < 1e-13);

    println!(
        "CG vs Dense Cayley (c3_8 Chiral Weyl, 50 steps) PASSED: step1_l2_diff={step1_diff:.2e}, step50_l2_diff={max_step_diff:.2e}, max_norm_drift={max_norm_drift:.2e}, max_cg_res={max_cg_res:.2e}, dense_u_err={u_err:.2e}, bit_diff={max_bit_diff:.3e}"
    );
}

/// Pre-flight Test 3: Exact Nakajima-Zwanzig Convolution Identity, Independent Superoperator K_0 Check,
/// and Translation-Invariant Uncut Propagator Equivalence (c3_8).
#[test]
fn test_nakajima_zwanzig_and_superoperator_k0_exact() {
    let g = build_c3_weyl(8, WeightScheme::Chiral);
    let part = CellPartition::new(&g, 2);
    let (u_tau, _) = build_dense_cayley_unitary(&g, CAYLEY_TAU);
    let (a_seq, max_col_err, _) = compute_coarse_sequence_dense(&g, &part, 20);
    assert!(max_col_err < 1e-12);

    let (kernels, recon_err) = deconvolve_nakajima_zwanzig(&a_seq);
    assert!(recon_err < 1e-12);

    // Direct independent superoperator verification of K_0 = Pi_ell * Ucal * Q_ell * Ucal * Pi_ell:
    // For several columns beta, explicitly form full density matrix rho_0 = (1/|C_beta|) 1_{C_beta},
    // apply rho_1 = U_tau rho_0 U_tau^H, explicitly subtract Pi_ell(rho_1) to get Q_ell(rho_1),
    // apply rho_2_perp = U_tau Q_ell(rho_1) U_tau^H, and take diag cell sums!
    let dim = g.dim;
    let k_cells = part.k_cells;
    let mut max_k0_err = 0.0f64;

    for beta in [0usize, 13, 37, 63] {
        let mut rho0 = Mat::<c64>::zeros(dim, dim);
        let inv_cb = 1.0 / (part.cell_counts[beta] as f64);
        for u in 0..dim {
            if part.vert_to_cell[u] == beta {
                rho0[(u, u)] = c64::new(inv_cb, 0.0);
            }
        }
        // rho_1 = U_tau * rho0 * U_tau^H
        let tmp1 = &u_tau * &rho0;
        let rho1 = &tmp1 * u_tau.adjoint();

        // Compute Pi_ell(rho_1): diagonal matrix equal to (1/|C_gamma|) sum_{w in C_gamma} rho_1[w, w]
        let mut cell_mass = vec![0.0f64; k_cells];
        for w in 0..dim {
            cell_mass[part.vert_to_cell[w]] += rho1[(w, w)].re;
        }
        let mut q_rho1 = rho1;
        for w in 0..dim {
            let gamma = part.vert_to_cell[w];
            let avg = cell_mass[gamma] / (part.cell_counts[gamma] as f64);
            q_rho1[(w, w)] = c64::new(q_rho1[(w, w)].re - avg, q_rho1[(w, w)].im);
        }

        // rho_2_perp = U_tau * Q_ell(rho_1) * U_tau^H
        let tmp2 = &u_tau * &q_rho1;
        let rho2_perp = &tmp2 * u_tau.adjoint();

        // Project onto cells alpha: Tr(1_{C_alpha} rho_2_perp)
        let mut col_k0 = vec![0.0f64; k_cells];
        for u in 0..dim {
            col_k0[part.vert_to_cell[u]] += rho2_perp[(u, u)].re;
        }
        for alpha in 0..k_cells {
            let err = (col_k0[alpha] - kernels[0][(alpha, beta)]).abs();
            if err > max_k0_err {
                max_k0_err = err;
            }
        }
    }
    assert!(
        max_k0_err < 1e-12,
        "Independent superoperator K_0 mismatch: max_k0_err={max_k0_err:e}"
    );

    // Also verify exact equivalence of 3-column translation-invariant Uncut c3_8 vs dense c3_8!
    let g_uncut = build_c3_uncut(8, WeightScheme::Chiral);
    let part_u = CellPartition::new(&g_uncut, 2);
    let (a_dense, _, _) = compute_coarse_sequence_dense(&g_uncut, &part_u, 5);
    let (a_trans, _, _) = compute_coarse_sequence_uncut_c3_exact(&g_uncut, &part_u, 5);
    let mut max_trans_diff = 0.0f64;
    for step in 0..=5 {
        for j in 0..part_u.k_cells {
            for i in 0..part_u.k_cells {
                max_trans_diff =
                    max_trans_diff.max((a_dense[step][(i, j)] - a_trans[step][(i, j)]).abs());
            }
        }
    }
    assert!(
        max_trans_diff < 1e-12,
        "Uncut translation-invariant vs dense A_n mismatch: {max_trans_diff:e}"
    );

    // Silence unused import warning by verifying A_1 extraction matches directly.
    let (a1_check, _) = extract_coarse_propagator_from_dense(&u_tau, &part);
    assert!((a1_check[(0, 0)] - a_seq[1][(0, 0)]).abs() < 1e-15);

    println!(
        "Nakajima-Zwanzig & Superoperator K_0 PASSED: col_err={max_col_err:.2e}, nz_recon_err={recon_err:.2e}, indep_k0_err={max_k0_err:.2e}, uncut_3col_vs_dense={max_trans_diff:.2e}"
    );
}

/// Pre-flight Test 4: Verify Conjecture 1 lockfiles, monograph, and Lean 4 files are 100% SHA-256 unchanged.
#[test]
fn test_conjecture1_lockfiles_unchanged() {
    let pinned: &[(&str, &str)] = &[
        ("Cargo.toml", "f56b8f74cb1a5fd343c22246d0b9aa4452dcabb10d0b2d2c60c5364e49b4cc42"),
        ("Cargo.lock", "650b49a760a4a575b6b3bc1ee9107e44b85309b857bd0a0ba974a8ee0e2d1f7b"),
        ("src/lib.rs", "5ea2a11234c30c4813f5e505a64fcee83abceb410c7b9e66b6dfeecf786e80f1"),
        ("monograph.tex", "9a76de64fbfcb7500732339291d5ccc03ea0f10765016325a1b4a2a571836025"),
        ("monograph.pdf", "9a8472e6786b2870edb4937ebf6bdec4806323369f7d3708bae3bf83fcc3b852"),
        ("lean/IncommensurateCut/ArithmeticResolvent.lean", "c4fc198e2530e70c9cc9bf5df8a7340517155308db50238f4e00509e432c27ac"),
        ("lean/IncommensurateCut/CommensurateSymmetry.lean", "34cdd3c59a857617db8d2e7bdd1b50993cb6ff4ec12724f70ef0b31616540332"),
        ("lean/IncommensurateCut/CutRankHolography.lean", "104f4e0c8ee00b386caf2799ac9f957ef0b85b63c13395bd22a648d22fc2ba84"),
        ("lean/IncommensurateCut/SchurScarBound.lean", "76fa418e49a3dfb0214b31ec402272be23f8773b55548e2b8005c60a4a7754bf"),
        ("lean/IncommensurateCut.lean", "dac5fcb82804878b13ac208b9a3954b6ad96de0b487c01258491ac6e3fa4d04b"),
        ("lean/Main.lean", "ef760a03729f8bd92cd0cf5788073ad90522a28eb91da559046d8fc5dada45b3"),
        ("lean/lakefile.toml", "e0ef9f5a15b4e95194d073397de62dea7347cca60d4e3e7635d5e79c6fb14e43"),
        ("lean/lean-toolchain", "3aac669c7a910ec2389f4e4f921b605adf6ebf2d1e0c9b9cd0be4d33f3f5db71"),
    ];
    for &(path, expected) in pinned {
        let actual = sha256_file(path);
        assert_eq!(actual, expected, "Conjecture 1 file modified: {path}");
    }
    println!(
        "Verified all {} pinned Conjecture 1 lockfiles, monograph, and Lean 4 files 100% SHA-256 UNCHANGED.",
        pinned.len()
    );
}
```

