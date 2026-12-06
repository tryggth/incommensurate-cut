# Review Packet — Conjecture 4 (Round 1 + Zero-`sorry` Lean 4)

**Branch:** `conjecture-4`  
**Workspace:** `/home/tryggth2009/prob-graph`  
**Date:** December 5, 2026  
**Status:** Complete & Verified (22 Track 1 systems + 6 Track 2 systems + 3 non-Abelian `U(546)` gauge triangles in `237.67 s`; **46/46** Rust tests PASS; **95/95** zero-`sorry` Lean 4 theorems PASS [28 Part I + 27 Part II + 14 Part III + **26 Part IV**]; **0** modified prior tracked files)

---

## 1. Executive Summary & Honest Scientific Verdicts

Conjecture 4 tests—with **zero auxiliary scaffolding** (no SVD rank truncation, no polar projection, no imported cutoffs, and zero PRNGs)—whether **coexact lax Bianchi curvature** ($\Phi_{\mathrm{coexact}} \in \operatorname{im}(d_2^T)$) and **slice-invariant topological harmonic Chern/Hall cohomology** ($\Phi_{\mathrm{harm}} \in \ker(\Delta_2) \cong H^2(N(\mathcal{R}); \mathbb{R})$) emerge directly from the two bare Part I objects: isometric patch inclusions $P_a = V_a V_a^\dagger$ and the exact $\mathbb{Q}(i)$ Hermitian resolvent $G = (H - E_0 I)^{-1}$ via $\Phi_{abc} := \operatorname{Im}\operatorname{Tr}(P_a G P_c G P_b G)$.

### Six Verified Scientific Findings (Zero Spin)

1. **Exact Topological Cohomology & $\mathcal{T}$-Symmetric Flatness:** Every 3D Leray cover (`L=4`: $N=(64,832,2816,4288,3584)$; `L=3`: $N=(27,351,1188,1809,1512)$) achieves exact 3-torus Betti numbers $b = (1,3,3,1)$; every 2D Leray cover (`L=4`: $N=(16,64,64,16,0)$) achieves exact 2-torus Betti numbers $b = (1,2,1,0)$; Track 2 Incommensurate 4-fold covers on $\mathrm{PSL}(2,\mathbb{F}_q)$ realize the 4D cross-polytope boundary $\partial\beta_4 \cong S^3$ ($N=(8,24,32,16)$, $b=(1,0,0,1)$, $H^2=0$); and Commensurate Borel 4-fold covers collapse to the 1D projective circle $S^1$ ($N=(8,24,24,8)$, $b=(1,1,0,0)$). Every $\mathcal{T}$-symmetric Real $+1$ control (`c3_8`, `c3_12`, `p3_24`, `PSL(2,F_13)`, `PSL(2,F_17)`) vanishes identically ($\|\Phi\|_2 = 0.0000\times 10^0$).
2. **Exact-Sector Dominance Explained Mechanistically by Bare Resolvent Pole Structure:** Across all 23 non-zero Chiral runs, the exact sector carries $f_{\mathrm{exact}} = 94.08\%$–$99.99\%$ of $\|\Phi\|_2^2$. Mechanistically, when an eigenstate $|u_0\rangle$ sits at distance $\delta = |E_0 - E_{u_0}|$ from the bare shift $E_0$, expanding $G = \delta^{-1}|u_0\rangle\langle u_0| + G_{\mathrm{reg}}$ causes the leading $O(\delta^{-3})$ rank-1 pole to be purely real ($\operatorname{Im} = 0$), while the dominant $O(\delta^{-2})$ single-pole cross-term projects predominantly onto $\operatorname{im}(d_1)$ (exact 2-cochains) when patch weights $\langle u_0|P_a|u_0\rangle$ are nearly uniform. Genuinely non-Abelian coexact curvature and harmonic cohomology live in the multi-eigenstate $O(\delta^{-1})$ and $O(1)$ interference channels.
3. **Incommensurate Cuts Strongly Amplify Coexact Lax Bianchi Curvature ($f_{\mathrm{coexact}}$, $B_{\mathrm{rel}} = \|d_2\Phi\|_2/\|\Phi\|_2$):**
   - **3D `c3_m` ($E_0 = 1/2$, $L=4$):** Chiral Weyl $f_R=3/4$ yields $f_{\mathrm{coexact}} = \mathbf{0.0270}$ ($B_{\mathrm{rel}} = 0.3863$) on `c3_8` ($\mathbf{4.5\times}$ Uncut `c3_8`'s $0.0060$, $B_{\mathrm{rel}} = 0.2441$) and grows to $f_{\mathrm{coexact}} = \mathbf{0.0427}$ ($B_{\mathrm{rel}} = 0.4304$) on `c3_12` ($\mathbf{3.4\times}$ Uncut `c3_12`'s $0.0126$, $B_{\mathrm{rel}} = 0.3540$). Coexact curvature persists under stronger vacancy $f_R = 5/8$ ($0.0262$–$0.0270$), under cover coarsening to $L=3$ ($0.0350$, $B_{\mathrm{rel}} = 0.5160$), and across all rational shifts $E_0 \in \{-1/3, +1/3, +1/2\}$ ($f_{\mathrm{coexact}} = 0.0085$–$0.0427$, $B_{\mathrm{rel}} = 0.222$–$0.516$).
   - **2D `p3_24` ($E_0 = 1/2$, $L=4$):** Uncut 2D `p3_24` is nearly Bianchi-closed ($f_{\mathrm{coexact}} = 0.0000$, $B_{\mathrm{rel}} = 0.0130$), whereas the incommensurate Weyl cut switches on strong coexact curvature ($f_{\mathrm{coexact}} = \mathbf{0.0364}$, $B_{\mathrm{rel}} = 0.3818$, $29\times$ higher $B_{\mathrm{rel}}$).
   - **Track 2 `PSL(2, F_q)` Algebraic 4-Fold Covers ($E_0 = 1/2$):** On `PSL(2, F_13)` ($N=1092$), Incommensurate Chiral achieves $f_{\mathrm{coexact}} = \mathbf{0.0592}$ ($B_{\mathrm{rel}} = 0.3440$), $\mathbf{15.6\times}$ higher than Commensurate Borel ($0.0038$, $B_{\mathrm{rel}} = 0.1311$). Honest finite-size caveat on `PSL(2, F_17)` ($N=2448$): an accidental near-resonance of the closed bulk spectrum near $E_0 = 1/2$ amplifies $\|\Phi\|_2$ by $1820\times$ ($3.57\times 10^4$ Inc, $1.17\times 10^5$ Borel), driving single-pole exact dominance ($f_{\mathrm{exact}} = 0.9999$, $f_{\mathrm{coexact}} = 0.0001$); reported verbatim with zero post-hoc shift tuning.
   - **Sub-Riemannian `Heis_3` Contrast:** Nilpotent `Heis_3(12)` and `Heis_3(16)` Chiral Weyl exhibit $13\times$ lower coexact fraction ($f_{\mathrm{coexact}} = 0.0031$–$0.0032$, $B_{\mathrm{rel}} = 0.129$–$0.135$) than 3D `c3_12` ($0.0427$).
4. **Homological Slice-Invariant Harmonic Periods & Honest Symmetry/Resonance Structure:** Across all 16 3D runs, fundamental 2-torus periods $(C_{yz}, C_{zx}, C_{xy})$ are strictly independent of slice position $s_0 \in \{0..L-1\}$ to relative machine precision ($\sim 10^{-15}$) even on inhomogeneous Weyl cuts. On Uncut `c3_8` and `c3_12`, exact $C_3$ screw symmetry locks $(C_{yz}, C_{zx}, C_{xy})$ onto the exact $(1,1,1)$ axis ($\cos_{111} = 1.0000$, $\mathrm{vh} = 1.000$: $-7.8532$ on `c3_8`, $-59.271$ on `c3_12`). On Weyl cuts, the quadratic Weyl polynomial breaks exact $C_3$ coordinate symmetry ($\cos_{111} = 0.136$ on `c3_8`, recovering to $0.801$ on `c3_12` $f_R=3/4$ and $0.763$ at $f_R=5/8$). On `Heis_3(12)`, both Uncut ($\mathrm{vh} = 20.864$) and Weyl ($\mathrm{vh} = 29.133$) concentrate overwhelmingly in the horizontal contact plane $xy$, whereas `Heis_3(16)` Weyl at fixed $E_0 = 0.5$ shifts to $\mathrm{vh} = 0.635$ due to near-resonant bulk state mixing. In 2D `p3_m`, $b_2(T^2) = 1$ carries macroscopic harmonic fraction $f_{\mathrm{harm}} = 0.53\%$–$3.09\%$.
5. **Exact Non-Abelian Local $U(546)$ Gauge Invariance & Uniform 4-Fold Cover Divergence:** Under 8 independent dense deterministic complex unitaries $\Omega_a = (I - i A_a)(I + i A_a)^{-1} \in U(546)$ on `PSL(2, F_13)`, all 3 audited triangles satisfy $|\Phi'_{abc} - \Phi_{abc}| \le 2.66\times 10^{-14}$, $\|W'_{abc} - \Omega_a^\dagger W_{abc} \Omega_a\|_F \le 1.92\times 10^{-12}$, and $\max_k |\lambda_k(F'_{abc}) - \lambda_k(F_{abc})| \le 7.03\times 10^{-13}$ across all 546 eigenvalues. The complete-nerve $K_8$ uniform 4-fold cover divergence identity holds to relative precision $\le 10^{-13}$ on all 6 Track 2 runs.
6. **Zero-`sorry` Lean 4 Formalization (26 New Part IV Theorems; 95/95 Total):** All four Part IV modules under `lean/IncommensurateCut/Conjecture4/` plus `Conjecture4.lean` build cleanly alongside Parts I–III (`Build completed successfully (3243 jobs)`, 0 errors, 0 warnings, strictly `[propext, Classical.choice, Quot.sound]`), certifying local $U(M_a)$ gauge invariance, alternating 2-cochain symmetries, real flatness, uniform $k$-fold cover divergence, $d_2\circ d_1 = 0$, $d_3\circ d_2 = 0$, Eckmann 2-Hodge orthogonality and homological cycle-pairing invariance, and the exact $-64/121$ non-vanishing $\mathbb{Z}[i]$ chiral triangle witness at $E_0 = 1/2$.

---

## 2. Complete Track 1 Results Table (22 Topological Leray Torus Systems)

| Run ID | Dim | $M_{\mathrm{gc}}$ | $L$ | $E_0$ | Betti | $\|\Phi\|_2$ | $f_{\mathrm{exact}}$ | $f_{\mathrm{coexact}}$ | $f_{\mathrm{harm}}$ | $B_{\mathrm{rel}}$ | $C_{yz}$ | $C_{zx}$ | $C_{xy}$ | $\cos_{111}$ | $\mathrm{vh}$ | Max Drift |
| :--- | :-: | --: | :-: | --: | :---: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: |
| `D_c3_8_weyl_f34_L4_e05` | 3D | 1152 | 4 | +0.500 | (1,3,3,1) | 9.4141e+04 | 0.9729 | 0.0270 | 0.0002 | 0.3863 | +3.567e+02 | -8.003e+02 | +2.297e+02 | 0.1363 | 0.371 | 2.61e-12 |
| `D_c3_12_weyl_f34_L4_e05` | 3D | 3888 | 4 | +0.500 | (1,3,3,1) | 4.7259e+06 | 0.9563 | 0.0427 | 0.0010 | 0.4304 | +3.132e+04 | +1.078e+05 | +1.882e+04 | 0.8011 | 0.237 | 4.37e-10 |
| `D_c3_8_weyl_f58_L4_e05` | 3D | 957 | 4 | +0.500 | (1,3,3,1) | 2.6722e+05 | 0.9732 | 0.0262 | 0.0006 | 0.3689 | -4.222e+03 | +1.995e+03 | +1.396e+03 | 0.0985 | 0.423 | 1.55e-11 |
| `D_c3_12_weyl_f58_L4_e05` | 3D | 3240 | 4 | +0.500 | (1,3,3,1) | 1.0309e+07 | 0.9686 | 0.0270 | 0.0045 | 0.3492 | -5.548e+04 | -5.007e+05 | -1.314e+05 | 0.7625 | 0.369 | 1.75e-09 |
| `D_c3_12_weyl_f34_L3_e05` | 3D | 3888 | 3 | +0.500 | (1,3,3,1) | 3.8907e+06 | 0.9647 | 0.0350 | 0.0003 | 0.5160 | +2.228e+04 | +3.384e+04 | -7.661e+03 | 0.6785 | 0.267 | 3.64e-11 |
| `D_c3_8_weyl_f34_L4_em13` | 3D | 1152 | 4 | -0.333 | (1,3,3,1) | 7.9483e+04 | 0.9764 | 0.0232 | 0.0004 | 0.3576 | -2.790e+02 | -1.180e+03 | +2.277e+02 | 0.5762 | 0.266 | 4.55e-12 |
| `D_c3_8_weyl_f34_L4_ep13` | 3D | 1152 | 4 | +0.333 | (1,3,3,1) | 9.1337e+05 | 0.9904 | 0.0086 | 0.0011 | 0.2221 | -1.163e+04 | -1.260e+04 | +1.441e+04 | 0.2532 | 1.188 | 4.91e-11 |
| `D_c3_12_weyl_f34_L3_em13` | 3D | 3888 | 3 | -0.333 | (1,3,3,1) | 3.9060e+06 | 0.9897 | 0.0103 | 0.0000 | 0.2819 | -8.519e+03 | -3.440e+03 | +1.127e+03 | 0.6757 | 0.173 | 1.64e-11 |
| `D_c3_12_weyl_f34_L3_ep13` | 3D | 3888 | 3 | +0.333 | (1,3,3,1) | 6.2689e+07 | 0.9912 | 0.0085 | 0.0003 | 0.2579 | +2.074e+05 | -2.977e+05 | -5.851e+05 | 0.5665 | 2.281 | 4.07e-10 |
| `A_c3_8_uncut_L4_e05` | 3D | 1536 | 4 | +0.500 | (1,3,3,1) | 2.5031e+03 | 0.9940 | 0.0060 | 0.0001 | 0.2441 | -7.853e+00 | -7.853e+00 | -7.853e+00 | 1.0000 | 1.000 | 3.11e-14 |
| `A_c3_12_uncut_L4_e05` | 3D | 5184 | 4 | +0.500 | (1,3,3,1) | 7.3134e+04 | 0.9874 | 0.0126 | 0.0000 | 0.3540 | -5.927e+01 | -5.927e+01 | -5.927e+01 | 1.0000 | 1.000 | 3.20e-13 |
| `C_c3_8_weyl_f34_L4_e05` | 3D | 1152 | 4 | +0.500 | (1,3,3,1) | 0.0000e+00 | 0.0000 | 0.0000 | 0.0000 | 0.0000 | +0.000e+00 | +0.000e+00 | +0.000e+00 | --- | --- | 0.00e+00 |
| `C_c3_12_weyl_f34_L4_e05` | 3D | 3888 | 4 | +0.500 | (1,3,3,1) | 0.0000e+00 | 0.0000 | 0.0000 | 0.0000 | 0.0000 | +0.000e+00 | +0.000e+00 | +0.000e+00 | --- | --- | 0.00e+00 |
| `D_heis12_weyl_f34_L4_e05` | 3D | 1295 | 4 | +0.500 | (1,3,3,1) | 5.6968e+05 | 0.9967 | 0.0031 | 0.0002 | 0.1292 | -3.133e+02 | -9.490e+01 | -6.744e+03 | 0.6116 | 29.133 | 9.09e-12 |
| `D_heis16_weyl_f34_L4_e05` | 3D | 3072 | 4 | +0.500 | (1,3,3,1) | 1.4994e+06 | 0.9968 | 0.0032 | 0.0001 | 0.1349 | +7.808e+02 | -8.262e+03 | -3.724e+03 | 0.7112 | 0.635 | 2.36e-11 |
| `A_heis12_uncut_L4_e05` | 3D | 1728 | 4 | +0.500 | (1,3,3,1) | 1.2047e+04 | 0.9813 | 0.0015 | 0.0172 | 0.1075 | +7.818e+01 | +2.034e+01 | -1.192e+03 | 0.5284 | 20.864 | 1.59e-12 |
| `B_p3_16_weyl_f34_L4_e05` | 2D | 575 | 4 | +0.500 | (1,2,1,0) | 1.4130e+04 | 0.9712 | 0.0068 | 0.0220 | 0.1650 | +0.000e+00 | +0.000e+00 | -8.382e+03 | --- | --- | 0.00e+00 |
| `B_p3_16_weyl_f58_L4_e05` | 2D | 478 | 4 | +0.500 | (1,2,1,0) | 5.9922e+03 | 0.9712 | 0.0236 | 0.0053 | 0.3069 | +0.000e+00 | +0.000e+00 | -1.740e+03 | --- | --- | 0.00e+00 |
| `B_p3_24_weyl_f34_L4_e05` | 2D | 1295 | 4 | +0.500 | (1,2,1,0) | 3.6467e+04 | 0.9472 | 0.0364 | 0.0163 | 0.3818 | +0.000e+00 | +0.000e+00 | -1.865e+04 | --- | --- | 0.00e+00 |
| `B_p3_24_weyl_f58_L4_e05` | 2D | 1072 | 4 | +0.500 | (1,2,1,0) | 1.6790e+06 | 0.9644 | 0.0089 | 0.0267 | 0.1888 | +0.000e+00 | +0.000e+00 | +1.098e+06 | --- | --- | 0.00e+00 |
| `A_p3_24_uncut_L4_e05` | 2D | 1728 | 4 | +0.500 | (1,2,1,0) | 3.8014e+01 | 0.9691 | 0.0000 | 0.0309 | 0.0130 | +0.000e+00 | +0.000e+00 | +2.673e+01 | --- | --- | 0.00e+00 |
| `C_p3_24_weyl_f34_L4_e05` | 2D | 1295 | 4 | +0.500 | (1,2,1,0) | 0.0000e+00 | 0.0000 | 0.0000 | 0.0000 | 0.0000 | +0.000e+00 | +0.000e+00 | +0.000e+00 | --- | --- | 0.00e+00 |

---

## 3. Complete Track 2 Results Table (6 `PSL(2, F_q)` 4-Fold Covers & Non-Abelian `U(546)` Gauge Audit)

### 3.1 Algebraic 4-Fold Covers (Exact Čech Nerve $N(\mathcal{R})$ & Complete Nerve $K_8$)

| Run ID | $q$ | $N$ | Čech $(N_0,N_1,N_2,N_3)$ | Čech Betti | $\|\Phi_{\text{Čech}}\|_2$ | Čech $(f_{\mathrm{ex}}, f_{\mathrm{co}}, f_{\mathrm{ha}})$ | Čech $B_{\mathrm{rel}}$ | $K_8$ $(f_{\mathrm{ex}}, f_{\mathrm{co}}, f_{\mathrm{ha}})$ | 4-Fold Div Err (Max RHS) |
| :--- | :-: | --: | :---: | :---: | --: | :---: | --: | :---: | --: |
| `D_psl13_inc_cover` | 13 | 1092 | (8,24,32,16) | (1,0,0,1) | 1.9609e+01 | (0.9408, 0.0592, 0.0000) | 0.3440 | (0.9695, 0.0305, 0.0000) | 2.52e-12 (2.95e+01) |
| `C_psl13_inc_cover` | 13 | 1092 | (8,24,32,16) | (1,0,0,1) | 0.0000e+00 | (0.0000, 0.0000, 0.0000) | 0.0000 | (0.0000, 0.0000, 0.0000) | 0.00e+00 (0.00e+00) |
| `B_psl13_borel_cover` | 13 | 1092 | (8,24,24,8) | (1,1,0,0) | 1.7796e+02 | (0.9962, 0.0038, 0.0000) | 0.1311 | (0.9785, 0.0215, 0.0000) | 7.87e-12 (2.76e+02) |
| `D_psl17_inc_cover` | 17 | 2448 | (8,24,32,16) | (1,0,0,1) | 3.5695e+04 | (0.9999, 0.0001, 0.0000) | 0.0136 | (1.0000, 0.0000, 0.0000) | 5.05e-09 (4.91e+04) |
| `C_psl17_inc_cover` | 17 | 2448 | (8,24,32,16) | (1,0,0,1) | 0.0000e+00 | (0.0000, 0.0000, 0.0000) | 0.0000 | (0.0000, 0.0000, 0.0000) | 0.00e+00 (0.00e+00) |
| `B_psl17_borel_cover` | 17 | 2448 | (8,24,24,8) | (1,1,0,0) | 1.1742e+05 | (0.9999, 0.0001, 0.0000) | 0.0223 | (0.9997, 0.0003, 0.0000) | 3.66e-08 (2.31e+05) |

### 3.2 Direct Non-Abelian Local `U(546)` Frame-Rotation Audit (`PSL(2, F_13)` Incommensurate Cover)

| Triangle | $M_a$ | Max $\|\Omega_a^\dagger\Omega_a - I\|_F$ | $\Phi_{\mathrm{orig}}$ | $\Phi_{\mathrm{rot}}$ | $|\Delta\Phi|$ | $\|W' - \Omega_a^\dagger W \Omega_a\|_F$ | $\max_k |\Delta\lambda_k(F)|$ | $\|F\|_F$ | $\mathrm{spec}(F)$ Range |
| :---: | --: | --: | --: | --: | --: | --: | --: | --: | :---: |
| `(0, 1, 2)` | 546 | 2.24e-14 | +2.2549107686e+00 | +2.2549107686e+00 | 1.95e-14 | 1.70e-12 | 7.03e-13 | 2.2174e+02 | [-6.276e+01, 6.135e+01] |
| `(0, 2, 4)` | 546 | 2.24e-14 | -3.0648037811e+00 | -3.0648037811e+00 | 2.66e-14 | 1.92e-12 | 3.48e-13 | 1.0817e+02 | [-3.115e+01, 3.144e+01] |
| `(1, 3, 5)` | 546 | 2.24e-14 | -2.0807338426e+00 | -2.0807338426e+00 | 7.55e-15 | 1.87e-12 | 1.46e-13 | 1.0624e+02 | [-3.243e+01, 3.128e+01] |

---

## 4. Pre-Flight Tests, Full 46-Test Regression & Zero-`sorry` Lean 4 `#print axioms` Audit

### 4.1 Rust Regression Summary (`cargo test --release --offline -- --test-threads=1`)
- **46 / 46 tests PASSED (`0 failed`)**:
  - Conjecture 1 (`preflight`, `round2`–`round7`): **33 / 33 passed**
  - Conjecture 2 (`preflight_conj2_round1`, `preflight_conj2_round2`): **7 / 7 passed**
  - Conjecture 3 (`preflight_conj3_round1`): **3 / 3 passed**
  - Conjecture 4 (`preflight_conj4_round1`): **3 / 3 passed** — exact `-64/121` chiral triangle (`0.00e0`), alternating symmetries, `Betti = [1,3,3,1]` on `c3_8`, block-vs-direct `4.97e-15`, homological slice drift `2.89e-15` rel, `U(546)` gauge invariance (`|dPhi| <= 2.66e-14`, `max|dEig(F)| <= 7.03e-13`), 4-fold uniform cover divergence (`2.52e-12` on `29.49`), `0.000e0` bit-repeatability on `c3_8`, and **57 / 57 pinned prior SHA-256 digests unchanged**.
- **Git Immutability (`git diff --stat`):** `0` modified tracked files on branch `conjecture-4`.

### 4.2 Verbatim Lean 4 Part IV `#print axioms` Output (`95 / 95` Total Theorems; `26` New in Part IV)
Command: `cd lean && lake build IncommensurateCut Main IncommensurateCut.Conjecture2 IncommensurateCut.Conjecture3 IncommensurateCut.Conjecture4 --no-ansi`

```text
✔ [3242/3243] Built IncommensurateCut.Conjecture4.ChiralTriangleFlux (82s)
ℹ [3243/3243] Built IncommensurateCut.Conjecture4 (15s)
info: IncommensurateCut/Conjecture4.lean:16:0: 'IncommensurateCut.Conjecture4.trace_wilsonLoop_eq_proj' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:17:0: 'IncommensurateCut.Conjecture4.wilsonLoop_gauge_conj' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:18:0: 'IncommensurateCut.Conjecture4.trace_wilsonLoop_gauge_invariant' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
info: IncommensurateCut/Conjecture4.lean:19:0: 'IncommensurateCut.Conjecture4.im_trace_wilsonLoop_gauge_invariant' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
info: IncommensurateCut/Conjecture4.lean:20:0: 'IncommensurateCut.Conjecture4.cechFlux_cyclic' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:21:0: 'IncommensurateCut.Conjecture4.cechFlux_swap_bc' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:22:0: 'IncommensurateCut.Conjecture4.cechFlux_swap_ab' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:23:0: 'IncommensurateCut.Conjecture4.cechFlux_swap_ac' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:24:0: 'IncommensurateCut.Conjecture4.cechFlux_self_ab' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:25:0: 'IncommensurateCut.Conjecture4.cechFlux_self_bc' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:26:0: 'IncommensurateCut.Conjecture4.cechFlux_self_ac' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:27:0: 'IncommensurateCut.Conjecture4.cechFlux_real_eq_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:30:0: 'IncommensurateCut.Conjecture4.sum_cechFlux_uniform_cover' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:31:0: 'IncommensurateCut.Conjecture4.cechBianchi_curl_eq_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:32:0: 'IncommensurateCut.Conjecture4.cechCoboundary3_bianchi_eq_zero' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
info: IncommensurateCut/Conjecture4.lean:35:0: 'IncommensurateCut.Conjecture4.exact_orthog_coexact' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:36:0: 'IncommensurateCut.Conjecture4.hodgeLap2_ker_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:37:0: 'IncommensurateCut.Conjecture4.hodge_pythagorean_norm' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:38:0: 'IncommensurateCut.Conjecture4.cycle_pairing_homology_invariant' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
info: IncommensurateCut/Conjecture4.lean:41:0: 'IncommensurateCut.Conjecture4.H_tri_isHermitian' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:42:0: 'IncommensurateCut.Conjecture4.G_tri_isHermitian' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:43:0: 'IncommensurateCut.Conjecture4.G_tri_left_inv' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:44:0: 'IncommensurateCut.Conjecture4.G_tri_right_inv' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:45:0: 'IncommensurateCut.Conjecture4.isUnit_H_tri_sub_half' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:46:0: 'IncommensurateCut.Conjecture4.chiral_triangle_cechFlux_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
info: IncommensurateCut/Conjecture4.lean:47:0: 'IncommensurateCut.Conjecture4.chiral_triangle_cechFlux_ne_zero' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
Build completed successfully (3243 jobs).
```

---

## 5. Live SHA-256 Checksum Manifest (All Conjecture 4 Deliverables)

| File | Size (Bytes) | Live SHA-256 Digest |
| :--- | ---: | :--- |
| `src/conj4/mod.rs` | 47 | `24130badfc361da2740fb2efb63d0b2092721bb80203209719c153d6352df153` |
| `src/conj4/hodge.rs` | 24,366 | `675ebb7e3c7ab341619652431b161515a8bf895d14b2ee8c26118d0ed2f56d6a` |
| `src/conj4/wilson.rs` | 31,302 | `f71d3a7cfa46fd8955802445f4458a6970a64022a14744aaf2c62a390a0bd2cd` |
| `src/conj4/covers.rs` | 13,712 | `eac6958e621bf6996f95995ddeb64a2d33360df4b331584e2c23812ec6402e3c` |
| `src/bin/conj4_round1.rs` | 29,427 | `2e961c1d9601ba333642b5a1789476b52a87930b91fb20df1ba87889d7aa82c3` |
| `tests/preflight_conj4_round1.rs` | 18,570 | `96b57e113ff348adcdceca65502189a0e3424299be9c75f50b7609fa704d4b13` |
| `lean/IncommensurateCut/Conjecture4.lean` | 2,673 | `4b0b417896daa2740b10011efe68e75d25a4143ece781f165bd06cce688f717b` |
| `lean/IncommensurateCut/Conjecture4/CechCurvature.lean` | 11,248 | `d3432ac2a6a8b7f475cf33a1da332a03bec64421739d2bf7c496d476830cf581` |
| `lean/IncommensurateCut/Conjecture4/UniformCoverDivergence.lean` | 3,695 | `2454bd5b7e71de4d9e19789e92c6301ca41259acfbf3f42e6ea3c942c20760ab` |
| `lean/IncommensurateCut/Conjecture4/CombinatorialHodge.lean` | 7,942 | `f180cdffdb7ba71e275cdb1dfcb4fa6be4b0ae1b5b01b2598026b68d38912ec3` |
| `lean/IncommensurateCut/Conjecture4/ChiralTriangleFlux.lean` | 8,112 | `cefca7848556444d168dd895b1e171b6db367e9d0d7704d5c5965b5bfa4e8a3b` |
| `results/conj4_round1_metrics.json` | 53,625 | `0b94c615a8b0734131e0fedd855155e235dc7107882fe85a57a4d696a8bd130d` |
| `results/conj4_round1_summary.csv` | 10,016 | `05924460ce7963f6db5847b9804bde11416bb1e892028e5cb1a375b42e6a1836` |
| `results/conj4_round1_hodge_cochains.csv` | 1,126,687 | `903b44a64ef7f4cd12cd8ceffc799a9e3f1247e75d291b52c25f8ebb56105af5` |
| `results/conj4_round1_gauge_invariance.csv` | 595 | `e854c3a20fd2df3091518ff2bdbae0cb52152e0369609af12848e4fc16b33749` |
| `logs/conj4_round1_lean_execution.log` | 31,961 | `439e2c61180ded80c0943e2a0e2f2afb548e19528de84e848f8e36db1c255350` |

---

## 6. 100% Verbatim Source Code of All New Rust & Lean 4 Files

### `src/conj4/mod.rs` (3 lines)

```rust
pub mod covers;
pub mod hodge;
pub mod wilson;
```

### `src/conj4/hodge.rs` (730 lines)

```rust
use std::collections::{BTreeMap, BTreeSet, HashMap};

use faer::{Mat, Side};
use rayon::prelude::*;
use serde::Serialize;

/// Exact combinatorial Cech nerve N(R) up to dimension 4 (s4 included solely for exact b_3).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SimplicialNerve {
    pub k_patches: usize,
    pub s0: Vec<usize>,
    pub s1: Vec<[usize; 2]>,
    pub s2: Vec<[usize; 3]>,
    pub s3: Vec<[usize; 4]>,
    pub s4: Vec<[usize; 5]>,
}

impl SimplicialNerve {
    /// Build the exact Cech nerve N(R) from K sorted vertex subsets over 0..n_verts.
    pub fn from_patches(n_verts: usize, patches: &[Vec<usize>]) -> Self {
        let k_patches = patches.len();
        let mut v_patches: Vec<Vec<usize>> = vec![Vec::new(); n_verts];
        let mut s0 = Vec::new();
        for (a, p) in patches.iter().enumerate() {
            if !p.is_empty() {
                s0.push(a);
                for &u in p {
                    assert!(u < n_verts, "Vertex {u} out of bounds {n_verts}");
                    v_patches[u].push(a);
                }
            }
        }
        // Deduplicate vertex patch-membership signatures before enumerating subsets.
        let mut unique_sigs: BTreeSet<Vec<usize>> = BTreeSet::new();
        for list in v_patches {
            if list.len() >= 2 {
                unique_sigs.insert(list);
            }
        }

        let mut set1: BTreeSet<[usize; 2]> = BTreeSet::new();
        let mut set2: BTreeSet<[usize; 3]> = BTreeSet::new();
        let mut set3: BTreeSet<[usize; 4]> = BTreeSet::new();
        let mut set4: BTreeSet<[usize; 5]> = BTreeSet::new();

        for sig in &unique_sigs {
            let m = sig.len();
            for i in 0..m {
                for j in (i + 1)..m {
                    set1.insert([sig[i], sig[j]]);
                    for k in (j + 1)..m {
                        set2.insert([sig[i], sig[j], sig[k]]);
                        for l in (k + 1)..m {
                            set3.insert([sig[i], sig[j], sig[k], sig[l]]);
                            for r in (l + 1)..m {
                                set4.insert([sig[i], sig[j], sig[k], sig[l], sig[r]]);
                            }
                        }
                    }
                }
            }
        }

        Self {
            k_patches,
            s0,
            s1: set1.into_iter().collect(),
            s2: set2.into_iter().collect(),
            s3: set3.into_iter().collect(),
            s4: set4.into_iter().collect(),
        }
    }

    /// Build the complete simplicial complex on K vertices up to dimension 4 (for Track 2 K_8 audit).
    pub fn complete(k_patches: usize) -> Self {
        let s0: Vec<usize> = (0..k_patches).collect();
        let mut s1 = Vec::new();
        let mut s2 = Vec::new();
        let mut s3 = Vec::new();
        let mut s4 = Vec::new();
        for a in 0..k_patches {
            for b in (a + 1)..k_patches {
                s1.push([a, b]);
                for c in (b + 1)..k_patches {
                    s2.push([a, b, c]);
                    for d in (c + 1)..k_patches {
                        s3.push([a, b, c, d]);
                        for e in (d + 1)..k_patches {
                            s4.push([a, b, c, d, e]);
                        }
                    }
                }
            }
        }
        Self {
            k_patches,
            s0,
            s1,
            s2,
            s3,
            s4,
        }
    }

    pub fn index_of_2simplex(&self, tri: [usize; 3]) -> Option<usize> {
        self.s2.binary_search(&tri).ok()
    }

    pub fn index_of_1simplex(&self, edge: [usize; 2]) -> Option<usize> {
        self.s1.binary_search(&edge).ok()
    }
}

/// Exact modular Gaussian elimination rank of a sparse integer coboundary matrix over F_p.
fn sparse_rank_mod(rows: &[Vec<(usize, i64)>], prime: i64) -> usize {
    let mut pivots: HashMap<usize, BTreeMap<usize, i64>> = HashMap::new();
    for row in rows {
        let mut cur: BTreeMap<usize, i64> = BTreeMap::new();
        for &(col, val) in row {
            let v = val.rem_euclid(prime);
            if v != 0 {
                cur.insert(col, v);
            }
        }
        while let Some((&c, &v)) = cur.iter().next() {
            if v == 0 {
                cur.remove(&c);
                continue;
            }
            if let Some(prow) = pivots.get(&c) {
                for (&pc, &pv) in prow {
                    let nv = (cur.get(&pc).copied().unwrap_or(0) - v * pv).rem_euclid(prime);
                    if nv != 0 {
                        cur.insert(pc, nv);
                    } else {
                        cur.remove(&pc);
                    }
                }
            } else {
                let inv = mod_pow(v, prime - 2, prime);
                let mut norm_row = BTreeMap::new();
                for (pc, pv) in cur {
                    let nv = (pv * inv).rem_euclid(prime);
                    if nv != 0 {
                        norm_row.insert(pc, nv);
                    }
                }
                pivots.insert(c, norm_row);
                break;
            }
        }
    }
    pivots.len()
}

fn mod_pow(mut base: i64, mut exp: i64, prime: i64) -> i64 {
    let mut acc = 1i64;
    base = base.rem_euclid(prime);
    while exp > 0 {
        if exp & 1 == 1 {
            acc = ((acc as i128 * base as i128) % (prime as i128)) as i64;
        }
        base = ((base as i128 * base as i128) % (prime as i128)) as i64;
        exp >>= 1;
    }
    acc
}

/// Exact coboundary operator & Eckmann combinatorial 2-Hodge spectral engine.
pub struct HodgeEngine {
    pub nerve: SimplicialNerve,
    pub d0_rows: Vec<[(usize, f64); 2]>,
    pub d1_rows: Vec<[(usize, f64); 3]>,
    pub d2_rows: Vec<[(usize, f64); 4]>,
    pub d3_rows: Vec<[(usize, f64); 5]>,
    pub betti: [usize; 4],
    pub rank_d0: usize,
    pub rank_d1: usize,
    pub rank_d2: usize,
    pub rank_d3: usize,
    pub delta2_spectral_gap: f64,
    pub ldown_lup_frob_err: f64,
    pub d1d0_max_err: f64,
    pub d2d1_max_err: f64,
    pub d3d2_max_err: f64,
    /// Orthonormal basis of im(d_1) (size N_2 x rank_d1).
    pub u_exact: Mat<f64>,
    /// Orthonormal basis of im(d_2^T) (size N_2 x rank_d2).
    pub u_coexact: Mat<f64>,
}

/// Complete verified orthogonal 2-Hodge decomposition of a 2-cochain Phi in R^{N_2}.
#[derive(Clone, Debug, Serialize)]
pub struct HodgeDecompositionReport {
    pub n0: usize,
    pub n1: usize,
    pub n2: usize,
    pub n3: usize,
    pub n4: usize,
    pub betti: [usize; 4],
    pub delta2_spectral_gap: f64,
    pub phi_norm2: f64,
    pub exact_norm2: f64,
    pub coexact_norm2: f64,
    pub harm_norm2: f64,
    pub f_exact: f64,
    pub f_coexact: f64,
    pub f_harm: f64,
    pub bianchi_norm2: f64,
    pub bianchi_rel: f64,
    pub div_norm2: f64,
    pub harm_div_err: f64,
    pub harm_curl_err: f64,
    pub pythag_err: f64,
    pub ldown_lup_frob_err: f64,
}

pub struct HodgeVectors {
    pub phi_exact: Vec<f64>,
    pub phi_coexact: Vec<f64>,
    pub phi_harm: Vec<f64>,
    pub report: HodgeDecompositionReport,
}

impl HodgeEngine {
    /// Construct and verify exact coboundaries, Betti numbers (b_0..b_3), and 2-Hodge projectors.
    pub fn new(nerve: SimplicialNerve) -> Self {
        let n0 = nerve.s0.len();
        let n1 = nerve.s1.len();
        let n2 = nerve.s2.len();
        let n3 = nerve.s3.len();
        let n4 = nerve.s4.len();

        let idx0: HashMap<usize, usize> = nerve
            .s0
            .iter()
            .enumerate()
            .map(|(i, &v)| (v, i))
            .collect();
        let idx1: HashMap<[usize; 2], usize> = nerve
            .s1
            .iter()
            .enumerate()
            .map(|(i, &v)| (v, i))
            .collect();
        let idx2: HashMap<[usize; 3], usize> = nerve
            .s2
            .iter()
            .enumerate()
            .map(|(i, &v)| (v, i))
            .collect();
        let idx3: HashMap<[usize; 4], usize> = nerve
            .s3
            .iter()
            .enumerate()
            .map(|(i, &v)| (v, i))
            .collect();

        // Assemble exact coboundary matrices d_0, d_1, d_2, d_3 with entries in {-1, 0, +1}.
        let mut d0_rows = Vec::with_capacity(n1);
        for &[a, b] in &nerve.s1 {
            d0_rows.push([(idx0[&a], -1.0), (idx0[&b], 1.0)]);
        }

        let mut d1_rows = Vec::with_capacity(n2);
        for &[a, b, c] in &nerve.s2 {
            d1_rows.push([
                (idx1[&[b, c]], 1.0),
                (idx1[&[a, c]], -1.0),
                (idx1[&[a, b]], 1.0),
            ]);
        }

        let mut d2_rows = Vec::with_capacity(n3);
        for &[a, b, c, d] in &nerve.s3 {
            d2_rows.push([
                (idx2[&[b, c, d]], 1.0),
                (idx2[&[a, c, d]], -1.0),
                (idx2[&[a, b, d]], 1.0),
                (idx2[&[a, b, c]], -1.0),
            ]);
        }

        let mut d3_rows = Vec::with_capacity(n4);
        for &[a, b, c, d, e] in &nerve.s4 {
            d3_rows.push([
                (idx3[&[b, c, d, e]], 1.0),
                (idx3[&[a, c, d, e]], -1.0),
                (idx3[&[a, b, d, e]], 1.0),
                (idx3[&[a, b, c, e]], -1.0),
                (idx3[&[a, b, c, d]], 1.0),
            ]);
        }

        // Hard-assert exact cochain complex identities: ||d_1 d_0||_max == 0, ||d_2 d_1||_max == 0, ||d_3 d_2||_max == 0.
        let mut d1d0_max_err = 0.0f64;
        for row in &d1_rows {
            let mut acc: HashMap<usize, f64> = HashMap::new();
            for &(e_idx, w1) in row {
                for &(v_idx, w0) in &d0_rows[e_idx] {
                    *acc.entry(v_idx).or_insert(0.0) += w1 * w0;
                }
            }
            for &val in acc.values() {
                d1d0_max_err = d1d0_max_err.max(val.abs());
            }
        }
        assert_eq!(d1d0_max_err, 0.0, "d_1 * d_0 != 0 (max={d1d0_max_err})");

        let mut d2d1_max_err = 0.0f64;
        for row in &d2_rows {
            let mut acc: HashMap<usize, f64> = HashMap::new();
            for &(t_idx, w2) in row {
                for &(e_idx, w1) in &d1_rows[t_idx] {
                    *acc.entry(e_idx).or_insert(0.0) += w2 * w1;
                }
            }
            for &val in acc.values() {
                d2d1_max_err = d2d1_max_err.max(val.abs());
            }
        }
        assert_eq!(d2d1_max_err, 0.0, "d_2 * d_1 != 0 (max={d2d1_max_err})");

        let mut d3d2_max_err = 0.0f64;
        for row in &d3_rows {
            let mut acc: HashMap<usize, f64> = HashMap::new();
            for &(q_idx, w3) in row {
                for &(t_idx, w2) in &d2_rows[q_idx] {
                    *acc.entry(t_idx).or_insert(0.0) += w3 * w2;
                }
            }
            for &val in acc.values() {
                d3d2_max_err = d3d2_max_err.max(val.abs());
            }
        }
        assert_eq!(d3d2_max_err, 0.0, "d_3 * d_2 != 0 (max={d3d2_max_err})");

        // 1. Delta_0 = d_0^T d_0 (N_0 x N_0) -> exact b_0 & rank_d0.
        let mut delta0 = Mat::<f64>::zeros(n0, n0);
        for row in &d0_rows {
            for &(i, wi) in row {
                for &(j, wj) in row {
                    delta0[(i, j)] += wi * wj;
                }
            }
        }
        let evals0 = if n0 > 0 {
            delta0
                .self_adjoint_eigenvalues(Side::Lower)
                .expect("Delta_0 EVD failed")
        } else {
            Vec::new()
        };
        let b0 = evals0.iter().filter(|&&lam| lam.abs() < 1e-9).count();
        let rank_d0 = n0 - b0;

        // 2. Delta_1 = d_0 d_0^T + d_1^T d_1 (N_1 x N_1) -> exact b_1.
        let mut delta1 = Mat::<f64>::zeros(n1, n1);
        // d_0 d_0^T via column adjacency on 0-simplices
        let mut d0_cols: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n0];
        for (r, row) in d0_rows.iter().enumerate() {
            for &(c, w) in row {
                d0_cols[c].push((r, w));
            }
        }
        for col in &d0_cols {
            for &(i, wi) in col {
                for &(j, wj) in col {
                    delta1[(i, j)] += wi * wj;
                }
            }
        }
        for row in &d1_rows {
            for &(i, wi) in row {
                for &(j, wj) in row {
                    delta1[(i, j)] += wi * wj;
                }
            }
        }
        let evals1 = if n1 > 0 {
            delta1
                .self_adjoint_eigenvalues(Side::Lower)
                .expect("Delta_1 EVD failed")
        } else {
            Vec::new()
        };
        let b1 = evals1.iter().filter(|&&lam| lam.abs() < 1e-9).count();

        // 3. L_down = d_1 d_1^T (N_2 x N_2) and L_up = d_2^T d_2 (N_2 x N_2).
        let mut l_down = Mat::<f64>::zeros(n2, n2);
        let mut d1_cols: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n1];
        for (r, row) in d1_rows.iter().enumerate() {
            for &(c, w) in row {
                d1_cols[c].push((r, w));
            }
        }
        for col in &d1_cols {
            for &(i, wi) in col {
                for &(j, wj) in col {
                    l_down[(i, j)] += wi * wj;
                }
            }
        }

        let mut l_up = Mat::<f64>::zeros(n2, n2);
        for row in &d2_rows {
            for &(i, wi) in row {
                for &(j, wj) in row {
                    l_up[(i, j)] += wi * wj;
                }
            }
        }

        // Hard-assert ||L_down * L_up||_F < 1e-12 using exact sparse-dense product.
        let mut lup_rows_nz: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n2];
        for i in 0..n2 {
            for j in 0..n2 {
                let v = l_up[(i, j)];
                if v != 0.0 {
                    lup_rows_nz[i].push((j, v));
                }
            }
        }
        let mut ldown_rows_nz: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n2];
        for i in 0..n2 {
            for j in 0..n2 {
                let v = l_down[(i, j)];
                if v != 0.0 {
                    ldown_rows_nz[i].push((j, v));
                }
            }
        }
        let ldown_lup_sq: f64 = (0..n2)
            .into_par_iter()
            .map(|i| {
                let mut acc: HashMap<usize, f64> = HashMap::new();
                for &(k, v1) in &ldown_rows_nz[i] {
                    for &(j, v2) in &lup_rows_nz[k] {
                        *acc.entry(j).or_insert(0.0) += v1 * v2;
                    }
                }
                acc.values().map(|&v| v * v).sum::<f64>()
            })
            .sum();
        let ldown_lup_frob_err = ldown_lup_sq.sqrt();
        assert!(
            ldown_lup_frob_err < 1e-12,
            "||L_down * L_up||_F = {ldown_lup_frob_err:.3e} >= 1e-12"
        );

        // Eigendecompose L_down and L_up to obtain exact orthonormal active bases U_exact and U_coexact.
        let (u_exact, rank_d1, min_pos_down) = if n2 > 0 {
            let evd = l_down
                .self_adjoint_eigen(Side::Lower)
                .expect("L_down EVD failed");
            let s = evd.S().column_vector();
            let u = evd.U();
            let mut active_cols = Vec::new();
            let mut min_pos = f64::INFINITY;
            for j in 0..n2 {
                let lam = s[j];
                if lam > 1e-8 {
                    active_cols.push(j);
                    if lam < min_pos {
                        min_pos = lam;
                    }
                }
            }
            let r = active_cols.len();
            let mut u_act = Mat::<f64>::zeros(n2, r);
            for (k, &col_j) in active_cols.iter().enumerate() {
                for i in 0..n2 {
                    u_act[(i, k)] = u[(i, col_j)];
                }
            }
            (u_act, r, min_pos)
        } else {
            (Mat::<f64>::zeros(0, 0), 0, f64::INFINITY)
        };

        let (u_coexact, rank_d2, min_pos_up) = if n2 > 0 {
            let evd = l_up
                .self_adjoint_eigen(Side::Lower)
                .expect("L_up EVD failed");
            let s = evd.S().column_vector();
            let u = evd.U();
            let mut active_cols = Vec::new();
            let mut min_pos = f64::INFINITY;
            for j in 0..n2 {
                let lam = s[j];
                if lam > 1e-8 {
                    active_cols.push(j);
                    if lam < min_pos {
                        min_pos = lam;
                    }
                }
            }
            let r = active_cols.len();
            let mut u_act = Mat::<f64>::zeros(n2, r);
            for (k, &col_j) in active_cols.iter().enumerate() {
                for i in 0..n2 {
                    u_act[(i, k)] = u[(i, col_j)];
                }
            }
            (u_act, r, min_pos)
        } else {
            (Mat::<f64>::zeros(0, 0), 0, f64::INFINITY)
        };

        // Cross-check b_1 = n1 - rank_d0 - rank_d1 and b_2 = n2 - rank_d1 - rank_d2.
        assert_eq!(
            b1,
            n1 - rank_d0 - rank_d1,
            "b1 rank consistency mismatch: evd={b1}, formula={}",
            n1 - rank_d0 - rank_d1
        );
        let b2 = n2 - rank_d1 - rank_d2;
        let delta2_spectral_gap = min_pos_down.min(min_pos_up);

        // Compute exact rank_d3 (via dual-prime exact modular Gaussian elimination when N_4 > 0) for true b_3.
        let rank_d3 = if n4 == 0 {
            0
        } else {
            let sparse_d3: Vec<Vec<(usize, i64)>> = d3_rows
                .iter()
                .map(|row| row.iter().map(|&(c, w)| (c, w as i64)).collect())
                .collect();
            let r_p1 = sparse_rank_mod(&sparse_d3, 1_000_000_007);
            let r_p2 = sparse_rank_mod(&sparse_d3, 1_000_000_009);
            assert_eq!(r_p1, r_p2, "Dual-prime rank_d3 mismatch: {r_p1} vs {r_p2}");
            r_p1
        };
        let b3 = n3 - rank_d2 - rank_d3;

        Self {
            nerve,
            d0_rows,
            d1_rows,
            d2_rows,
            d3_rows,
            betti: [b0, b1, b2, b3],
            rank_d0,
            rank_d1,
            rank_d2,
            rank_d3,
            delta2_spectral_gap,
            ldown_lup_frob_err,
            d1d0_max_err,
            d2d1_max_err,
            d3d2_max_err,
            u_exact,
            u_coexact,
        }
    }

    /// Apply d_1^T : R^{N_2} -> R^{N_1} (combinatorial divergence of a 2-cochain).
    pub fn apply_d1_transpose(&self, x: &[f64]) -> Vec<f64> {
        assert_eq!(x.len(), self.nerve.s2.len());
        let mut out = vec![0.0f64; self.nerve.s1.len()];
        for (t, row) in self.d1_rows.iter().enumerate() {
            let xt = x[t];
            if xt != 0.0 {
                for &(e_idx, w) in row {
                    out[e_idx] += w * xt;
                }
            }
        }
        out
    }

    /// Apply d_2 : R^{N_2} -> R^{N_3} (Cech-Bianchi coboundary curl of a 2-cochain).
    pub fn apply_d2(&self, x: &[f64]) -> Vec<f64> {
        assert_eq!(x.len(), self.nerve.s2.len());
        let mut out = vec![0.0f64; self.nerve.s3.len()];
        for (q, row) in self.d2_rows.iter().enumerate() {
            let mut acc = 0.0f64;
            for &(t_idx, w) in row {
                acc += w * x[t_idx];
            }
            out[q] = acc;
        }
        out
    }

    /// Compute the verified orthogonal 2-Hodge decomposition Phi = Phi_exact + Phi_coexact + Phi_harm.
    pub fn decompose(&self, phi: &[f64]) -> HodgeVectors {
        let n2 = self.nerve.s2.len();
        assert_eq!(phi.len(), n2);

        // Helper to project onto orthonormal basis U (size n2 x r).
        let proj = |u_mat: &Mat<f64>, v: &[f64]| -> Vec<f64> {
            let r = u_mat.ncols();
            let mut coeffs = vec![0.0f64; r];
            for k in 0..r {
                let mut s = 0.0f64;
                for i in 0..n2 {
                    s += u_mat[(i, k)] * v[i];
                }
                coeffs[k] = s;
            }
            let mut out = vec![0.0f64; n2];
            for i in 0..n2 {
                let mut s = 0.0f64;
                for k in 0..r {
                    s += u_mat[(i, k)] * coeffs[k];
                }
                out[i] = s;
            }
            out
        };

        // Pass 1: orthogonal projection onto im(d_1) and im(d_2^T).
        let mut phi_exact = proj(&self.u_exact, phi);
        let mut phi_coexact = proj(&self.u_coexact, phi);
        let mut phi_harm = vec![0.0f64; n2];
        for i in 0..n2 {
            phi_harm[i] = phi[i] - phi_exact[i] - phi_coexact[i];
        }

        // Pass 2 (DGKS re-orthogonalization): removes O(eps * ||phi||) cancellation leakage
        // from phi_harm so ||d_1^T phi_harm|| and ||d_2 phi_harm|| scale with eps * ||phi_harm||.
        let corr_ex = proj(&self.u_exact, &phi_harm);
        let corr_co = proj(&self.u_coexact, &phi_harm);
        for i in 0..n2 {
            phi_exact[i] += corr_ex[i];
            phi_coexact[i] += corr_co[i];
            phi_harm[i] -= corr_ex[i] + corr_co[i];
        }

        let norm2_sq = |v: &[f64]| -> f64 { v.iter().map(|&x| x * x).sum() };
        let phi_sq = norm2_sq(phi);
        let ex_sq = norm2_sq(&phi_exact);
        let co_sq = norm2_sq(&phi_coexact);
        let ha_sq = norm2_sq(&phi_harm);

        let phi_norm2 = phi_sq.sqrt();
        let exact_norm2 = ex_sq.sqrt();
        let coexact_norm2 = co_sq.sqrt();
        let harm_norm2 = ha_sq.sqrt();

        let (f_exact, f_coexact, f_harm) = if phi_sq > 0.0 {
            (ex_sq / phi_sq, co_sq / phi_sq, ha_sq / phi_sq)
        } else {
            (0.0, 0.0, 0.0)
        };

        let d2_phi = self.apply_d2(phi);
        let bianchi_norm2 = norm2_sq(&d2_phi).sqrt();
        let bianchi_rel = if phi_norm2 > 0.0 {
            bianchi_norm2 / phi_norm2
        } else {
            0.0
        };

        let d1t_phi = self.apply_d1_transpose(phi);
        let div_norm2 = norm2_sq(&d1t_phi).sqrt();

        let d1t_harm = self.apply_d1_transpose(&phi_harm);
        let harm_div_err = norm2_sq(&d1t_harm).sqrt();
        let d2_harm = self.apply_d2(&phi_harm);
        let harm_curl_err = norm2_sq(&d2_harm).sqrt();
        let pythag_err = (phi_sq - (ex_sq + co_sq + ha_sq)).abs();

        // Mandatory exact Hodge assertions.
        assert!(
            harm_div_err <= 1e-11 * (phi_norm2 + 1e-15),
            "||d_1^T Phi_harm||_2 = {harm_div_err:.3e} > 1e-11 * ({phi_norm2:.3e} + 1e-15)"
        );
        assert!(
            harm_curl_err <= 1e-11 * (phi_norm2 + 1e-15),
            "||d_2 Phi_harm||_2 = {harm_curl_err:.3e} > 1e-11 * ({phi_norm2:.3e} + 1e-15)"
        );
        assert!(
            pythag_err <= 1e-11 * (phi_sq + 1e-15),
            "Pythagorean orthogonality err = {pythag_err:.3e} > 1e-11 * ({phi_sq:.3e} + 1e-15)"
        );

        let report = HodgeDecompositionReport {
            n0: self.nerve.s0.len(),
            n1: self.nerve.s1.len(),
            n2: self.nerve.s2.len(),
            n3: self.nerve.s3.len(),
            n4: self.nerve.s4.len(),
            betti: self.betti,
            delta2_spectral_gap: self.delta2_spectral_gap,
            phi_norm2,
            exact_norm2,
            coexact_norm2,
            harm_norm2,
            f_exact,
            f_coexact,
            f_harm,
            bianchi_norm2,
            bianchi_rel,
            div_norm2,
            harm_div_err,
            harm_curl_err,
            pythag_err,
            ldown_lup_frob_err: self.ldown_lup_frob_err,
        };

        HodgeVectors {
            phi_exact,
            phi_coexact,
            phi_harm,
            report,
        }
    }
}

/// Exact cache keyed by identical simplicial nerve topology so shared L=4 3D nerves
/// compute their 2816 x 2816 Hodge EVD only once after verifying exact nerve equality.
#[derive(Default)]
pub struct HodgeCache {
    engines: HashMap<SimplicialNerve, HodgeEngine>,
}

impl HodgeCache {
    pub fn new() -> Self {
        Self {
            engines: HashMap::new(),
        }
    }

    pub fn get_or_build(&mut self, nerve: SimplicialNerve) -> &HodgeEngine {
        self.engines
            .entry(nerve.clone())
            .or_insert_with(|| HodgeEngine::new(nerve))
    }
}
```

### `src/conj4/wilson.rs` (946 lines)

```rust
use faer::linalg::matmul::matmul;
use faer::linalg::solvers::Solve;
use faer::{c64, Accum, Mat, Par, Side};
use incommensurate_cut_experiment::group::{PslGraph, WeightScheme};
use rayon::prelude::*;
use serde::Serialize;

use crate::conj2::weyl::InducedSparseGraph;
use crate::conj4::hodge::SimplicialNerve;

/// Exact bare resolvent G = (H - E_0 * I)^{-1} with verified residual and Hermiticity.
pub enum BareResolvent {
    Complex {
        g: Mat<c64>,
        inv_rel_res: f64,
        herm_err: f64,
    },
    Real {
        g: Mat<f64>,
        inv_rel_res: f64,
        herm_err: f64,
    },
}

impl BareResolvent {
    pub fn inv_rel_res(&self) -> f64 {
        match self {
            BareResolvent::Complex { inv_rel_res, .. } => *inv_rel_res,
            BareResolvent::Real { inv_rel_res, .. } => *inv_rel_res,
        }
    }

    pub fn herm_err(&self) -> f64 {
        match self {
            BareResolvent::Complex { herm_err, .. } => *herm_err,
            BareResolvent::Real { herm_err, .. } => *herm_err,
        }
    }

    pub fn dim(&self) -> usize {
        match self {
            BareResolvent::Complex { g, .. } => g.nrows(),
            BareResolvent::Real { g, .. } => g.nrows(),
        }
    }
}

/// Compute bare resolvent G = (H - E_0 I)^{-1} from a sparse adjacency list of Hermitian H.
pub fn compute_resolvent_sparse_c64(
    n: usize,
    adj: &[Vec<(usize, c64)>],
    e0: f64,
) -> (Mat<c64>, f64, f64) {
    let mut a = Mat::<c64>::zeros(n, n);
    for i in 0..n {
        a[(i, i)] = c64::new(-e0, 0.0);
        for &(j, w) in &adj[i] {
            a[(i, j)] = w;
        }
    }
    let factor = a.lblt(Side::Lower);
    drop(a);

    let mut g = Mat::<c64>::zeros(n, n);
    for i in 0..n {
        g[(i, i)] = c64::new(1.0, 0.0);
    }
    factor.solve_in_place(&mut g);

    let compute_res = |g_mat: &Mat<c64>| -> f64 {
        let col_sq: Vec<f64> = (0..n)
            .into_par_iter()
            .map(|col| {
                let mut sq = 0.0f64;
                for i in 0..n {
                    let mut acc = g_mat[(i, col)] * c64::new(-e0, 0.0);
                    for &(j, w) in &adj[i] {
                        acc += w * g_mat[(j, col)];
                    }
                    if i == col {
                        acc.re -= 1.0;
                    }
                    sq += acc.re * acc.re + acc.im * acc.im;
                }
                sq
            })
            .collect();
        let total_sq: f64 = col_sq.iter().sum();
        (total_sq / (n as f64)).sqrt()
    };

    let compute_herm = |g_mat: &Mat<c64>| -> (f64, f64) {
        let (h_sq, g_sq): (f64, f64) = (0..n)
            .into_par_iter()
            .map(|i| {
                let mut hs = 0.0f64;
                let mut gs = 0.0f64;
                for j in 0..n {
                    let gij = g_mat[(i, j)];
                    gs += gij.re * gij.re + gij.im * gij.im;
                    let d = gij - g_mat[(j, i)].conj();
                    hs += d.re * d.re + d.im * d.im;
                }
                (hs, gs)
            })
            .reduce(|| (0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        (h_sq.sqrt(), g_sq.sqrt())
    };

    let mut inv_rel_res = compute_res(&g);
    let (mut herm_err, mut g_frob) = compute_herm(&g);
    for _ in 0..2 {
        if inv_rel_res < 1e-14 && herm_err < 5e-13 {
            break;
        }
        // Deterministic iterative refinement using existing LBLT factor.
        let mut r_mat = Mat::<c64>::zeros(n, n);
        let cols: Vec<Vec<c64>> = (0..n)
            .into_par_iter()
            .map(|col| {
                let mut rcol = vec![c64::new(0.0, 0.0); n];
                for i in 0..n {
                    let mut acc = g[(i, col)] * c64::new(-e0, 0.0);
                    for &(j, w) in &adj[i] {
                        acc += w * g[(j, col)];
                    }
                    let rhs = if i == col {
                        c64::new(1.0, 0.0)
                    } else {
                        c64::new(0.0, 0.0)
                    };
                    rcol[i] = rhs - acc;
                }
                rcol
            })
            .collect();
        for (col, rcol) in cols.into_iter().enumerate() {
            for i in 0..n {
                r_mat[(i, col)] = rcol[i];
            }
        }
        factor.solve_in_place(&mut r_mat);
        for j in 0..n {
            for i in 0..n {
                g[(i, j)] += r_mat[(i, j)];
            }
        }
        inv_rel_res = compute_res(&g);
        let (he, gf) = compute_herm(&g);
        herm_err = he;
        g_frob = gf;
    }
    assert!(
        inv_rel_res < 1e-12,
        "Complex resolvent inverse residual = {inv_rel_res:.3e} >= 1e-12"
    );
    let herm_rel_err = herm_err / g_frob.max(1.0);
    assert!(
        herm_rel_err < 1e-12,
        "Complex resolvent relative Hermiticity error = {herm_rel_err:.3e} (abs={herm_err:.3e}, ||G||_F={g_frob:.3e}) >= 1e-12"
    );

    // Symmetrize exactly: G <- 0.5 * (G + G^H).
    for i in 0..n {
        g[(i, i)] = c64::new(g[(i, i)].re, 0.0);
        for j in (i + 1)..n {
            let avg = (g[(i, j)] + g[(j, i)].conj()) * c64::new(0.5, 0.0);
            g[(i, j)] = avg;
            g[(j, i)] = avg.conj();
        }
    }

    (g, inv_rel_res, herm_err)
}

/// Compute bare real symmetric resolvent G = (H - E_0 I)^{-1} in f64 for T-symmetric Real weights.
pub fn compute_resolvent_sparse_f64(
    n: usize,
    adj: &[Vec<(usize, f64)>],
    e0: f64,
) -> (Mat<f64>, f64, f64) {
    let mut a = Mat::<f64>::zeros(n, n);
    for i in 0..n {
        a[(i, i)] = -e0;
        for &(j, w) in &adj[i] {
            a[(i, j)] = w;
        }
    }
    let factor = a.lblt(Side::Lower);
    drop(a);

    let mut g = Mat::<f64>::zeros(n, n);
    for i in 0..n {
        g[(i, i)] = 1.0;
    }
    factor.solve_in_place(&mut g);

    let compute_res = |g_mat: &Mat<f64>| -> f64 {
        let col_sq: Vec<f64> = (0..n)
            .into_par_iter()
            .map(|col| {
                let mut sq = 0.0f64;
                for i in 0..n {
                    let mut acc = -e0 * g_mat[(i, col)];
                    for &(j, w) in &adj[i] {
                        acc += w * g_mat[(j, col)];
                    }
                    if i == col {
                        acc -= 1.0;
                    }
                    sq += acc * acc;
                }
                sq
            })
            .collect();
        let total_sq: f64 = col_sq.iter().sum();
        (total_sq / (n as f64)).sqrt()
    };

    let compute_herm = |g_mat: &Mat<f64>| -> (f64, f64) {
        let (h_sq, g_sq): (f64, f64) = (0..n)
            .into_par_iter()
            .map(|i| {
                let mut hs = 0.0f64;
                let mut gs = 0.0f64;
                for j in 0..n {
                    let gij = g_mat[(i, j)];
                    gs += gij * gij;
                    let d = gij - g_mat[(j, i)];
                    hs += d * d;
                }
                (hs, gs)
            })
            .reduce(|| (0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        (h_sq.sqrt(), g_sq.sqrt())
    };

    let mut inv_rel_res = compute_res(&g);
    let (mut herm_err, mut g_frob) = compute_herm(&g);
    for _ in 0..2 {
        if inv_rel_res < 1e-14 && herm_err < 5e-13 {
            break;
        }
        let mut r_mat = Mat::<f64>::zeros(n, n);
        let cols: Vec<Vec<f64>> = (0..n)
            .into_par_iter()
            .map(|col| {
                let mut rcol = vec![0.0f64; n];
                for i in 0..n {
                    let mut acc = -e0 * g[(i, col)];
                    for &(j, w) in &adj[i] {
                        acc += w * g[(j, col)];
                    }
                    rcol[i] = (if i == col { 1.0 } else { 0.0 }) - acc;
                }
                rcol
            })
            .collect();
        for (col, rcol) in cols.into_iter().enumerate() {
            for i in 0..n {
                r_mat[(i, col)] = rcol[i];
            }
        }
        factor.solve_in_place(&mut r_mat);
        for j in 0..n {
            for i in 0..n {
                g[(i, j)] += r_mat[(i, j)];
            }
        }
        inv_rel_res = compute_res(&g);
        let (he, gf) = compute_herm(&g);
        herm_err = he;
        g_frob = gf;
    }
    assert!(
        inv_rel_res < 1e-12,
        "Real resolvent inverse residual = {inv_rel_res:.3e} >= 1e-12"
    );
    let herm_rel_err = herm_err / g_frob.max(1.0);
    assert!(
        herm_rel_err < 1e-12,
        "Real resolvent relative symmetry error = {herm_rel_err:.3e} (abs={herm_err:.3e}, ||G||_F={g_frob:.3e}) >= 1e-12"
    );

    for i in 0..n {
        for j in (i + 1)..n {
            let avg = 0.5 * (g[(i, j)] + g[(j, i)]);
            g[(i, j)] = avg;
            g[(j, i)] = avg;
        }
    }

    (g, inv_rel_res, herm_err)
}

/// Build verified bare resolvent for any `InducedSparseGraph` (Chiral c64 or Real f64).
pub fn compute_resolvent_induced(graph: &InducedSparseGraph, e0: f64) -> BareResolvent {
    let n = graph.dim;
    match graph.scheme {
        WeightScheme::Chiral => {
            let mut adj = vec![Vec::with_capacity(6); n];
            for u in 0..n {
                let d = graph.deg[u] as usize;
                for k in 0..d {
                    adj[u].push((graph.adj_idx[u][k], graph.adj_w[u][k]));
                }
            }
            let (g, inv_rel_res, herm_err) = compute_resolvent_sparse_c64(n, &adj, e0);
            BareResolvent::Complex {
                g,
                inv_rel_res,
                herm_err,
            }
        }
        WeightScheme::Real => {
            let mut adj = vec![Vec::with_capacity(6); n];
            for u in 0..n {
                let d = graph.deg[u] as usize;
                for k in 0..d {
                    adj[u].push((graph.adj_idx[u][k], graph.adj_w[u][k].re));
                }
            }
            let (g, inv_rel_res, herm_err) = compute_resolvent_sparse_f64(n, &adj, e0);
            BareResolvent::Real {
                g,
                inv_rel_res,
                herm_err,
            }
        }
    }
}

/// Build verified bare resolvent for closed `PslGraph` (Chiral c64 or Real f64).
pub fn compute_resolvent_psl(graph: &PslGraph, scheme: WeightScheme, e0: f64) -> BareResolvent {
    let n = graph.n();
    match scheme {
        WeightScheme::Chiral => {
            let mut adj = vec![Vec::with_capacity(6); n];
            for u in 0..n {
                for &(v, gen) in &graph.neighbors[u] {
                    adj[u].push((v, scheme.weight_c64(gen)));
                }
            }
            let (g, inv_rel_res, herm_err) = compute_resolvent_sparse_c64(n, &adj, e0);
            BareResolvent::Complex {
                g,
                inv_rel_res,
                herm_err,
            }
        }
        WeightScheme::Real => {
            let mut adj = vec![Vec::with_capacity(6); n];
            for u in 0..n {
                for &(v, gen) in &graph.neighbors[u] {
                    adj[u].push((v, scheme.weight_c64(gen).re));
                }
            }
            let (g, inv_rel_res, herm_err) = compute_resolvent_sparse_f64(n, &adj, e0);
            BareResolvent::Real {
                g,
                inv_rel_res,
                herm_err,
            }
        }
    }
}

/// Direct triangle Wilson loop flux evaluator:
/// Phi_{abc} = Im(Tr(P_a * G * P_c * G * P_b * G)) = Im(Tr(G_{ac} * G_{cb} * G_{ba})).
/// Parallelized deterministically via rayon `.collect::<Vec<f64>>()` preserving exact index order.
pub fn compute_cech_flux_direct(
    res: &BareResolvent,
    patches: &[Vec<usize>],
    s2: &[[usize; 3]],
) -> Vec<f64> {
    match res {
        BareResolvent::Real { .. } => vec![0.0; s2.len()],
        BareResolvent::Complex { g, .. } => compute_cech_flux_direct_c64(g, patches, s2),
    }
}

/// Direct c64 triangle flux evaluator for any complex Hermitian resolvent G.
pub fn compute_cech_flux_direct_c64(
    g: &Mat<c64>,
    patches: &[Vec<usize>],
    s2: &[[usize; 3]],
) -> Vec<f64> {
    s2.par_iter()
        .map(|&[a, b, c]| compute_single_triangle_flux_c64(g, &patches[a], &patches[b], &patches[c]))
        .collect()
}

/// Single ordered triangle flux Phi(a, b, c) = Im(Tr(G_{ac} * G_{cb} * G_{ba})).
pub fn compute_single_triangle_flux_c64(
    g: &Mat<c64>,
    ra: &[usize],
    rb: &[usize],
    rc: &[usize],
) -> f64 {
    let ma = ra.len();
    let mb = rb.len();
    let mc = rc.len();
    if ma == 0 || mb == 0 || mc == 0 {
        return 0.0;
    }

    let mut g_ac = Mat::<c64>::zeros(ma, mc);
    for (i, &u) in ra.iter().enumerate() {
        for (k, &w) in rc.iter().enumerate() {
            g_ac[(i, k)] = g[(u, w)];
        }
    }
    let mut g_cb = Mat::<c64>::zeros(mc, mb);
    for (k, &w) in rc.iter().enumerate() {
        for (j, &v) in rb.iter().enumerate() {
            g_cb[(k, j)] = g[(w, v)];
        }
    }
    let mut q = Mat::<c64>::zeros(ma, mb);
    matmul(
        q.as_mut(),
        Accum::Replace,
        g_ac.as_ref(),
        g_cb.as_ref(),
        c64::new(1.0, 0.0),
        Par::Seq,
    );

    let mut im_sum = 0.0f64;
    for (i, &u) in ra.iter().enumerate() {
        for (j, &v) in rb.iter().enumerate() {
            let q_uv = q[(i, j)];
            let g_vu = g[(v, u)];
            im_sum += q_uv.re * g_vu.im + q_uv.im * g_vu.re;
        }
    }
    im_sum
}

/// Exact algebraic atomic-block accelerated triangle flux evaluator for product covers
/// where each patch R_a is an exact disjoint union of elementary blocks B_p (e.g., 64 blocks
/// for 3D L=4 or 16 blocks for 2D L=4).
///
/// Uses the exact trilinear identity:
///   Phi_{abc} = sum_{p in blks(a)} sum_{q in blks(c)} sum_{r in blks(b)} Im(Tr(G_{pq} G_{qr} G_{rp}))
/// exploiting strict alternating symmetry of T(p, q, r) = Im(Tr(G_{pq} G_{qr} G_{rp})).
/// Zero approximation; verified < 1e-13 against `compute_cech_flux_direct_c64` in preflight.
pub fn compute_cech_flux_block_exact(
    res: &BareResolvent,
    patches: &[Vec<usize>],
    blocks: &[Vec<usize>],
    patch_blocks: &[Vec<usize>],
    s2: &[[usize; 3]],
) -> Vec<f64> {
    match res {
        BareResolvent::Real { .. } => vec![0.0; s2.len()],
        BareResolvent::Complex { g, .. } => {
            compute_cech_flux_block_exact_c64(g, patches, blocks, patch_blocks, s2)
        }
    }
}

pub fn compute_cech_flux_block_exact_c64(
    g: &Mat<c64>,
    patches: &[Vec<usize>],
    blocks: &[Vec<usize>],
    patch_blocks: &[Vec<usize>],
    s2: &[[usize; 3]],
) -> Vec<f64> {
    let nb = blocks.len();
    // Verify exact disjoint union coverage for every patch.
    assert_eq!(patches.len(), patch_blocks.len());
    for (a, p_blks) in patch_blocks.iter().enumerate() {
        let tot: usize = p_blks.iter().map(|&b| blocks[b].len()).sum();
        assert_eq!(tot, patches[a].len(), "Block partition size mismatch on patch {a}");
    }

    // Build all ordered pairs (p < q) with q < nb - 1 and compute T(p, q, r) for all r > q
    // using one BLAS-3 GEMM per (p, q) pair across rayon threads in deterministic order.
    let mut pq_pairs: Vec<(usize, usize)> = Vec::new();
    for p in 0..nb {
        for q in (p + 1)..nb {
            if q + 1 < nb {
                pq_pairs.push((p, q));
            }
        }
    }

    let pair_results: Vec<Vec<(usize, f64)>> = pq_pairs
        .par_iter()
        .map(|&(p, q)| {
            let bp = &blocks[p];
            let bq = &blocks[q];
            let sp = bp.len();
            let sq = bq.len();
            if sp == 0 || sq == 0 {
                return ((q + 1)..nb).map(|r| (r, 0.0)).collect();
            }

            // Stack all r > q horizontally into g_q_rest (size sq x total_r).
            let mut offsets = Vec::with_capacity(nb - q);
            let mut total_r = 0usize;
            for r in (q + 1)..nb {
                offsets.push(total_r);
                total_r += blocks[r].len();
            }
            if total_r == 0 {
                return ((q + 1)..nb).map(|r| (r, 0.0)).collect();
            }

            let mut g_pq = Mat::<c64>::zeros(sp, sq);
            for (i, &u) in bp.iter().enumerate() {
                for (k, &w) in bq.iter().enumerate() {
                    g_pq[(i, k)] = g[(u, w)];
                }
            }
            let mut g_q_rest = Mat::<c64>::zeros(sq, total_r);
            for (idx_r, r) in ((q + 1)..nb).enumerate() {
                let col0 = offsets[idx_r];
                let br = &blocks[r];
                for (j, &v) in br.iter().enumerate() {
                    for (k, &w) in bq.iter().enumerate() {
                        g_q_rest[(k, col0 + j)] = g[(w, v)];
                    }
                }
            }

            let mut prod = Mat::<c64>::zeros(sp, total_r);
            matmul(
                prod.as_mut(),
                Accum::Replace,
                g_pq.as_ref(),
                g_q_rest.as_ref(),
                c64::new(1.0, 0.0),
                Par::Seq,
            );

            let mut out = Vec::with_capacity(nb - q - 1);
            for (idx_r, r) in ((q + 1)..nb).enumerate() {
                let col0 = offsets[idx_r];
                let br = &blocks[r];
                let mut im_sum = 0.0f64;
                for (i, &u) in bp.iter().enumerate() {
                    for (j, &v) in br.iter().enumerate() {
                        let q_uv = prod[(i, col0 + j)];
                        let g_vu = g[(v, u)];
                        im_sum += q_uv.re * g_vu.im + q_uv.im * g_vu.re;
                    }
                }
                out.push((r, im_sum));
            }
            out
        })
        .collect();

    // Populate flat strictly-alternating lookup table T[p * nb * nb + q * nb + r] (size nb^3).
    let mut t_table = vec![0.0f64; nb * nb * nb];
    for (&(p, q), r_vals) in pq_pairs.iter().zip(pair_results.into_iter()) {
        for (r, val) in r_vals {
            // Even permutations: (p,q,r), (q,r,p), (r,p,q) -> +val
            t_table[(p * nb + q) * nb + r] = val;
            t_table[(q * nb + r) * nb + p] = val;
            t_table[(r * nb + p) * nb + q] = val;
            // Odd permutations: (p,r,q), (r,q,p), (q,p,r) -> -val
            t_table[(p * nb + r) * nb + q] = -val;
            t_table[(r * nb + q) * nb + p] = -val;
            t_table[(q * nb + p) * nb + r] = -val;
        }
    }

    // Sum deterministically over (p in blks(a), q in blks(c), r in blks(b)) for each (a, b, c) in s2.
    s2.par_iter()
        .map(|&[a, b, c]| {
            let mut acc = 0.0f64;
            for &p in &patch_blocks[a] {
                let p_off = p * nb;
                for &q in &patch_blocks[c] {
                    let pq_off = (p_off + q) * nb;
                    for &r in &patch_blocks[b] {
                        acc += t_table[pq_off + r];
                    }
                }
            }
            acc
        })
        .collect()
}

/// Verify exact complete-nerve k-fold uniform cover divergence identity:
///   (d_1^T Phi_complete)_{(b,c)} = k * Im(Tr(P_c * G * P_b * G^2))
/// Returns the maximum absolute discrepancy across all pairs b < c.
pub fn verify_uniform_cover_divergence(
    res: &BareResolvent,
    patches: &[Vec<usize>],
    k_fold: f64,
    complete_nerve: &SimplicialNerve,
    phi_complete: &[f64],
    d1t_phi_complete: &[f64],
) -> (f64, f64) {
    assert_eq!(phi_complete.len(), complete_nerve.s2.len());
    assert_eq!(d1t_phi_complete.len(), complete_nerve.s1.len());

    match res {
        BareResolvent::Real { .. } => {
            let max_err = d1t_phi_complete
                .iter()
                .map(|x| x.abs())
                .fold(0.0f64, f64::max);
            (max_err, 0.0)
        }
        BareResolvent::Complex { g, .. } => {
            let n = g.nrows();
            // Compute G^2 once via BLAS-3 matmul.
            let mut g2 = Mat::<c64>::zeros(n, n);
            matmul(
                g2.as_mut(),
                Accum::Replace,
                g.as_ref(),
                g.as_ref(),
                c64::new(1.0, 0.0),
                Par::rayon(0),
            );

            let mut max_err = 0.0f64;
            let mut max_rhs = 0.0f64;
            for (e_idx, &[b, c]) in complete_nerve.s1.iter().enumerate() {
                // Tr(P_c * G * P_b * G^2) = sum_{u in R_c, v in R_b} G[u, v] * G^2[v, u].
                let mut im_sum = 0.0f64;
                for &u in &patches[c] {
                    for &v in &patches[b] {
                        let g_uv = g[(u, v)];
                        let g2_vu = g2[(v, u)];
                        im_sum += g_uv.re * g2_vu.im + g_uv.im * g2_vu.re;
                    }
                }
                let rhs = k_fold * im_sum;
                let err = (d1t_phi_complete[e_idx] - rhs).abs();
                if err > max_err {
                    max_err = err;
                }
                if rhs.abs() > max_rhs {
                    max_rhs = rhs.abs();
                }
            }
            (max_err, max_rhs)
        }
    }
}

/// Report for a single triangle in the Track 2 Non-Abelian U(M_a) gauge-invariance audit.
#[derive(Clone, Debug, Serialize)]
pub struct GaugeInvarianceTriangleReport {
    pub group_label: String,
    pub triangle: [usize; 3],
    pub patch_dim: usize,
    pub max_omega_unitarity_err: f64,
    pub phi_orig: f64,
    pub phi_rot: f64,
    pub phi_abs_err: f64,
    pub holonomy_conj_frob_err: f64,
    pub spec_max_abs_err: f64,
    pub f_frob_norm: f64,
    pub f_min_eig: f64,
    pub f_max_eig: f64,
}

/// Build a deterministic, dense, non-Abelian complex unitary Omega_a = (I - i A_a)(I + i A_a)^{-1}
/// of size m x m with zero PRNGs and verify ||Omega_a^H Omega_a - I||_F < 1e-12.
fn deterministic_dense_unitary(m: usize, seed_idx: usize) -> (Mat<c64>, f64) {
    let mut lhs = Mat::<c64>::zeros(m, m);
    let mut rhs = Mat::<c64>::zeros(m, m);
    let s1 = 0.13 * ((seed_idx + 1) as f64);
    let s2 = 0.17 * ((seed_idx + 2) as f64);

    for i in 0..m {
        let d_val = 0.15 * (((seed_idx + 1 + (i % 7)) as f64) - 3.0);
        // (I + i A)_{ii} = 1 + i d_val, (I - i A)_{ii} = 1 - i d_val
        lhs[(i, i)] = c64::new(1.0, d_val);
        rhs[(i, i)] = c64::new(1.0, -d_val);
        for j in (i + 1)..m {
            let decay = 1.0 / (1.0 + ((j - i) as f64));
            let a_re = (s1 * ((i + j + 1) as f64)).cos() * decay;
            let a_im = (s2 * ((j - i) as f64)).sin() * decay;
            let a_ij = c64::new(a_re, a_im);
            let a_ji = a_ij.conj();
            // i * A_{ij} = (-a_im, a_re)
            let ia_ij = c64::new(-a_ij.im, a_ij.re);
            let ia_ji = c64::new(-a_ji.im, a_ji.re);
            lhs[(i, j)] = ia_ij;
            lhs[(j, i)] = ia_ji;
            rhs[(i, j)] = c64::new(-ia_ij.re, -ia_ij.im);
            rhs[(j, i)] = c64::new(-ia_ji.re, -ia_ji.im);
        }
    }

    // Solve (I + i A) * Omega = (I - i A).
    let lu = lhs.partial_piv_lu();
    let mut omega = rhs;
    lu.solve_in_place(&mut omega);

    // Verify exact unitarity ||Omega^H Omega - I||_F < 1e-12.
    let mut gram = Mat::<c64>::zeros(m, m);
    matmul(
        gram.as_mut(),
        Accum::Replace,
        omega.adjoint(),
        omega.as_ref(),
        c64::new(1.0, 0.0),
        Par::rayon(0),
    );
    let mut err_sq = 0.0f64;
    for i in 0..m {
        for j in 0..m {
            let mut v = gram[(i, j)];
            if i == j {
                v.re -= 1.0;
            }
            err_sq += v.re * v.re + v.im * v.im;
        }
    }
    let u_err = err_sq.sqrt();
    assert!(
        u_err < 1e-12,
        "Dense unitary Omega_{seed_idx} error = {u_err:.3e} >= 1e-12"
    );
    (omega, u_err)
}

/// Direct Non-Abelian U(M_a) local gauge-invariance audit on K patches and specified triangles.
/// Explicitly forms V_a' = V_a * Omega_a, computes full M_a x M_a skew-Hermitian curvature
/// operators F_{abc} and F'_{abc} = (W - W^H)/(2i), and verifies both |Phi' - Phi| < 1e-12
/// and max_k |eig_k(F') - eig_k(F)| < 1e-12 across all M_a eigenvalues.
pub fn audit_nonabelian_gauge_invariance(
    group_label: &str,
    g: &Mat<c64>,
    patches: &[Vec<usize>],
    triangles: &[[usize; 3]],
) -> Vec<GaugeInvarianceTriangleReport> {
    let n = g.nrows();
    let k = patches.len();
    let mut omegas: Vec<Mat<c64>> = Vec::with_capacity(k);
    let mut max_omega_err = 0.0f64;
    for a in 0..k {
        let (om, err) = deterministic_dense_unitary(patches[a].len(), a);
        if err > max_omega_err {
            max_omega_err = err;
        }
        omegas.push(om);
    }

    // Explicitly form dense rotated isometric frames V'_a = V_a * Omega_a (size N x M_a).
    let mut v_rot: Vec<Mat<c64>> = Vec::with_capacity(k);
    for a in 0..k {
        let ma = patches[a].len();
        let mut vr = Mat::<c64>::zeros(n, ma);
        for (r, &u) in patches[a].iter().enumerate() {
            for c in 0..ma {
                vr[(u, c)] = omegas[a][(r, c)];
            }
        }
        v_rot.push(vr);
    }

    let mut reports = Vec::with_capacity(triangles.len());
    for &[a, b, c] in triangles {
        let ma = patches[a].len();
        let mb = patches[b].len();
        let mc = patches[c].len();

        // Bare links S_{ac}, S_{cb}, S_{ba}
        let extract = |r_rows: &[usize], r_cols: &[usize]| -> Mat<c64> {
            let mut m = Mat::<c64>::zeros(r_rows.len(), r_cols.len());
            for (i, &u) in r_rows.iter().enumerate() {
                for (j, &v) in r_cols.iter().enumerate() {
                    m[(i, j)] = g[(u, v)];
                }
            }
            m
        };
        let s_ac = extract(&patches[a], &patches[c]);
        let s_cb = extract(&patches[c], &patches[b]);
        let s_ba = extract(&patches[b], &patches[a]);

        let mut tmp = Mat::<c64>::zeros(ma, mb);
        matmul(
            tmp.as_mut(),
            Accum::Replace,
            s_ac.as_ref(),
            s_cb.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        let mut w_orig = Mat::<c64>::zeros(ma, ma);
        matmul(
            w_orig.as_mut(),
            Accum::Replace,
            tmp.as_ref(),
            s_ba.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );

        // Rotated links S'_{xy} = (V'_x)^H * G * V'_y directly from rotated frames.
        let rot_link = |x: usize, y: usize| -> Mat<c64> {
            let mut g_vy = Mat::<c64>::zeros(n, patches[y].len());
            matmul(
                g_vy.as_mut(),
                Accum::Replace,
                g.as_ref(),
                v_rot[y].as_ref(),
                c64::new(1.0, 0.0),
                Par::rayon(0),
            );
            let mut s_xy = Mat::<c64>::zeros(patches[x].len(), patches[y].len());
            matmul(
                s_xy.as_mut(),
                Accum::Replace,
                v_rot[x].adjoint(),
                g_vy.as_ref(),
                c64::new(1.0, 0.0),
                Par::rayon(0),
            );
            s_xy
        };
        let sp_ac = rot_link(a, c);
        let sp_cb = rot_link(c, b);
        let sp_ba = rot_link(b, a);

        let mut tmpp = Mat::<c64>::zeros(ma, mb);
        matmul(
            tmpp.as_mut(),
            Accum::Replace,
            sp_ac.as_ref(),
            sp_cb.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        let mut w_rot = Mat::<c64>::zeros(ma, ma);
        matmul(
            w_rot.as_mut(),
            Accum::Replace,
            tmpp.as_ref(),
            sp_ba.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );

        // Check exact conjugation W'_{abc} = Omega_a^H * W_{abc} * Omega_a.
        let mut w_om = Mat::<c64>::zeros(ma, ma);
        matmul(
            w_om.as_mut(),
            Accum::Replace,
            w_orig.as_ref(),
            omegas[a].as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        let mut conj_w = Mat::<c64>::zeros(ma, ma);
        matmul(
            conj_w.as_mut(),
            Accum::Replace,
            omegas[a].adjoint(),
            w_om.as_ref(),
            c64::new(1.0, 0.0),
            Par::rayon(0),
        );
        let mut conj_sq = 0.0f64;
        let mut w_frob_sq = 0.0f64;
        for i in 0..ma {
            for j in 0..ma {
                let wij = w_orig[(i, j)];
                w_frob_sq += wij.re * wij.re + wij.im * wij.im;
                let d = w_rot[(i, j)] - conj_w[(i, j)];
                conj_sq += d.re * d.re + d.im * d.im;
            }
        }
        let holonomy_conj_frob_err = conj_sq.sqrt();
        let w_frob = w_frob_sq.sqrt().max(1.0);
        assert!(
            holonomy_conj_frob_err / w_frob < 1e-12,
            "Gauge conjugation rel err = {:.3e} (abs={holonomy_conj_frob_err:.3e}, ||W||_F={w_frob:.3e}) >= 1e-12",
            holonomy_conj_frob_err / w_frob
        );

        // Scalar traces Phi = Im(Tr(W)) and Hermitian curvature operators F = (W - W^H)/(2i).
        let mut phi_orig = 0.0f64;
        let mut phi_rot = 0.0f64;
        let mut f_orig = Mat::<c64>::zeros(ma, ma);
        let mut f_rot = Mat::<c64>::zeros(ma, ma);
        let mut f_frob_sq = 0.0f64;
        for i in 0..ma {
            phi_orig += w_orig[(i, i)].im;
            phi_rot += w_rot[(i, i)].im;
            for j in 0..ma {
                // (z - w*) / (2i) = ((z.im + w.im)/2, -(z.re - w.re)/2)
                let d0 = w_orig[(i, j)] - w_orig[(j, i)].conj();
                let f0 = c64::new(0.5 * d0.im, -0.5 * d0.re);
                f_orig[(i, j)] = f0;
                f_frob_sq += f0.re * f0.re + f0.im * f0.im;

                let d1 = w_rot[(i, j)] - w_rot[(j, i)].conj();
                f_rot[(i, j)] = c64::new(0.5 * d1.im, -0.5 * d1.re);
            }
        }
        let phi_abs_err = (phi_rot - phi_orig).abs();
        assert!(
            phi_abs_err < 1e-12,
            "Gauge scalar flux err = {phi_abs_err:.3e} >= 1e-12"
        );

        let mut e0 = f_orig
            .self_adjoint_eigenvalues(Side::Lower)
            .expect("EVD of F_orig failed");
        let mut e1 = f_rot
            .self_adjoint_eigenvalues(Side::Lower)
            .expect("EVD of F_rot failed");
        e0.sort_by(f64::total_cmp);
        e1.sort_by(f64::total_cmp);
        let spec_max_abs_err = e0
            .iter()
            .zip(e1.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f64, f64::max);
        assert!(
            spec_max_abs_err < 1e-12,
            "Gauge spectrum err = {spec_max_abs_err:.3e} >= 1e-12"
        );

        let _ = mc;
        reports.push(GaugeInvarianceTriangleReport {
            group_label: group_label.to_string(),
            triangle: [a, b, c],
            patch_dim: ma,
            max_omega_unitarity_err: max_omega_err,
            phi_orig,
            phi_rot,
            phi_abs_err,
            holonomy_conj_frob_err,
            spec_max_abs_err,
            f_frob_norm: f_frob_sq.sqrt(),
            f_min_eig: e0[0],
            f_max_eig: e0[ma - 1],
        });
    }
    reports
}
```

### `src/conj4/covers.rs` (420 lines)

```rust
use faer::c64;
use incommensurate_cut_experiment::group::{PslGraph, WeightScheme};

use crate::conj2::weyl::{CutUniformityAudit, InducedSparseGraph, VertexCoord};
use crate::conj4::hodge::{HodgeEngine, SimplicialNerve};
use crate::round5::amenable::P3Graph;

/// Build Uncut 2D crystal p3_m (100% occupancy) without modifying prior modules.
pub fn build_p3_uncut(m: u32, scheme: WeightScheme) -> InducedSparseGraph {
    let g = P3Graph::new(m);
    let n = g.n();
    let mut deg = vec![6u8; n];
    let mut adj_idx = vec![[0usize; 6]; n];
    let mut adj_w = vec![[c64::new(0.0, 0.0); 6]; n];
    let mut coords = Vec::with_capacity(n);
    for u in 0..n {
        let e = g.vertices[u];
        coords.push(VertexCoord {
            x: e.x,
            y: e.y,
            z: 0,
            r: e.r,
            orig_id: u,
        });
        for (k, &(v, gen)) in g.neighbors[u].iter().enumerate() {
            adj_idx[u][k] = v;
            adj_w[u][k] = scheme.weight_c64(gen);
        }
        deg[u] = 6;
    }
    let audit = CutUniformityAudit {
        group_label: format!("p3_{m}"),
        cut_label: "uncut".to_string(),
        spatial_dim: 2,
        m,
        n_total: n,
        m_cut: n,
        m_gc: n,
        gc_fraction_of_cut: 1.0,
        n_components: 1,
        mean_degree: 6.0,
        cell4_min_count: None,
        cell4_max_count: None,
        cell4_target_count: None,
        cell4_min_frac_of_cell: None,
        cell4_max_frac_of_cell: None,
    };
    let ig = InducedSparseGraph {
        group_label: format!("p3_{m}"),
        cut_label: "uncut".to_string(),
        spatial_dim: 2,
        m,
        scheme,
        dim: n,
        deg,
        adj_idx,
        adj_w,
        coords,
        audit,
    };
    ig.verify_hermitian_and_connected();
    ig
}

/// Convert an ordered triple [p, q, r] into sorted 2-simplex [a, b, c] and permutation sign (+1/-1).
pub fn orient_triangle(tri: [usize; 3]) -> ([usize; 3], f64) {
    let [mut x, mut y, mut z] = tri;
    let mut sign = 1.0f64;
    if x > y {
        std::mem::swap(&mut x, &mut y);
        sign = -sign;
    }
    if y > z {
        std::mem::swap(&mut y, &mut z);
        sign = -sign;
    }
    if x > y {
        std::mem::swap(&mut x, &mut y);
        sign = -sign;
    }
    assert!(x < y && y < z, "Degenerate triangle {tri:?}");
    ([x, y, z], sign)
}

/// Half-torus overlapping interval membership for 1D coordinate c in 0..m with L patches:
/// I_k = { (k * (m / L) + j) % m : j in 0..(m / 2) }.
fn build_1d_intervals(m: usize, l: usize) -> Vec<Vec<bool>> {
    assert_eq!(m % l, 0, "m={m} must be divisible by L={l}");
    assert_eq!(m % 2, 0, "m={m} must be even");
    let step = m / l;
    let half = m / 2;
    let mut intervals = vec![vec![false; m]; l];
    for k in 0..l {
        for j in 0..half {
            intervals[k][(k * step + j) % m] = true;
        }
    }
    intervals
}

/// 3D Leray torus cover (K = L^3 patches) with optional exact atomic blocks (when L = 4).
pub struct LerayCover3D {
    pub l: usize,
    pub patches: Vec<Vec<usize>>,
    /// Exact disjoint L^3 atomic blocks (populated when L = 4, where each patch is 2x2x2 blocks).
    pub atomic_blocks: Option<(Vec<Vec<usize>>, Vec<Vec<usize>>)>,
}

/// Build the 3D Leray half-torus cover on an `InducedSparseGraph` (c3_m or Heis_3(Z/mZ)).
pub fn build_leray_cover_3d(graph: &InducedSparseGraph, l: usize) -> LerayCover3D {
    assert_eq!(graph.spatial_dim, 3);
    let m = graph.m as usize;
    let intervals = build_1d_intervals(m, l);
    let k_tot = l * l * l;
    let mut patches = vec![Vec::new(); k_tot];

    for (u, c) in graph.coords.iter().enumerate() {
        let x = c.x as usize;
        let y = c.y as usize;
        let z = c.z as usize;
        for i in 0..l {
            if !intervals[i][x] {
                continue;
            }
            for j in 0..l {
                if !intervals[j][y] {
                    continue;
                }
                for k in 0..l {
                    if intervals[k][z] {
                        patches[(i * l + j) * l + k].push(u);
                    }
                }
            }
        }
    }

    let atomic_blocks = if l == 4 {
        let step = m / 4;
        let mut blocks = vec![Vec::new(); 64];
        for (u, c) in graph.coords.iter().enumerate() {
            let bx = (c.x as usize) / step;
            let by = (c.y as usize) / step;
            let bz = (c.z as usize) / step;
            blocks[(bx * 4 + by) * 4 + bz].push(u);
        }
        let mut patch_blocks = vec![Vec::with_capacity(8); 64];
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    let pid = (i * 4 + j) * 4 + k;
                    for dx in 0..2 {
                        for dy in 0..2 {
                            for dz in 0..2 {
                                let bid = (((i + dx) % 4) * 4 + ((j + dy) % 4)) * 4 + ((k + dz) % 4);
                                patch_blocks[pid].push(bid);
                            }
                        }
                    }
                }
            }
        }
        Some((blocks, patch_blocks))
    } else {
        None
    };

    LerayCover3D {
        l,
        patches,
        atomic_blocks,
    }
}

/// Build the 2D Leray half-torus cover (K = L^2 patches) on p3_m.
pub struct LerayCover2D {
    pub l: usize,
    pub patches: Vec<Vec<usize>>,
    pub atomic_blocks: Option<(Vec<Vec<usize>>, Vec<Vec<usize>>)>,
}

pub fn build_leray_cover_2d(graph: &InducedSparseGraph, l: usize) -> LerayCover2D {
    assert_eq!(graph.spatial_dim, 2);
    let m = graph.m as usize;
    let intervals = build_1d_intervals(m, l);
    let k_tot = l * l;
    let mut patches = vec![Vec::new(); k_tot];

    for (u, c) in graph.coords.iter().enumerate() {
        let x = c.x as usize;
        let y = c.y as usize;
        for i in 0..l {
            if !intervals[i][x] {
                continue;
            }
            for j in 0..l {
                if intervals[j][y] {
                    patches[i * l + j].push(u);
                }
            }
        }
    }

    let atomic_blocks = if l == 4 {
        let step = m / 4;
        let mut blocks = vec![Vec::new(); 16];
        for (u, c) in graph.coords.iter().enumerate() {
            let bx = (c.x as usize) / step;
            let by = (c.y as usize) / step;
            blocks[bx * 4 + by].push(u);
        }
        let mut patch_blocks = vec![Vec::with_capacity(4); 16];
        for i in 0..4 {
            for j in 0..4 {
                let pid = i * 4 + j;
                for dx in 0..2 {
                    for dy in 0..2 {
                        let bid = ((i + dx) % 4) * 4 + ((j + dy) % 4);
                        patch_blocks[pid].push(bid);
                    }
                }
            }
        }
        Some((blocks, patch_blocks))
    } else {
        None
    };

    LerayCover2D {
        l,
        patches,
        atomic_blocks,
    }
}

/// Construct a closed oriented 2-torus simplicial cycle Z in R^{N_2} for plane:
///   plane = 0 -> yz plane at fixed i0 (right-handed normal +x)
///   plane = 1 -> zx plane at fixed j0 (right-handed normal +y)
///   plane = 2 -> xy plane at fixed k0 (right-handed normal +z)
pub fn build_3d_torus_2cycle(
    engine: &HodgeEngine,
    l: usize,
    plane: usize,
    slice_idx: usize,
) -> Vec<f64> {
    let pid = |i: usize, j: usize, k: usize| -> usize { ((i % l) * l + (j % l)) * l + (k % l) };
    let mut z = vec![0.0f64; engine.nerve.s2.len()];
    for a in 0..l {
        for b in 0..l {
            let (v00, v10, v11, v01) = match plane {
                0 => (
                    pid(slice_idx, a, b),
                    pid(slice_idx, a + 1, b),
                    pid(slice_idx, a + 1, b + 1),
                    pid(slice_idx, a, b + 1),
                ),
                1 => (
                    pid(b, slice_idx, a),
                    pid(b, slice_idx, a + 1),
                    pid(b + 1, slice_idx, a + 1),
                    pid(b + 1, slice_idx, a),
                ),
                2 => (
                    pid(a, b, slice_idx),
                    pid(a + 1, b, slice_idx),
                    pid(a + 1, b + 1, slice_idx),
                    pid(a, b + 1, slice_idx),
                ),
                _ => panic!("Invalid plane index {plane}"),
            };
            for tri in [[v00, v10, v11], [v00, v11, v01]] {
                let (sorted, sign) = orient_triangle(tri);
                let idx = engine
                    .nerve
                    .index_of_2simplex(sorted)
                    .expect("Torus 2-cycle simplex missing from nerve");
                z[idx] += sign;
            }
        }
    }
    // Hard-assert exact closed 2-cycle: ||d_1^T * Z||_max == 0.0.
    let bdry = engine.apply_d1_transpose(&z);
    let bdry_max = bdry.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
    assert_eq!(
        bdry_max, 0.0,
        "3D torus 2-cycle (plane={plane}, slice={slice_idx}) not closed: max={bdry_max}"
    );
    z
}

/// Construct the closed oriented 2-torus fundamental 2-cycle Z_xy on 2D Leray cover (K = L^2).
pub fn build_2d_torus_2cycle(engine: &HodgeEngine, l: usize) -> Vec<f64> {
    let pid = |i: usize, j: usize| -> usize { (i % l) * l + (j % l) };
    let mut z = vec![0.0f64; engine.nerve.s2.len()];
    for i in 0..l {
        for j in 0..l {
            let v00 = pid(i, j);
            let v10 = pid(i + 1, j);
            let v11 = pid(i + 1, j + 1);
            let v01 = pid(i, j + 1);
            for tri in [[v00, v10, v11], [v00, v11, v01]] {
                let (sorted, sign) = orient_triangle(tri);
                let idx = engine
                    .nerve
                    .index_of_2simplex(sorted)
                    .expect("2D torus 2-cycle simplex missing from nerve");
                z[idx] += sign;
            }
        }
    }
    let bdry = engine.apply_d1_transpose(&z);
    let bdry_max = bdry.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
    assert_eq!(bdry_max, 0.0, "2D torus 2-cycle not closed: max={bdry_max}");
    z
}

/// Exact 4-fold Incommensurate algebraic cover (K = 8 half-cuts, sum_a P_a = 4 I) on PSL(2, F_q).
pub fn build_psl_4fold_inc_cover(graph: &PslGraph) -> Vec<Vec<usize>> {
    let n = graph.n();
    let q = graph.q as u64;
    assert_eq!(n % 2, 0);
    let half = n / 2;
    let mut patches = Vec::with_capacity(8);

    for j in 0..4 {
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&u| {
            let x = graph.vertices[u];
            let a = x.a as u64;
            let b = x.b as u64;
            let c = x.c as u64;
            let d = x.d as u64;
            let key = match j {
                0 => 4 * a + 6 * b + 8 * c + 9 * d,
                1 => 9 * a + 4 * b + 6 * c + 8 * d,
                2 => 8 * a + 9 * b + 4 * c + 6 * d,
                3 => 6 * a + 8 * b + 9 * c + 4 * d + 12 * ((a * b + c * d) % q),
                _ => unreachable!(),
            };
            (key, x.idx(graph.q))
        });
        let mut r0 = order[..half].to_vec();
        let mut r1 = order[half..].to_vec();
        r0.sort_unstable();
        r1.sort_unstable();
        patches.push(r0);
        patches.push(r1);
    }
    verify_uniform_cover(n, &patches, 4);
    patches
}

/// Exact 4-fold Commensurate Borel cover (K = 8 shifted Borel coset half-cuts, sum_a P_a = 4 I).
pub fn build_psl_4fold_borel_cover(graph: &PslGraph) -> Vec<Vec<usize>> {
    let n = graph.n();
    let q = graph.q;
    let half = n / 2;
    let mod_c = q + 1;
    let half_c = mod_c / 2;
    let step = q / 4;
    let mut patches = Vec::with_capacity(8);

    for j in 0..4u32 {
        let shift = j * step;
        let mut r0 = Vec::with_capacity(half);
        let mut r1 = Vec::with_capacity(half);
        for u in 0..n {
            let rho = graph.vertices[u].rho(q);
            if (rho + shift) % mod_c < half_c {
                r0.push(u);
            } else {
                r1.push(u);
            }
        }
        assert_eq!(r0.len(), half, "Borel half-cut {j} size mismatch");
        assert_eq!(r1.len(), half, "Borel complement {j} size mismatch");
        patches.push(r0);
        patches.push(r1);
    }
    verify_uniform_cover(n, &patches, 4);
    patches
}

/// Hard-assert that sum_a P_a = k_fold * I_V pointwise on every vertex u in 0..n.
pub fn verify_uniform_cover(n: usize, patches: &[Vec<usize>], k_fold: usize) {
    let mut counts = vec![0usize; n];
    for p in patches {
        for &u in p {
            counts[u] += 1;
        }
    }
    for (u, &c) in counts.iter().enumerate() {
        assert_eq!(c, k_fold, "Uniform {k_fold}-fold cover violated at vertex {u}: got {c}");
    }
}

/// Dot product of two cochain/cycle vectors in canonical index order.
pub fn dot_f64(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let mut acc = 0.0f64;
    for i in 0..a.len() {
        acc += a[i] * b[i];
    }
    acc
}

/// Build the exact 3-vertex chiral triangle witness H_tri (H_{01} = H_{12} = H_{20} = +i)
/// and singleton patch projectors P_0, P_1, P_2 matching Lean `ChiralTriangleFlux.lean`.
pub fn chiral_triangle_adj() -> Vec<Vec<(usize, c64)>> {
    vec![
        vec![(1, c64::new(0.0, 1.0)), (2, c64::new(0.0, -1.0))],
        vec![(0, c64::new(0.0, -1.0)), (2, c64::new(0.0, 1.0))],
        vec![(0, c64::new(0.0, 1.0)), (1, c64::new(0.0, -1.0))],
    ]
}

/// Check exact Leray nerve helper (re-exported for convenience).
pub fn build_nerve_and_verify(n_verts: usize, patches: &[Vec<usize>]) -> SimplicialNerve {
    SimplicialNerve::from_patches(n_verts, patches)
}
```

### `src/bin/conj4_round1.rs` (946 lines)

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
#[path = "../conj2_r2/mod.rs"]
mod conj2_r2;
#[path = "../conj4/mod.rs"]
mod conj4;

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::time::Instant;

use incommensurate_cut_experiment::group::{PslGraph, WeightScheme};
use serde::Serialize;

use conj2::weyl::{build_c3_uncut, build_c3_weyl, build_heis_weyl, build_p3_weyl, InducedSparseGraph};
use conj2_r2::subriem::{build_c3_weyl_frac, build_heis_uncut, build_p3_weyl_frac};
use conj4::covers::{
    build_2d_torus_2cycle, build_3d_torus_2cycle, build_leray_cover_2d, build_leray_cover_3d,
    build_p3_uncut, build_psl_4fold_borel_cover, build_psl_4fold_inc_cover, dot_f64,
};
use conj4::hodge::{HodgeCache, HodgeDecompositionReport, SimplicialNerve};
use conj4::wilson::{
    audit_nonabelian_gauge_invariance, compute_cech_flux_block_exact, compute_cech_flux_direct,
    compute_resolvent_induced, compute_resolvent_psl, verify_uniform_cover_divergence,
    BareResolvent, GaugeInvarianceTriangleReport,
};

#[derive(Serialize)]
struct Track1SystemReport {
    run_id: String,
    group_label: String,
    cut_label: String,
    condition: String,
    scheme: String,
    spatial_dim: usize,
    m: u32,
    dim_gc: usize,
    cover_l: usize,
    e0: f64,
    inv_rel_res: f64,
    herm_err: f64,
    hodge: HodgeDecompositionReport,
    c_yz: f64,
    c_zx: f64,
    c_xy: f64,
    c_harm_norm: f64,
    cos_111: Option<f64>,
    vert_horiz_ratio: Option<f64>,
    max_slice_drift: f64,
    slice_periods_yz: Vec<f64>,
    slice_periods_zx: Vec<f64>,
    slice_periods_xy: Vec<f64>,
    elapsed_seconds: f64,
}

#[derive(Serialize)]
struct Track2SystemReport {
    run_id: String,
    group_label: String,
    cut_label: String,
    condition: String,
    scheme: String,
    q: u32,
    n_total: usize,
    e0: f64,
    inv_rel_res: f64,
    herm_err: f64,
    cech_hodge: HodgeDecompositionReport,
    complete_hodge: HodgeDecompositionReport,
    uniform_cover_div_max_err: f64,
    uniform_cover_div_max_rhs: f64,
    elapsed_seconds: f64,
}

#[derive(Serialize)]
struct Conj4Metadata {
    experiment_name: String,
    e0_default: f64,
    e0_shifts: Vec<f64>,
    n_track1_systems: usize,
    n_track2_systems: usize,
    n_gauge_triangles: usize,
    total_wall_seconds: f64,
}

#[derive(Serialize)]
struct Conj4MetricsPayload {
    metadata: Conj4Metadata,
    track1_systems: Vec<Track1SystemReport>,
    track2_systems: Vec<Track2SystemReport>,
    gauge_invariance_audit: Vec<GaugeInvarianceTriangleReport>,
}

fn scheme_str(s: WeightScheme) -> &'static str {
    match s {
        WeightScheme::Chiral => "Chiral",
        WeightScheme::Real => "Real",
    }
}

#[allow(clippy::too_many_arguments)]
fn run_track1_system(
    run_id: &str,
    condition: &str,
    graph: &InducedSparseGraph,
    cover_l: usize,
    e0: f64,
    cache: &mut HodgeCache,
    dump_cochains: bool,
    cochain_writer: &mut BufWriter<File>,
) -> Track1SystemReport {
    let t0 = Instant::now();
    let res = compute_resolvent_induced(graph, e0);

    let (nerve, patches, atomic_opt) = if graph.spatial_dim == 3 {
        let cov = build_leray_cover_3d(graph, cover_l);
        let nrv = SimplicialNerve::from_patches(graph.dim, &cov.patches);
        (nrv, cov.patches, cov.atomic_blocks)
    } else {
        let cov = build_leray_cover_2d(graph, cover_l);
        let nrv = SimplicialNerve::from_patches(graph.dim, &cov.patches);
        (nrv, cov.patches, cov.atomic_blocks)
    };

    let engine = cache.get_or_build(nerve);
    if graph.spatial_dim == 3 {
        assert_eq!(
            engine.betti,
            [1, 3, 3, 1],
            "{run_id}: expected 3D Leray Betti [1,3,3,1], got {:?}",
            engine.betti
        );
    } else {
        assert_eq!(
            engine.betti,
            [1, 2, 1, 0],
            "{run_id}: expected 2D Leray Betti [1,2,1,0], got {:?}",
            engine.betti
        );
    }

    let phi = if let Some((ref blocks, ref patch_blocks)) = atomic_opt {
        compute_cech_flux_block_exact(&res, &patches, blocks, patch_blocks, &engine.nerve.s2)
    } else {
        compute_cech_flux_direct(&res, &patches, &engine.nerve.s2)
    };

    let hv = engine.decompose(&phi);
    if graph.scheme == WeightScheme::Real {
        assert_eq!(
            hv.report.phi_norm2, 0.0,
            "{run_id}: T-symmetric Real control must have ||Phi||_2 == 0.0"
        );
    }

    // Compute slice-invariant fundamental 2-torus harmonic periods.
    let (
        c_yz,
        c_zx,
        c_xy,
        c_harm_norm,
        cos_111,
        vert_horiz_ratio,
        max_slice_drift,
        slice_periods_yz,
        slice_periods_zx,
        slice_periods_xy,
    ) = if graph.spatial_dim == 3 {
        let mut p_yz = Vec::with_capacity(cover_l);
        let mut p_zx = Vec::with_capacity(cover_l);
        let mut p_xy = Vec::with_capacity(cover_l);
        for s0 in 0..cover_l {
            let z_yz = build_3d_torus_2cycle(engine, cover_l, 0, s0);
            let z_zx = build_3d_torus_2cycle(engine, cover_l, 1, s0);
            let z_xy = build_3d_torus_2cycle(engine, cover_l, 2, s0);
            p_yz.push(dot_f64(&hv.phi_harm, &z_yz));
            p_zx.push(dot_f64(&hv.phi_harm, &z_zx));
            p_xy.push(dot_f64(&hv.phi_harm, &z_xy));
        }
        let cyz = p_yz[0];
        let czx = p_zx[0];
        let cxy = p_xy[0];
        let mut drift = 0.0f64;
        for s0 in 1..cover_l {
            drift = drift
                .max((p_yz[s0] - cyz).abs())
                .max((p_zx[s0] - czx).abs())
                .max((p_xy[s0] - cxy).abs());
        }
        let cnorm = (cyz * cyz + czx * czx + cxy * cxy).sqrt();
        assert!(
            drift <= 1e-11 * cnorm.max(1.0),
            "{run_id}: homological slice invariance violated! max_drift = {drift:.3e} (|C|={cnorm:.3e})"
        );
        let cos111 = if cnorm > 1e-15 {
            Some((cyz + czx + cxy).abs() / (3.0f64.sqrt() * cnorm))
        } else {
            None
        };
        let horiz_rms = (0.5 * (cyz * cyz + czx * czx)).sqrt();
        let vh = if horiz_rms > 1e-15 {
            Some(cxy.abs() / horiz_rms)
        } else {
            None
        };
        (cyz, czx, cxy, cnorm, cos111, vh, drift, p_yz, p_zx, p_xy)
    } else {
        let z_xy = build_2d_torus_2cycle(engine, cover_l);
        let cxy = dot_f64(&hv.phi_harm, &z_xy);
        (
            0.0,
            0.0,
            cxy,
            cxy.abs(),
            None,
            None,
            0.0,
            Vec::new(),
            Vec::new(),
            vec![cxy],
        )
    };

    if dump_cochains {
        for (idx, &[a, b, c]) in engine.nerve.s2.iter().enumerate() {
            writeln!(
                cochain_writer,
                "{run_id},{idx},{a},{b},{c},{:.10e},{:.10e},{:.10e},{:.10e}",
                phi[idx], hv.phi_exact[idx], hv.phi_coexact[idx], hv.phi_harm[idx]
            )
            .unwrap();
        }
    }

    let elapsed = t0.elapsed().as_secs_f64();
    println!(
        "[T1] {:28} | M={:4} L={} E0={:+.3} | b={:?} | ||Phi||={:.4e} | f=({:.4}, {:.4}, {:.4}) | B_rel={:.4} | C=({:+.4e}, {:+.4e}, {:+.4e}) cos111={} vh={} drift={:.2e} | {:.2}s",
        run_id,
        graph.dim,
        cover_l,
        e0,
        hv.report.betti,
        hv.report.phi_norm2,
        hv.report.f_exact,
        hv.report.f_coexact,
        hv.report.f_harm,
        hv.report.bianchi_rel,
        c_yz,
        c_zx,
        c_xy,
        cos_111.map_or("---".to_string(), |v| format!("{v:.4}")),
        vert_horiz_ratio.map_or("---".to_string(), |v| format!("{v:.3}")),
        max_slice_drift,
        elapsed
    );

    Track1SystemReport {
        run_id: run_id.to_string(),
        group_label: graph.group_label.clone(),
        cut_label: graph.cut_label.clone(),
        condition: condition.to_string(),
        scheme: scheme_str(graph.scheme).to_string(),
        spatial_dim: graph.spatial_dim,
        m: graph.m,
        dim_gc: graph.dim,
        cover_l,
        e0,
        inv_rel_res: res.inv_rel_res(),
        herm_err: res.herm_err(),
        hodge: hv.report,
        c_yz,
        c_zx,
        c_xy,
        c_harm_norm,
        cos_111,
        vert_horiz_ratio,
        max_slice_drift,
        slice_periods_yz,
        slice_periods_zx,
        slice_periods_xy,
        elapsed_seconds: elapsed,
    }
}

#[allow(clippy::too_many_arguments)]
fn run_track2_system(
    run_id: &str,
    cut_label: &str,
    condition: &str,
    graph: &PslGraph,
    scheme: WeightScheme,
    patches: &[Vec<usize>],
    res: &BareResolvent,
    e0: f64,
    cache: &mut HodgeCache,
    dump_cochains: bool,
    cochain_writer: &mut BufWriter<File>,
) -> Track2SystemReport {
    let t0 = Instant::now();
    let n = graph.n();

    // 1. Exact Cech nerve N(R) Hodge decomposition.
    let cech_nerve = SimplicialNerve::from_patches(n, patches);
    let cech_engine = cache.get_or_build(cech_nerve);
    let phi_cech = compute_cech_flux_direct(res, patches, &cech_engine.nerve.s2);
    let hv_cech = cech_engine.decompose(&phi_cech);
    if scheme == WeightScheme::Real {
        assert_eq!(hv_cech.report.phi_norm2, 0.0);
    }

    if dump_cochains {
        for (idx, &[a, b, c]) in cech_engine.nerve.s2.iter().enumerate() {
            writeln!(
                cochain_writer,
                "{run_id},{idx},{a},{b},{c},{:.10e},{:.10e},{:.10e},{:.10e}",
                phi_cech[idx],
                hv_cech.phi_exact[idx],
                hv_cech.phi_coexact[idx],
                hv_cech.phi_harm[idx]
            )
            .unwrap();
        }
    }

    // 2. Complete-nerve K_8 Hodge decomposition & exact 4-fold uniform cover divergence identity.
    let comp_nerve = SimplicialNerve::complete(patches.len());
    let comp_engine = cache.get_or_build(comp_nerve);
    let phi_comp = compute_cech_flux_direct(res, patches, &comp_engine.nerve.s2);
    let hv_comp = comp_engine.decompose(&phi_comp);
    let d1t_comp = comp_engine.apply_d1_transpose(&phi_comp);
    let (div_max_err, div_max_rhs) = verify_uniform_cover_divergence(
        res,
        patches,
        4.0,
        &comp_engine.nerve,
        &phi_comp,
        &d1t_comp,
    );
    assert!(
        div_max_err / div_max_rhs.max(1.0) < 1e-12,
        "{run_id}: 4-fold uniform cover divergence identity failed: err={div_max_err:.3e}, max_rhs={div_max_rhs:.3e}"
    );

    let elapsed = t0.elapsed().as_secs_f64();
    println!(
        "[T2] {:22} | q={:2} N={:4} | Cech N=({},{},{},{}) b={:?} ||Phi||={:.4e} f=({:.4}, {:.4}, {:.4}) B_rel={:.4} | K8 f=({:.4}, {:.4}, {:.4}) div_id_err={:.2e} | {:.2}s",
        run_id,
        graph.q,
        n,
        hv_cech.report.n0,
        hv_cech.report.n1,
        hv_cech.report.n2,
        hv_cech.report.n3,
        hv_cech.report.betti,
        hv_cech.report.phi_norm2,
        hv_cech.report.f_exact,
        hv_cech.report.f_coexact,
        hv_cech.report.f_harm,
        hv_cech.report.bianchi_rel,
        hv_comp.report.f_exact,
        hv_comp.report.f_coexact,
        hv_comp.report.f_harm,
        div_max_err,
        elapsed
    );

    Track2SystemReport {
        run_id: run_id.to_string(),
        group_label: format!("PSL(2,F_{})", graph.q),
        cut_label: cut_label.to_string(),
        condition: condition.to_string(),
        scheme: scheme_str(scheme).to_string(),
        q: graph.q,
        n_total: n,
        e0,
        inv_rel_res: res.inv_rel_res(),
        herm_err: res.herm_err(),
        cech_hodge: hv_cech.report,
        complete_hodge: hv_comp.report,
        uniform_cover_div_max_err: div_max_err,
        uniform_cover_div_max_rhs: div_max_rhs,
        elapsed_seconds: elapsed,
    }
}

fn main() {
    let t_global = Instant::now();
    fs::create_dir_all("results").expect("Failed to create results/");

    let mut cache = HodgeCache::new();
    let mut cochain_writer = BufWriter::new(
        File::create("results/conj4_round1_hodge_cochains.csv")
            .expect("Failed to create hodge_cochains CSV"),
    );
    writeln!(
        cochain_writer,
        "run_id,simplex_idx,a,b,c,phi,phi_exact,phi_coexact,phi_harm"
    )
    .unwrap();

    println!("==========================================================================================");
    println!("CONJECTURE 4 (ROUND 1): ZERO-SCAFFOLDING CECH-WILSON CURVATURE & COMBINATORIAL HODGE SWEEP");
    println!("==========================================================================================");

    let mut track1 = Vec::new();
    let e0_half = 0.5f64;
    let e0_m13 = -1.0 / 3.0;
    let e0_p13 = 1.0 / 3.0;

    // --- 1. 3D Chiral Weyl (f_R = 3/4, L = 4) ---
    let g_c3_8_d34 = build_c3_weyl(8, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "D_c3_8_weyl_f34_L4_e05",
        "D_chiral_weyl_3d",
        &g_c3_8_d34,
        4,
        e0_half,
        &mut cache,
        true,
        &mut cochain_writer,
    ));

    let g_c3_12_d34 = build_c3_weyl(12, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "D_c3_12_weyl_f34_L4_e05",
        "D_chiral_weyl_3d",
        &g_c3_12_d34,
        4,
        e0_half,
        &mut cache,
        true,
        &mut cochain_writer,
    ));

    // --- 2. 3D Stronger-Vacancy Chiral Weyl (f_R = 5/8, L = 4) ---
    let g_c3_8_d58 = build_c3_weyl_frac(8, 5, 8, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "D_c3_8_weyl_f58_L4_e05",
        "D_chiral_weyl_3d_f58",
        &g_c3_8_d58,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));

    let g_c3_12_d58 = build_c3_weyl_frac(12, 5, 8, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "D_c3_12_weyl_f58_L4_e05",
        "D_chiral_weyl_3d_f58",
        &g_c3_12_d58,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));

    // --- 3. Cover-Refinement (L=3 on c3_12) & Rational Shift Sweep (E_0 in {-1/3, +1/3, +1/2}) ---
    track1.push(run_track1_system(
        "D_c3_12_weyl_f34_L3_e05",
        "D_chiral_weyl_3d_L3",
        &g_c3_12_d34,
        3,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    track1.push(run_track1_system(
        "D_c3_8_weyl_f34_L4_em13",
        "D_chiral_weyl_3d_shift",
        &g_c3_8_d34,
        4,
        e0_m13,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    track1.push(run_track1_system(
        "D_c3_8_weyl_f34_L4_ep13",
        "D_chiral_weyl_3d_shift",
        &g_c3_8_d34,
        4,
        e0_p13,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    track1.push(run_track1_system(
        "D_c3_12_weyl_f34_L3_em13",
        "D_chiral_weyl_3d_L3_shift",
        &g_c3_12_d34,
        3,
        e0_m13,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    track1.push(run_track1_system(
        "D_c3_12_weyl_f34_L3_ep13",
        "D_chiral_weyl_3d_L3_shift",
        &g_c3_12_d34,
        3,
        e0_p13,
        &mut cache,
        false,
        &mut cochain_writer,
    ));

    // --- 4. 3D Uncut Chiral Controls (L = 4) ---
    let g_c3_8_unc = build_c3_uncut(8, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "A_c3_8_uncut_L4_e05",
        "A_uncut_chiral_3d",
        &g_c3_8_unc,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_c3_12_unc = build_c3_uncut(12, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "A_c3_12_uncut_L4_e05",
        "A_uncut_chiral_3d",
        &g_c3_12_unc,
        4,
        e0_half,
        &mut cache,
        true,
        &mut cochain_writer,
    ));

    // --- 5. 3D Real +1 T-Symmetric Flatness Controls (L = 4) ---
    let g_c3_8_c34 = build_c3_weyl(8, WeightScheme::Real);
    track1.push(run_track1_system(
        "C_c3_8_weyl_f34_L4_e05",
        "C_real_weyl_3d",
        &g_c3_8_c34,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_c3_12_c34 = build_c3_weyl(12, WeightScheme::Real);
    track1.push(run_track1_system(
        "C_c3_12_weyl_f34_L4_e05",
        "C_real_weyl_3d",
        &g_c3_12_c34,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));

    // --- 6. 3D Nilpotent Sub-Riemannian Heis_3(Z/mZ) (L = 4, Chiral) ---
    let g_heis12_d34 = build_heis_weyl(12, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "D_heis12_weyl_f34_L4_e05",
        "D_heis_chiral_weyl",
        &g_heis12_d34,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_heis16_d34 = build_heis_weyl(16, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "D_heis16_weyl_f34_L4_e05",
        "D_heis_chiral_weyl",
        &g_heis16_d34,
        4,
        e0_half,
        &mut cache,
        true,
        &mut cochain_writer,
    ));
    let g_heis12_unc = build_heis_uncut(12, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "A_heis12_uncut_L4_e05",
        "A_heis_uncut_chiral",
        &g_heis12_unc,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));

    // --- 7. 2D Crystal Controls (L = 4, 16 patches, b = (1, 2, 1, 0)) ---
    let g_p3_16_d34 = build_p3_weyl(16, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "B_p3_16_weyl_f34_L4_e05",
        "B_2d_weyl_f34_chiral",
        &g_p3_16_d34,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_p3_16_d58 = build_p3_weyl_frac(16, 5, 8, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "B_p3_16_weyl_f58_L4_e05",
        "B_2d_weyl_f58_chiral",
        &g_p3_16_d58,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_p3_24_d34 = build_p3_weyl(24, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "B_p3_24_weyl_f34_L4_e05",
        "B_2d_weyl_f34_chiral",
        &g_p3_24_d34,
        4,
        e0_half,
        &mut cache,
        true,
        &mut cochain_writer,
    ));
    let g_p3_24_d58 = build_p3_weyl_frac(24, 5, 8, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "B_p3_24_weyl_f58_L4_e05",
        "B_2d_weyl_f58_chiral",
        &g_p3_24_d58,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_p3_24_unc = build_p3_uncut(24, WeightScheme::Chiral);
    track1.push(run_track1_system(
        "A_p3_24_uncut_L4_e05",
        "A_2d_uncut_chiral",
        &g_p3_24_unc,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));
    let g_p3_24_c34 = build_p3_weyl(24, WeightScheme::Real);
    track1.push(run_track1_system(
        "C_p3_24_weyl_f34_L4_e05",
        "C_2d_weyl_f34_real",
        &g_p3_24_c34,
        4,
        e0_half,
        &mut cache,
        false,
        &mut cochain_writer,
    ));

    // =========================================================================================
    // TRACK 2 — Coordinate-Free Algebraic 4-Fold Covers on PSL(2, F_13) & PSL(2, F_17)
    // =========================================================================================
    println!("\n--- TRACK 2: COORDINATE-FREE PSL(2, F_q) 4-FOLD COVERS & NON-ABELIAN U(M_a) GAUGE AUDIT ---");
    let mut track2 = Vec::new();
    let mut gauge_reports = Vec::new();

    for &q in &[13u32, 17u32] {
        let psl = PslGraph::new(q);
        let inc_patches = build_psl_4fold_inc_cover(&psl);
        let borel_patches = build_psl_4fold_borel_cover(&psl);

        let res_chiral = compute_resolvent_psl(&psl, WeightScheme::Chiral, e0_half);
        let res_real = compute_resolvent_psl(&psl, WeightScheme::Real, e0_half);

        track2.push(run_track2_system(
            &format!("D_psl{q}_inc_cover"),
            "inc_4fold",
            "D_psl_inc_cover",
            &psl,
            WeightScheme::Chiral,
            &inc_patches,
            &res_chiral,
            e0_half,
            &mut cache,
            true,
            &mut cochain_writer,
        ));
        track2.push(run_track2_system(
            &format!("C_psl{q}_inc_cover"),
            "inc_4fold",
            "C_psl_inc_cover",
            &psl,
            WeightScheme::Real,
            &inc_patches,
            &res_real,
            e0_half,
            &mut cache,
            false,
            &mut cochain_writer,
        ));
        track2.push(run_track2_system(
            &format!("B_psl{q}_borel_cover"),
            "borel_4fold",
            "B_psl_borel_cover",
            &psl,
            WeightScheme::Chiral,
            &borel_patches,
            &res_chiral,
            e0_half,
            &mut cache,
            true,
            &mut cochain_writer,
        ));

        if q == 13 {
            if let BareResolvent::Complex { ref g, .. } = res_chiral {
                let tris = [[0, 1, 2], [0, 2, 4], [1, 3, 5]];
                let reps = audit_nonabelian_gauge_invariance(
                    "PSL(2,F_13)_inc_4fold",
                    g,
                    &inc_patches,
                    &tris,
                );
                for r in &reps {
                    println!(
                        "[GAUGE] {} tri={:?} M_a={} | Phi_orig={:+.10e} Phi_rot={:+.10e} |dPhi|={:.2e} | ||W'-Om^H W Om||_F={:.2e} | max|dEig(F)|={:.2e} | ||F||_F={:.4e} eigs=[{:.3e}, {:.3e}]",
                        r.group_label,
                        r.triangle,
                        r.patch_dim,
                        r.phi_orig,
                        r.phi_rot,
                        r.phi_abs_err,
                        r.holonomy_conj_frob_err,
                        r.spec_max_abs_err,
                        r.f_frob_norm,
                        r.f_min_eig,
                        r.f_max_eig
                    );
                }
                gauge_reports.extend(reps);
            }
        }
    }

    cochain_writer.flush().unwrap();

    // Write results/conj4_round1_summary.csv
    {
        let mut sw = BufWriter::new(
            File::create("results/conj4_round1_summary.csv")
                .expect("Failed to create summary CSV"),
        );
        writeln!(
            sw,
            "track,run_id,group_label,cut_label,condition,scheme,spatial_dim,m_or_q,dim_gc,cover_l,e0,n0,n1,n2,n3,b0,b1,b2,b3,delta2_gap,phi_norm2,f_exact,f_coexact,f_harm,bianchi_norm2,bianchi_rel,div_norm2,c_yz,c_zx,c_xy,c_harm_norm,cos_111,vert_horiz_ratio,max_slice_drift,div_id_err,inv_rel_res,elapsed_s"
        )
        .unwrap();
        for r in &track1 {
            writeln!(
                sw,
                "Track1,{},{},{},{},{},{},{},{},{},{:.6},{},{},{},{},{},{},{},{},{:.6e},{:.8e},{:.8},{:.8},{:.8},{:.8e},{:.8},{:.8e},{:.8e},{:.8e},{:.8e},{:.8e},{},{},{:.3e},,{:.3e},{:.3}",
                r.run_id,
                r.group_label,
                r.cut_label,
                r.condition,
                r.scheme,
                r.spatial_dim,
                r.m,
                r.dim_gc,
                r.cover_l,
                r.e0,
                r.hodge.n0,
                r.hodge.n1,
                r.hodge.n2,
                r.hodge.n3,
                r.hodge.betti[0],
                r.hodge.betti[1],
                r.hodge.betti[2],
                r.hodge.betti[3],
                r.hodge.delta2_spectral_gap,
                r.hodge.phi_norm2,
                r.hodge.f_exact,
                r.hodge.f_coexact,
                r.hodge.f_harm,
                r.hodge.bianchi_norm2,
                r.hodge.bianchi_rel,
                r.hodge.div_norm2,
                r.c_yz,
                r.c_zx,
                r.c_xy,
                r.c_harm_norm,
                r.cos_111.map_or(String::new(), |v| format!("{v:.8}")),
                r.vert_horiz_ratio.map_or(String::new(), |v| format!("{v:.8}")),
                r.max_slice_drift,
                r.inv_rel_res,
                r.elapsed_seconds
            )
            .unwrap();
        }
        for r in &track2 {
            writeln!(
                sw,
                "Track2_Cech,{},{},{},{},{},0,{},{},4,{:.6},{},{},{},{},{},{},{},{},{:.6e},{:.8e},{:.8},{:.8},{:.8},{:.8e},{:.8},{:.8e},,,,,,,,{:.3e},{:.3e},{:.3}",
                r.run_id,
                r.group_label,
                r.cut_label,
                r.condition,
                r.scheme,
                r.q,
                r.n_total,
                r.e0,
                r.cech_hodge.n0,
                r.cech_hodge.n1,
                r.cech_hodge.n2,
                r.cech_hodge.n3,
                r.cech_hodge.betti[0],
                r.cech_hodge.betti[1],
                r.cech_hodge.betti[2],
                r.cech_hodge.betti[3],
                r.cech_hodge.delta2_spectral_gap,
                r.cech_hodge.phi_norm2,
                r.cech_hodge.f_exact,
                r.cech_hodge.f_coexact,
                r.cech_hodge.f_harm,
                r.cech_hodge.bianchi_norm2,
                r.cech_hodge.bianchi_rel,
                r.cech_hodge.div_norm2,
                r.uniform_cover_div_max_err,
                r.inv_rel_res,
                r.elapsed_seconds
            )
            .unwrap();
            writeln!(
                sw,
                "Track2_K8,{}_K8,{},{},{},{},0,{},{},4,{:.6},{},{},{},{},{},{},{},{},{:.6e},{:.8e},{:.8},{:.8},{:.8},{:.8e},{:.8},{:.8e},,,,,,,,{:.3e},{:.3e},{:.3}",
                r.run_id,
                r.group_label,
                r.cut_label,
                r.condition,
                r.scheme,
                r.q,
                r.n_total,
                r.e0,
                r.complete_hodge.n0,
                r.complete_hodge.n1,
                r.complete_hodge.n2,
                r.complete_hodge.n3,
                r.complete_hodge.betti[0],
                r.complete_hodge.betti[1],
                r.complete_hodge.betti[2],
                r.complete_hodge.betti[3],
                r.complete_hodge.delta2_spectral_gap,
                r.complete_hodge.phi_norm2,
                r.complete_hodge.f_exact,
                r.complete_hodge.f_coexact,
                r.complete_hodge.f_harm,
                r.complete_hodge.bianchi_norm2,
                r.complete_hodge.bianchi_rel,
                r.complete_hodge.div_norm2,
                r.uniform_cover_div_max_err,
                r.inv_rel_res,
                r.elapsed_seconds
            )
            .unwrap();
        }
        sw.flush().unwrap();
    }

    // Write results/conj4_round1_gauge_invariance.csv
    {
        let mut gw = BufWriter::new(
            File::create("results/conj4_round1_gauge_invariance.csv")
                .expect("Failed to create gauge_invariance CSV"),
        );
        writeln!(
            gw,
            "group_label,a,b,c,patch_dim,max_omega_unitarity_err,phi_orig,phi_rot,phi_abs_err,holonomy_conj_frob_err,spec_max_abs_err,f_frob_norm,f_min_eig,f_max_eig"
        )
        .unwrap();
        for r in &gauge_reports {
            writeln!(
                gw,
                "{},{},{},{},{},{:.3e},{:.12e},{:.12e},{:.3e},{:.3e},{:.3e},{:.8e},{:.8e},{:.8e}",
                r.group_label,
                r.triangle[0],
                r.triangle[1],
                r.triangle[2],
                r.patch_dim,
                r.max_omega_unitarity_err,
                r.phi_orig,
                r.phi_rot,
                r.phi_abs_err,
                r.holonomy_conj_frob_err,
                r.spec_max_abs_err,
                r.f_frob_norm,
                r.f_min_eig,
                r.f_max_eig
            )
            .unwrap();
        }
        gw.flush().unwrap();
    }

    let total_wall = t_global.elapsed().as_secs_f64();
    let payload = Conj4MetricsPayload {
        metadata: Conj4Metadata {
            experiment_name: "Conjecture 4 (Round 1): Zero-Scaffolding Cech-Wilson Curvature & Combinatorial Hodge Decomposition".to_string(),
            e0_default: e0_half,
            e0_shifts: vec![e0_m13, e0_p13, e0_half],
            n_track1_systems: track1.len(),
            n_track2_systems: track2.len(),
            n_gauge_triangles: gauge_reports.len(),
            total_wall_seconds: total_wall,
        },
        track1_systems: track1,
        track2_systems: track2,
        gauge_invariance_audit: gauge_reports,
    };

    let json_file = File::create("results/conj4_round1_metrics.json")
        .expect("Failed to create conj4_round1_metrics.json");
    serde_json::to_writer_pretty(BufWriter::new(json_file), &payload)
        .expect("Failed to write JSON");

    println!(
        "\nCONJECTURE 4 (ROUND 1) COMPLETE: {} Track 1 + {} Track 2 systems + {} Gauge triangles in {:.2}s.",
        payload.metadata.n_track1_systems,
        payload.metadata.n_track2_systems,
        payload.metadata.n_gauge_triangles,
        total_wall
    );
}
```

### `tests/preflight_conj4_round1.rs` (339 lines)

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
#[path = "../src/conj2_r2/mod.rs"]
mod conj2_r2;
#[path = "../src/conj4/mod.rs"]
mod conj4;

use std::process::Command;

use incommensurate_cut_experiment::group::{PslGraph, WeightScheme};

use conj2::weyl::build_c3_weyl;
use conj4::covers::{
    build_3d_torus_2cycle, build_leray_cover_3d, build_psl_4fold_inc_cover, chiral_triangle_adj,
    dot_f64,
};
use conj4::hodge::{HodgeEngine, SimplicialNerve};
use conj4::wilson::{
    audit_nonabelian_gauge_invariance, compute_cech_flux_block_exact,
    compute_cech_flux_direct, compute_cech_flux_direct_c64, compute_resolvent_induced,
    compute_resolvent_psl, compute_resolvent_sparse_c64, compute_single_triangle_flux_c64,
    verify_uniform_cover_divergence, BareResolvent,
};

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

/// Pre-flight Test C4-1:
/// 1) Exact -64/121 flux on the 3-vertex chiral triangle witness at E_0 = 1/2 (< 1e-15).
/// 2) Exact alternating cochain symmetries (cyclic invariance, swap negation, diagonal vanishing).
/// 3) Exact Leray Betti numbers b = (1, 3, 3, 1) on c3_8 (L = 4), exact block-vs-direct flux
///    equivalence (< 1e-13 across all 2816 triangles), and homological slice independence
///    |<Phi_harm, Z_xy(k0)> - C_xy| < 1e-13.
#[test]
fn test_c4_1_triangle_flux_alternating_betti_and_slice_invariance() {
    // 1. Exact -64/121 on 3-vertex chiral triangle witness H_tri at E_0 = 1/2.
    let adj = chiral_triangle_adj();
    let (g_tri, inv_res, herm_err) = compute_resolvent_sparse_c64(3, &adj, 0.5);
    assert!(inv_res < 1e-14 && herm_err < 1e-14);
    let p_tri = vec![vec![0usize], vec![1usize], vec![2usize]];
    let phi_012 = compute_single_triangle_flux_c64(&g_tri, &p_tri[0], &p_tri[1], &p_tri[2]);
    let expected = -64.0 / 121.0;
    let tri_err = (phi_012 - expected).abs();
    assert!(
        tri_err < 1e-15,
        "Chiral triangle flux = {phi_012:.16}, expected {expected:.16}, err = {tri_err:.3e}"
    );

    // 2. Exact alternating cochain symmetries on all 27 ordered triples of (0, 1, 2).
    for a in 0..3 {
        for b in 0..3 {
            for c in 0..3 {
                let val = compute_single_triangle_flux_c64(&g_tri, &p_tri[a], &p_tri[b], &p_tri[c]);
                if a == b || b == c || a == c {
                    assert!(val.abs() < 1e-15, "Diagonal flux ({a},{b},{c}) = {val:.3e} != 0");
                } else {
                    let cyc =
                        compute_single_triangle_flux_c64(&g_tri, &p_tri[b], &p_tri[c], &p_tri[a]);
                    let swp =
                        compute_single_triangle_flux_c64(&g_tri, &p_tri[a], &p_tri[c], &p_tri[b]);
                    assert!((cyc - val).abs() < 1e-15);
                    assert!((swp + val).abs() < 1e-15);
                }
            }
        }
    }

    // 3. c3_8 Chiral Weyl (f_R = 3/4, L = 4): Betti (1, 3, 3, 1), block vs direct < 1e-13, slice drift < 1e-13.
    let g_c3_8 = build_c3_weyl(8, WeightScheme::Chiral);
    let cov = build_leray_cover_3d(&g_c3_8, 4);
    let nerve = SimplicialNerve::from_patches(g_c3_8.dim, &cov.patches);
    assert_eq!(nerve.s0.len(), 64);
    assert_eq!(nerve.s1.len(), 832);
    assert_eq!(nerve.s2.len(), 2816);
    assert_eq!(nerve.s3.len(), 4288);

    let engine = HodgeEngine::new(nerve);
    assert_eq!(engine.betti, [1, 3, 3, 1]);

    let res = compute_resolvent_induced(&g_c3_8, 0.5);
    let (blocks, patch_blocks) = cov.atomic_blocks.as_ref().unwrap();
    let phi_block =
        compute_cech_flux_block_exact(&res, &cov.patches, blocks, patch_blocks, &engine.nerve.s2);
    let phi_direct = compute_cech_flux_direct(&res, &cov.patches, &engine.nerve.s2);
    let phi_norm2 = phi_direct.iter().map(|x| x * x).sum::<f64>().sqrt();
    let max_blk_abs = phi_block
        .iter()
        .zip(phi_direct.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f64, f64::max);
    let blk_rel = phi_block
        .iter()
        .zip(phi_direct.iter())
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        .sqrt()
        / phi_norm2.max(1.0);
    assert!(
        blk_rel < 1e-13,
        "Block vs direct relative flux diff = {blk_rel:.3e} (max_abs={max_blk_abs:.3e}, ||Phi||={phi_norm2:.3e}) >= 1e-13"
    );

    let hv = engine.decompose(&phi_block);
    let mut max_slice_drift = 0.0f64;
    let mut c_periods = [0.0f64; 3];
    for plane in 0..3 {
        let z0 = build_3d_torus_2cycle(&engine, 4, plane, 0);
        let p0 = dot_f64(&hv.phi_harm, &z0);
        c_periods[plane] = p0;
        for s0 in 1..4 {
            let zs = build_3d_torus_2cycle(&engine, 4, plane, s0);
            let ps = dot_f64(&hv.phi_harm, &zs);
            max_slice_drift = max_slice_drift.max((ps - p0).abs());
            // Also verify <Phi_exact, Z> == 0 to < 1e-13 relative to ||Phi_exact||_2 * ||Z||_2.
            let ex_pair = dot_f64(&hv.phi_exact, &zs).abs();
            let z_norm = zs.iter().map(|x| x * x).sum::<f64>().sqrt();
            let ex_rel = ex_pair / (hv.report.exact_norm2 * z_norm).max(1.0);
            assert!(
                ex_rel < 1e-13,
                "<Phi_exact, Z> rel = {ex_rel:.3e} (abs={ex_pair:.3e}) >= 1e-13"
            );
        }
    }
    let c_norm = (c_periods[0].powi(2) + c_periods[1].powi(2) + c_periods[2].powi(2)).sqrt();
    let slice_rel_drift = max_slice_drift / c_norm.max(1.0);
    assert!(
        slice_rel_drift < 1e-13,
        "Homological slice rel drift = {slice_rel_drift:.3e} (abs={max_slice_drift:.3e}, |C|={c_norm:.3e}) >= 1e-13"
    );

    println!(
        "Pre-flight C4-1 PASSED: tri_err={:.2e} (-64/121), Betti={:?}, block_vs_direct_rel={:.2e} (abs={:.2e}, ||Phi||={:.3e}), slice_drift_rel={:.2e} (abs={:.2e}), C=({:+.4e}, {:+.4e}, {:+.4e})",
        tri_err, engine.betti, blk_rel, max_blk_abs, phi_norm2, slice_rel_drift, max_slice_drift, c_periods[0], c_periods[1], c_periods[2]
    );
}

/// Pre-flight Test C4-2:
/// 1) Non-Abelian local U(546) gauge invariance of Phi_{abc} and full 546-eigenvalue spectrum
///    spec(F_{abc}) on PSL(2, F_13) (< 1e-13).
/// 2) Exact 4-fold uniform cover divergence identity on complete nerve K_8 (< 1e-13).
/// 3) Exact 0.000e0 bit-for-bit repeatability on c3_8 Chiral Weyl (L = 4).
#[test]
fn test_c4_2_nonabelian_gauge_invariance_divergence_and_repeatability() {
    // 1 & 2. PSL(2, F_13) 4-fold Incommensurate cover: gauge invariance + divergence identity.
    let psl13 = PslGraph::new(13);
    let inc_patches = build_psl_4fold_inc_cover(&psl13);
    let res_chiral = compute_resolvent_psl(&psl13, WeightScheme::Chiral, 0.5);
    let g_c64 = match res_chiral {
        BareResolvent::Complex { ref g, .. } => g,
        _ => unreachable!(),
    };

    let tris = [[0, 1, 2], [0, 2, 4], [1, 3, 5]];
    let gauge_reps =
        audit_nonabelian_gauge_invariance("PSL(2,F_13)_preflight", g_c64, &inc_patches, &tris);
    let mut max_phi_err = 0.0f64;
    let mut max_spec_err = 0.0f64;
    for r in &gauge_reps {
        let phi_scale = r.phi_orig.abs().max(1.0);
        assert!(
            r.phi_abs_err / phi_scale < 1e-13,
            "Gauge |dPhi|/scale = {:.3e} (abs={:.3e}) >= 1e-13 on {:?}",
            r.phi_abs_err / phi_scale,
            r.phi_abs_err,
            r.triangle
        );
        let spec_scale = r.f_max_eig.abs().max(r.f_min_eig.abs()).max(1.0);
        assert!(
            r.spec_max_abs_err / spec_scale < 1e-13,
            "Gauge max|dEig(F)|/scale = {:.3e} (abs={:.3e}) >= 1e-13 on {:?}",
            r.spec_max_abs_err / spec_scale,
            r.spec_max_abs_err,
            r.triangle
        );
        max_phi_err = max_phi_err.max(r.phi_abs_err);
        max_spec_err = max_spec_err.max(r.spec_max_abs_err);
    }

    let comp_nerve = SimplicialNerve::complete(inc_patches.len());
    let comp_engine = HodgeEngine::new(comp_nerve);
    assert_eq!(comp_engine.betti, [1, 0, 0, 0]);
    let phi_comp = compute_cech_flux_direct_c64(g_c64, &inc_patches, &comp_engine.nerve.s2);
    let d1t_comp = comp_engine.apply_d1_transpose(&phi_comp);
    let (div_err, div_rhs_max) = verify_uniform_cover_divergence(
        &res_chiral,
        &inc_patches,
        4.0,
        &comp_engine.nerve,
        &phi_comp,
        &d1t_comp,
    );
    assert!(
        div_err / div_rhs_max.max(1.0) < 1e-13,
        "4-fold uniform cover divergence rel err = {:.3e} (abs={div_err:.3e}, max_rhs={div_rhs_max:.3e}) >= 1e-13",
        div_err / div_rhs_max.max(1.0)
    );
    assert!(div_rhs_max > 1.0, "Non-trivial divergence expected, got {div_rhs_max:.3e}");

    // 3. Exact 0.000e0 bit-identical repeatability on c3_8 Chiral Weyl (L = 4).
    let run_once = || {
        let g = build_c3_weyl(8, WeightScheme::Chiral);
        let cov = build_leray_cover_3d(&g, 4);
        let nerve = SimplicialNerve::from_patches(g.dim, &cov.patches);
        let eng = HodgeEngine::new(nerve);
        let res = compute_resolvent_induced(&g, 0.5);
        let (blks, pblks) = cov.atomic_blocks.as_ref().unwrap();
        let phi = compute_cech_flux_block_exact(&res, &cov.patches, blks, pblks, &eng.nerve.s2);
        let hv = eng.decompose(&phi);
        (phi, hv.report)
    };
    let (phi1, rep1) = run_once();
    let (phi2, rep2) = run_once();
    for (a, b) in phi1.iter().zip(phi2.iter()) {
        assert_eq!(a.to_bits(), b.to_bits(), "Bit repeatability violation in Phi");
    }
    assert_eq!(rep1.f_exact.to_bits(), rep2.f_exact.to_bits());
    assert_eq!(rep1.f_coexact.to_bits(), rep2.f_coexact.to_bits());
    assert_eq!(rep1.f_harm.to_bits(), rep2.f_harm.to_bits());
    assert_eq!(rep1.bianchi_norm2.to_bits(), rep2.bianchi_norm2.to_bits());

    println!(
        "Pre-flight C4-2 PASSED: gauge |dPhi|={:.2e}, max|dEig(F)|={:.2e} (<1e-13), 4-fold div_err={:.2e} (max_rhs={:.3e}), c3_8 bit-repeat=0.000e0",
        max_phi_err, max_spec_err, div_err, div_rhs_max
    );
}

/// Pre-flight Test C4-3:
/// Verify ALL 57 pinned Conjecture 1, Conjecture 2, Conjecture 3, Lean 4 (Parts I-III),
/// and Figures 1-11 files remain bit-for-bit unchanged, and verify living `monograph_master.{tex,pdf}`
/// exist with substantial archival sizes (> 100 KB / > 500 KB) without pinning their SHA-256.
#[test]
fn test_c4_3_all_57_prior_conj1_conj2_conj3_lean_fig_sha256_and_master_nonempty() {
    let pinned: &[(&str, &str)] = &[
        // Core lockfiles, frozen Part I monograph, Figures 1-8, Conj 2 sources/results/Lean (37 files)
        ("Cargo.toml", "f56b8f74cb1a5fd343c22246d0b9aa4452dcabb10d0b2d2c60c5364e49b4cc42"),
        ("Cargo.lock", "650b49a760a4a575b6b3bc1ee9107e44b85309b857bd0a0ba974a8ee0e2d1f7b"),
        ("src/lib.rs", "5ea2a11234c30c4813f5e505a64fcee83abceb410c7b9e66b6dfeecf786e80f1"),
        ("monograph.tex", "9a76de64fbfcb7500732339291d5ccc03ea0f10765016325a1b4a2a571836025"),
        ("monograph.pdf", "9a8472e6786b2870edb4937ebf6bdec4806323369f7d3708bae3bf83fcc3b852"),
        ("figures/fig1_hyperuniform_rigidity.pdf", "0cae92ab813b4be360ab3478edfecd6ae7c076dbc4a3bad4a61e1462fe2c6b87"),
        ("figures/fig2_bulk_boundary_scar.pdf", "82dae847560cd58595915c701e9ed648841d5e14b1fe20a292bb9cd1ae9f2ec9"),
        ("figures/fig3_porter_thomas_and_whitening.pdf", "1b1258067c857e7edddf3647eea35243af4437cfab9d1cb40471295d6ec97aaa"),
        ("figures/fig4_scaling_and_dimensional_transition.pdf", "8ac0be3e23e3ceb16662095d72dc7b3d85b9b642be41781e5969d757dc90fd54"),
        ("figures/fig5_lax_memory_and_modes.pdf", "88aa01cedae929cf3d076df74df13af9f7c8a2e5cb67a11af0ef3cf297699f12"),
        ("figures/fig6_hydro_isotropy_and_2d.pdf", "d42393c0827b6debfad3f84b00242dc684904dea6df31921f3014ff1e40e02ee"),
        ("figures/fig7_shocks_and_focusing.pdf", "6736cd0714b4c1f2681bbbc80674597212c48adcef95a3a39e2a7b728cba2525"),
        ("figures/fig8_subriemannian_heis.pdf", "80d8b523833368e34d637330a479d8ec33877f9f180884b55667ece660d3a738"),
        ("scripts/build_figures.py", "b686418e5c40dc4d1f16ea12e3d81386d5dc41863d1513b5fcf008f4bb33ba65"),
        ("scripts/build_conj2_figures.py", "820151f582e878784a178fddede685c2ce3c9f691539ebf3e09596a7a53af2f6"),
        ("src/conj2/mod.rs", "06eaaa8135cc3242d283a4e93a471f3a1156b145fa59fa79a118ab045d79e0a0"),
        ("src/conj2/weyl.rs", "61fb6abfdaaa69476bc73f16905ebd680ebf555c587fdc00f5911e255d7a93b8"),
        ("src/conj2/propagator.rs", "d9a7b8a336f3fd502f10b35ee3c75365b9d7671c4bd1e29822962a830cef91ca"),
        ("src/conj2/superop.rs", "a584b109df7d1a14854cbadc8904e2eac8e81545b346c62560d7b8e173ebde21"),
        ("src/conj2/hydro.rs", "93b7601276363834955400f4dedb8a68314ecc6503e845c97233bd831a34bb77"),
        ("src/conj2_r2/mod.rs", "92946430fa5efe13aa0f95879576615fbcfb25c7844801c4b1e55ea1a11a72d7"),
        ("src/conj2_r2/shock.rs", "4a0fcc341017285cdd7596fc378f3166b5ddb34f488bed60999402b1e9776fec"),
        ("src/conj2_r2/subriem.rs", "ff95420925b7920519f45ed84941edfe51ee4c47b278411f52da3a6c24845781"),
        ("src/bin/conj2_round1.rs", "7127f64b58af103bf24ab5e4fc1a7a679d53241dbafc4c64f2259439affd0e02"),
        ("src/bin/conj2_round2.rs", "bc3452e3df4ae02951c2c3d0e153aa568e0f7d00956afa8f8ed4a1f76a2cb97f"),
        ("tests/preflight_conj2_round1.rs", "9797ffe69d053a46e8172b965d24bd86f8af205f971d10c0e97d4b548f911ad5"),
        ("tests/preflight_conj2_round2.rs", "fd8afe1a4a7377938ce4ff2938254be2da0f61b2777b40a5550e0c10bde4d1e7"),
        ("results/conj2_round1_metrics.json", "fca09ec2688ce6e1f18c2110324e57807a0b63b033d45714bed3e823c192a520"),
        ("results/conj2_round2_metrics.json", "465816d653fc79b5a7b0a0aeb7469e14eb6fee8c0d84788fa76d72b6cb04705b"),
        ("lean/lakefile.toml", "e0ef9f5a15b4e95194d073397de62dea7347cca60d4e3e7635d5e79c6fb14e43"),
        ("lean/IncommensurateCut.lean", "dac5fcb82804878b13ac208b9a3954b6ad96de0b487c01258491ac6e3fa4d04b"),
        ("lean/Main.lean", "ef760a03729f8bd92cd0cf5788073ad90522a28eb91da559046d8fc5dada45b3"),
        ("lean/IncommensurateCut/Conjecture2.lean", "e12aab34c056fcc4076569b337fa9085e5bc7f985dd3502242b4bf97c998dbf4"),
        ("lean/IncommensurateCut/Conjecture2/CayleyUnitary.lean", "e465b1d6feb94fa1975cda40d1e299f8af87245e3791466ef7f3365c331b3921"),
        ("lean/IncommensurateCut/Conjecture2/LaxMoriZwanzig.lean", "2965a7dfa3047d8314b0a217495767300777f1b6f777844927e465e0612ff571"),
        ("lean/IncommensurateCut/Conjecture2/CutFluxBound.lean", "231ddfed80726e1580c726ff4b943031d54c1c5b28f41923892c6ab87a135729"),
        ("lean/IncommensurateCut/Conjecture2/ChiralIsotropy.lean", "9d2563ebbd59320c5abb01e58fbac7eefccdcf583abacec5de28a90ba729b296"),
        // Conjecture 3 sources, results, Lean 4 Part III, Figures 9-11 & review packets (20 files)
        ("src/conj3/mod.rs", "5426bb08ab401ccd4fd80e1618f4585bdf9ddfea99b73c490d1669ffb50311bb"),
        ("src/conj3/eth.rs", "3b2a2372be1364261c3dbb6ce4fe73fa23a94b221989623b209383266a6667ea"),
        ("src/conj3/kubo.rs", "e21f69d326a52ba2786e0af56a5fcf4ea9603eed53b20febde0152f1f439fad4"),
        ("src/bin/conj3_round1.rs", "8dafd1de77aca7e4e353c16b524a3b4ef2d8dc3012876166dbf6c0d30e384009"),
        ("tests/preflight_conj3_round1.rs", "4222f5008aa40d4ef79e48912a5053763bdbea59a259d7adf37132aa9d0408a8"),
        ("results/conj3_round1_metrics.json", "9854fb67a008585d8e47e4d84fdb56b5d51862c5faf6e71874ee2a46206dabc4"),
        ("results/conj3_round1_summary.csv", "3811a4cc5de780666bece46006168837154161f63ddf80ce86939a54d9ca115c"),
        ("results/conj3_round1_distributions.csv", "f06f2cb2771f168c788dd1ade75e6a071ead014a0121a24ddd349db7ed105c24"),
        ("results/conj3_round1_spectral_functions.csv", "652c9d27f10410296cec03810395770bc94738cddcd7423822bc3cc8ddaccd59"),
        ("lean/IncommensurateCut/Conjecture3.lean", "e0eeb7bc6fa7b4b2cbb9405b6b70436ef2b90f21ba35dbddc37bb609426657d0"),
        ("lean/IncommensurateCut/Conjecture3/SpectralBridge.lean", "cdc922144bb74fb913c5822202292d080099117a32b52c9f6b8da709d39c766e"),
        ("lean/IncommensurateCut/Conjecture3/MazurBound.lean", "4c5181aab1d52ebfccd79763c23f36ef305657ed53e758444872a992180927db"),
        ("lean/IncommensurateCut/Conjecture3/CoarseCellBridge.lean", "fd0650f34d938487f00700eece350ad97c4b034d311551bd56a3bb32879202bc"),
        ("lean/IncommensurateCut/Conjecture3/PoissonKuboKernel.lean", "26b4157d9d9edbe81be6b2b3c241bfd10ce053900eebad98b7d2a57e9ab3e1ea"),
        ("scripts/build_conj3_figures.py", "ecbabef314bab2176f30acd02425f7f811174771f2f4cd3210afd8b84d259282"),
        ("figures/fig9_eth_diagonal_and_mazur.pdf", "d438c519a3bfc406e1b0494589a9a7945d7c9216127d002b7b804b1b06420e1d"),
        ("figures/fig10_offdiag_gaussianity_and_cooperon.pdf", "1183392741986a14da1a8d6c9a2e168465feac7bd35048e860482bd607f12b2f"),
        ("figures/fig11_kubo_poisson_bridge_and_isotropy.pdf", "c7ecbdbd6956c895dbec9deda6ea7949cad41a702e8112230b6d6aa87370a12a"),
        ("REVIEW_PACKET_CONJ3_ROUND1_LEAN.md", "7503a8b504d5378545e92b84504d5fd56b20360c98af2bd3f2a7f9ee404ccf73"),
        ("REVIEW_PACKET_MONOGRAPH_MASTER_V3.md", "07669102899fc6a37380a80821c45583bc24d9a1727659f3639a463989f07141"),
    ];
    assert_eq!(pinned.len(), 57);
    for &(path, expected) in pinned {
        let actual = sha256_file(path);
        assert_eq!(
            actual, expected,
            "Immutability violation on pinned file {path}!"
        );
    }

    let tex_len = std::fs::metadata("monograph_master.tex")
        .expect("monograph_master.tex missing")
        .len();
    let pdf_len = std::fs::metadata("monograph_master.pdf")
        .expect("monograph_master.pdf missing")
        .len();
    assert!(tex_len > 100_000, "monograph_master.tex too small: {tex_len}");
    assert!(pdf_len > 500_000, "monograph_master.pdf too small: {pdf_len}");
    println!(
        "Pre-flight C4-3 PASSED: All {} pinned Conjecture 1-3, Lean 4 (Parts I-III), and Figures 1-11 files are bit-for-bit unchanged; living monograph_master.tex ({} B) and monograph_master.pdf ({} B) verified.",
        pinned.len(),
        tex_len,
        pdf_len
    );
}
```

### `lean/IncommensurateCut/Conjecture4/CechCurvature.lean` (232 lines)

```lean
import Mathlib.LinearAlgebra.Matrix.Trace
import Mathlib.LinearAlgebra.Matrix.Hermitian
import Mathlib.Data.Complex.Basic
import Mathlib.Tactic

/-!
# Bare Resolvent Holonomy, Local `U(M_a)` Gauge Invariance & Alternating 2-Cochain Theorem
(Conjecture 4, Theorem 1)

Given a finite vertex type `V`, finite patch Hilbert types `Ra, Rb, Rc`, isometric frame
inclusions `Va : Matrix V Ra ℂ`, `Vb : Matrix V Rb ℂ`, `Vc : Matrix V Rc ℂ`, and a bare
Hermitian resolvent `G : Matrix V V ℂ`:

1. **Bare Resolvent Overlap Link & Triangle Holonomy**:
   - `resLink Vb Va G := Vbᴴ * G * Va`
   - `wilsonLoop Va Vb Vc G := resLink Va Vc G * resLink Vc Vb G * resLink Vb Va G`
   - `cechFlux P G a b c := (Matrix.trace (P a * G * P c * G * P b * G)).im`
2. **Projector Trace Identity (`trace_wilsonLoop_eq_proj`)**:
   `Tr(W_{abc}) = Tr((Va Vaᴴ) G (Vc Vcᴴ) G (Vb Vbᴴ) G)`.
3. **Exact Local Non-Abelian `U(M_a)` Gauge Covariance & Invariance**
   (`wilsonLoop_gauge_conj`, `trace_wilsonLoop_gauge_invariant`, `im_trace_wilsonLoop_gauge_invariant`):
   Under independent local unitary frame rotations `Va' = Va * Ωa`, `Vb' = Vb * Ωb`,
   `Vc' = Vc * Ωc`, the holonomy transforms covariantly (`W'_{abc} = Ωaᴴ * W_{abc} * Ωa`),
   leaving its trace and scalar Wilson loop flux strictly invariant.
4. **Alternating Čech 2-Cochain Symmetries**
   (`cechFlux_cyclic`, `cechFlux_swap_bc`, `cechFlux_swap_ab`, `cechFlux_swap_ac`,
   `cechFlux_self_ab`, `cechFlux_self_bc`, `cechFlux_self_ac`):
   For Hermitian `G` and Hermitian `P a`, `cechFlux P G` is cyclic and strictly alternating.
5. **Time-Reversal Real Flatness (`cechFlux_real_eq_zero`)**:
   If `G` and all `P a` are real matrices embedded into `ℂ`, then `cechFlux P G a b c = 0`.
-/

namespace IncommensurateCut.Conjecture4

open Matrix

section CechCurvature

variable {V Ra Rb Rc ι : Type*}
  [Fintype V] [DecidableEq V]
  [Fintype Ra] [DecidableEq Ra]
  [Fintype Rb] [DecidableEq Rb]
  [Fintype Rc] [DecidableEq Rc]

/-- Bare resolvent overlap link `S_{ba} := Vbᴴ * G * Va` between patches `a` and `b`. -/
def resLink (Vb : Matrix V Rb ℂ) (Va : Matrix V Ra ℂ) (G : Matrix V V ℂ) : Matrix Rb Ra ℂ :=
  Vbᴴ * G * Va

/-- Bare 3-cut triangle holonomy `W_{abc} := S_{ac} * S_{cb} * S_{ba}` acting on patch `a`. -/
def wilsonLoop (Va : Matrix V Ra ℂ) (Vb : Matrix V Rb ℂ) (Vc : Matrix V Rc ℂ)
    (G : Matrix V V ℂ) : Matrix Ra Ra ℂ :=
  resLink Va Vc G * resLink Vc Vb G * resLink Vb Va G

/-- Scalar Čech–Wilson loop flux `Φ_{abc} := Im(Tr(P_a * G * P_c * G * P_b * G))`. -/
def cechFlux (P : ι → Matrix V V ℂ) (G : Matrix V V ℂ) (a b c : ι) : ℝ :=
  (Matrix.trace (P a * G * P c * G * P b * G)).im

omit [DecidableEq V] [DecidableEq Ra] [DecidableEq Rb] [DecidableEq Rc] in
/-- **Main Theorem 1a (Projector Trace Identity)**:
`Tr(W_{abc}) = Tr((Va * Vaᴴ) * G * (Vc * Vcᴴ) * G * (Vb * Vbᴴ) * G)`. -/
theorem trace_wilsonLoop_eq_proj (Va : Matrix V Ra ℂ) (Vb : Matrix V Rb ℂ)
    (Vc : Matrix V Rc ℂ) (G : Matrix V V ℂ) :
    Matrix.trace (wilsonLoop Va Vb Vc G) =
      Matrix.trace ((Va * Vaᴴ) * G * (Vc * Vcᴴ) * G * (Vb * Vbᴴ) * G) := by
  unfold wilsonLoop resLink
  calc
    Matrix.trace (Vaᴴ * G * Vc * (Vcᴴ * G * Vb) * (Vbᴴ * G * Va))
        = Matrix.trace ((Vaᴴ * G * (Vc * Vcᴴ) * G * (Vb * Vbᴴ) * G) * Va) := by
            congr 1; simp only [Matrix.mul_assoc]
    _ = Matrix.trace (Va * (Vaᴴ * G * (Vc * Vcᴴ) * G * (Vb * Vbᴴ) * G)) :=
            Matrix.trace_mul_comm _ _
    _ = Matrix.trace ((Va * Vaᴴ) * G * (Vc * Vcᴴ) * G * (Vb * Vbᴴ) * G) := by
            congr 1; simp only [Matrix.mul_assoc]

omit [DecidableEq V] [DecidableEq Ra] in
/-- **Main Theorem 1b (Non-Abelian Local Gauge Covariance)**:
Under local unitary frame rotations `Va' = Va * Ωa`, `Vb' = Vb * Ωb`, `Vc' = Vc * Ωc`
(`Ωb * Ωbᴴ = 1`, `Ωc * Ωcᴴ = 1`), the 3-cut holonomy transforms by exact conjugation
`W'_{abc} = Ωaᴴ * W_{abc} * Ωa`. -/
theorem wilsonLoop_gauge_conj
    (Va : Matrix V Ra ℂ) (Vb : Matrix V Rb ℂ) (Vc : Matrix V Rc ℂ) (G : Matrix V V ℂ)
    (Ωa : Matrix Ra Ra ℂ) (Ωb : Matrix Rb Rb ℂ) (Ωc : Matrix Rc Rc ℂ)
    (hΩb : Ωb * Ωbᴴ = 1) (hΩc : Ωc * Ωcᴴ = 1) :
    wilsonLoop (Va * Ωa) (Vb * Ωb) (Vc * Ωc) G =
      Ωaᴴ * wilsonLoop Va Vb Vc G * Ωa := by
  unfold wilsonLoop resLink
  simp only [Matrix.conjTranspose_mul]
  calc
    Ωaᴴ * Vaᴴ * G * (Vc * Ωc) * (Ωcᴴ * Vcᴴ * G * (Vb * Ωb)) * (Ωbᴴ * Vbᴴ * G * (Va * Ωa))
        = Ωaᴴ * Vaᴴ * G * Vc * (Ωc * Ωcᴴ) * Vcᴴ * G * Vb * (Ωb * Ωbᴴ) * Vbᴴ * G * Va * Ωa := by
            simp only [Matrix.mul_assoc]
    _ = Ωaᴴ * (Vaᴴ * G * Vc * (Vcᴴ * G * Vb) * (Vbᴴ * G * Va)) * Ωa := by
            rw [hΩc, hΩb]
            simp only [Matrix.mul_one, Matrix.mul_assoc]

omit [DecidableEq V] in
/-- **Main Theorem 1c (Local `U(M_a)` Gauge Invariance of `Tr(W_{abc})`)**:
For unitary `Ωa, Ωb, Ωc`, `Tr(W'_{abc}) = Tr(W_{abc})`. -/
theorem trace_wilsonLoop_gauge_invariant
    (Va : Matrix V Ra ℂ) (Vb : Matrix V Rb ℂ) (Vc : Matrix V Rc ℂ) (G : Matrix V V ℂ)
    (Ωa : Matrix Ra Ra ℂ) (Ωb : Matrix Rb Rb ℂ) (Ωc : Matrix Rc Rc ℂ)
    (hΩa_right : Ωa * Ωaᴴ = 1) (hΩb : Ωb * Ωbᴴ = 1) (hΩc : Ωc * Ωcᴴ = 1) :
    Matrix.trace (wilsonLoop (Va * Ωa) (Vb * Ωb) (Vc * Ωc) G) =
      Matrix.trace (wilsonLoop Va Vb Vc G) := by
  rw [wilsonLoop_gauge_conj Va Vb Vc G Ωa Ωb Ωc hΩb hΩc]
  rw [Matrix.mul_assoc, Matrix.trace_mul_comm]
  rw [Matrix.mul_assoc, hΩa_right, Matrix.mul_one]

omit [DecidableEq V] in
/-- Corollary: Exact local `U(M_a)` gauge invariance of the scalar Wilson loop flux `Im(Tr(W_{abc}))`. -/
theorem im_trace_wilsonLoop_gauge_invariant
    (Va : Matrix V Ra ℂ) (Vb : Matrix V Rb ℂ) (Vc : Matrix V Rc ℂ) (G : Matrix V V ℂ)
    (Ωa : Matrix Ra Ra ℂ) (Ωb : Matrix Rb Rb ℂ) (Ωc : Matrix Rc Rc ℂ)
    (hΩa_right : Ωa * Ωaᴴ = 1) (hΩb : Ωb * Ωbᴴ = 1) (hΩc : Ωc * Ωcᴴ = 1) :
    (Matrix.trace (wilsonLoop (Va * Ωa) (Vb * Ωb) (Vc * Ωc) G)).im =
      (Matrix.trace (wilsonLoop Va Vb Vc G)).im := by
  rw [trace_wilsonLoop_gauge_invariant Va Vb Vc G Ωa Ωb Ωc hΩa_right hΩb hΩc]

omit [DecidableEq V] in
/-- **Cyclic Symmetry**: `cechFlux P G b c a = cechFlux P G a b c`. -/
theorem cechFlux_cyclic (P : ι → Matrix V V ℂ) (G : Matrix V V ℂ) (a b c : ι) :
    cechFlux P G b c a = cechFlux P G a b c := by
  unfold cechFlux
  have htr :
      Matrix.trace (P b * G * P a * G * P c * G) =
        Matrix.trace (P a * G * P c * G * P b * G) := by
    have h1 : P b * G * P a * G * P c * G = (P b * G) * (P a * G * P c * G) := by
      simp only [Matrix.mul_assoc]
    rw [h1, Matrix.trace_mul_comm]
    congr 1
    simp only [Matrix.mul_assoc]
  rw [htr]

omit [DecidableEq V] in
/-- Helper: `Tr(Mᴴ) = star (Tr M)` for any square complex matrix `M`. -/
lemma trace_conjTranspose_eq_star (M : Matrix V V ℂ) :
    Matrix.trace Mᴴ = star (Matrix.trace M) := by
  simp only [Matrix.trace, Matrix.diag, Matrix.conjTranspose_apply, star_sum]

omit [DecidableEq V] in
/-- **Main Theorem 1d (Antisymmetry under `(b, c)` Transposition)**:
For Hermitian `G` and Hermitian `P`, swapping `b` and `c` negates `cechFlux`. -/
theorem cechFlux_swap_bc {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (a b c : ι) :
    cechFlux P G a c b = -cechFlux P G a b c := by
  unfold cechFlux
  have hadj :
      (P a * G * P c * G * P b * G)ᴴ = G * P b * G * P c * G * P a := by
    simp only [Matrix.conjTranspose_mul, hG.eq, (hP a).eq, (hP b).eq, (hP c).eq,
      Matrix.mul_assoc]
  have htr :
      Matrix.trace (P a * G * P b * G * P c * G) =
        Matrix.trace (P a * G * P c * G * P b * G)ᴴ := by
    calc
      Matrix.trace (P a * G * P b * G * P c * G)
          = Matrix.trace (P a * (G * P b * G * P c * G)) := by
              congr 1; simp only [Matrix.mul_assoc]
      _ = Matrix.trace ((G * P b * G * P c * G) * P a) :=
              Matrix.trace_mul_comm _ _
      _ = Matrix.trace (P a * G * P c * G * P b * G)ᴴ := by rw [hadj]
  rw [htr, trace_conjTranspose_eq_star, RCLike.star_def, Complex.conj_im]

omit [DecidableEq V] in
/-- Antisymmetry under `(a, b)` transposition. -/
theorem cechFlux_swap_ab {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (a b c : ι) :
    cechFlux P G b a c = -cechFlux P G a b c := by
  calc
    cechFlux P G b a c = cechFlux P G c b a := cechFlux_cyclic P G c b a
    _ = cechFlux P G a c b := cechFlux_cyclic P G a c b
    _ = -cechFlux P G a b c := cechFlux_swap_bc hG hP a b c

omit [DecidableEq V] in
/-- Antisymmetry under `(a, c)` transposition. -/
theorem cechFlux_swap_ac {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (a b c : ι) :
    cechFlux P G c b a = -cechFlux P G a b c := by
  calc
    cechFlux P G c b a = cechFlux P G a c b := cechFlux_cyclic P G a c b
    _ = -cechFlux P G a b c := cechFlux_swap_bc hG hP a b c

omit [DecidableEq V] in
/-- Diagonal vanishing (`a = b`). -/
theorem cechFlux_self_ab {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (a c : ι) :
    cechFlux P G a a c = 0 := by
  have h := cechFlux_swap_ab hG hP a a c
  linarith

omit [DecidableEq V] in
/-- Diagonal vanishing (`b = c`). -/
theorem cechFlux_self_bc {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (a b : ι) :
    cechFlux P G a b b = 0 := by
  have h := cechFlux_swap_bc hG hP a b b
  linarith

omit [DecidableEq V] in
/-- Diagonal vanishing (`a = c`). -/
theorem cechFlux_self_ac {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G.IsHermitian) (hP : ∀ x, (P x).IsHermitian) (a b : ι) :
    cechFlux P G a b a = 0 := by
  have h := cechFlux_swap_ac hG hP a b a
  linarith

omit [DecidableEq V] in
/-- Helper: `Matrix.map Complex.ofReal` commutes with matrix multiplication. -/
lemma map_ofReal_mul (A B : Matrix V V ℝ) :
    A.map Complex.ofReal * B.map Complex.ofReal = (A * B).map Complex.ofReal := by
  ext i j
  simp only [Matrix.mul_apply, Matrix.map_apply, Complex.ofReal_sum, Complex.ofReal_mul]

omit [DecidableEq V] in
/-- **Main Theorem 1e (Time-Reversal Real Flatness)**:
If `G` and all `P a` are real matrices embedded into `ℂ`, then `cechFlux P G a b c = 0`. -/
theorem cechFlux_real_eq_zero {P_R : ι → Matrix V V ℝ} {G_R : Matrix V V ℝ}
    {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ}
    (hG : G = G_R.map Complex.ofReal)
    (hP : ∀ x, P x = (P_R x).map Complex.ofReal) (a b c : ι) :
    cechFlux P G a b c = 0 := by
  unfold cechFlux
  rw [hG, hP a, hP b, hP c]
  rw [map_ofReal_mul, map_ofReal_mul, map_ofReal_mul, map_ofReal_mul, map_ofReal_mul]
  have htr :
      Matrix.trace ((P_R a * G_R * P_R c * G_R * P_R b * G_R).map Complex.ofReal) =
        ((Matrix.trace (P_R a * G_R * P_R c * G_R * P_R b * G_R) : ℝ) : ℂ) := by
    simp only [Matrix.trace, Matrix.diag, Matrix.map_apply, Complex.ofReal_sum]
  rw [htr, Complex.ofReal_im]

end CechCurvature

end IncommensurateCut.Conjecture4
```

### `lean/IncommensurateCut/Conjecture4/UniformCoverDivergence.lean` (82 lines)

```lean
import IncommensurateCut.Conjecture4.CechCurvature

/-!
# Uniform `k`-Fold Cover Divergence & Čech–Bianchi Coboundary Identities (Conjecture 4, Theorem 2)

1. **Uniform `k`-Fold Cover Divergence Identity (`sum_cechFlux_uniform_cover`)**:
   If a finite cover `{P_a}_{a ∈ ι}` satisfies `∑ a, P a = (k : ℂ) • 1` (`k : ℝ`), then
   `∑ a : ι, cechFlux P G a b c = k * (Matrix.trace (P c * G * P b * (G * G))).im`.
2. **Exact Čech Cochain Complex Identities (`cechBianchi_curl_eq_zero`, `cechCoboundary3_bianchi_eq_zero`)**:
   - `d₂ (d₁ θ) = 0` for every 1-cochain `θ : ι → ι → ℝ`.
   - `d₃ (d₂ Φ) = 0` for every 2-cochain `Φ : ι → ι → ι → ℝ`.
-/

namespace IncommensurateCut.Conjecture4

open Matrix

section UniformCoverDivergence

variable {V ι : Type*} [Fintype V] [DecidableEq V] [Fintype ι]

/-- Čech 1-coboundary `(d₁ θ)(a, b, c) = θ(b, c) - θ(a, c) + θ(a, b)`. -/
def cechCurl1 (θ : ι → ι → ℝ) (a b c : ι) : ℝ :=
  θ b c - θ a c + θ a b

/-- Čech–Bianchi 2-coboundary `(d₂ Φ)(a, b, c, d) = Φ(b,c,d) - Φ(a,c,d) + Φ(a,b,d) - Φ(a,b,c)`. -/
def cechBianchi (Φ : ι → ι → ι → ℝ) (a b c d : ι) : ℝ :=
  Φ b c d - Φ a c d + Φ a b d - Φ a b c

/-- Čech 3-coboundary `(d₃ Ψ)(a, b, c, d, e)`. -/
def cechCoboundary3 (Ψ : ι → ι → ι → ι → ℝ) (a b c d e : ι) : ℝ :=
  Ψ b c d e - Ψ a c d e + Ψ a b d e - Ψ a b c e + Ψ a b c d

/-- **Main Theorem 2a (Uniform `k`-Fold Cover Divergence Identity)**:
If `∑ a : ι, P a = (k : ℂ) • 1` for real `k`, then summing `cechFlux P G a b c` over all
patches `a` collapses to `k * Im(Tr(P c * G * P b * G²))`. -/
theorem sum_cechFlux_uniform_cover {P : ι → Matrix V V ℂ} {G : Matrix V V ℂ} {k : ℝ}
    (hcover : ∑ a : ι, P a = (k : ℂ) • (1 : Matrix V V ℂ)) (b c : ι) :
    ∑ a : ι, cechFlux P G a b c =
      k * (Matrix.trace (P c * G * P b * (G * G))).im := by
  unfold cechFlux
  set M : Matrix V V ℂ := G * P c * G * P b * G
  have hsum_im :
      ∑ a : ι, (Matrix.trace (P a * G * P c * G * P b * G)).im =
        (∑ a : ι, Matrix.trace (P a * M)).im := by
    rw [Complex.im_sum]
    refine Finset.sum_congr rfl fun a _ => ?_
    congr 1
    simp only [M, Matrix.mul_assoc]
  rw [hsum_im]
  have htr_sum :
      ∑ a : ι, Matrix.trace (P a * M) = Matrix.trace ((∑ a : ι, P a) * M) := by
    rw [Finset.sum_mul]
    simp only [Matrix.trace, Matrix.diag, Matrix.sum_apply]
    rw [Finset.sum_comm]
  rw [htr_sum, hcover, Matrix.smul_mul, Matrix.one_mul, Matrix.trace_smul, smul_eq_mul]
  have htr_cyc : Matrix.trace M = Matrix.trace (P c * G * P b * (G * G)) := by
    have h1 : M = G * (P c * G * P b * G) := by simp only [M, Matrix.mul_assoc]
    rw [h1, Matrix.trace_mul_comm]
    congr 1
    simp only [Matrix.mul_assoc]
  rw [htr_cyc, Complex.mul_im, Complex.ofReal_re, Complex.ofReal_im, zero_mul, add_zero]

omit [Fintype V] [DecidableEq V] [Fintype ι] in
/-- **Main Theorem 2b (`d₂ ∘ d₁ = 0`)**:
Every exact 2-cochain `d₁ θ` has identically vanishing Čech–Bianchi defect. -/
theorem cechBianchi_curl_eq_zero (θ : ι → ι → ℝ) (a b c d : ι) :
    cechBianchi (cechCurl1 θ) a b c d = 0 := by
  unfold cechBianchi cechCurl1
  ring

omit [Fintype V] [DecidableEq V] [Fintype ι] in
/-- **Main Theorem 2c (`d₃ ∘ d₂ = 0`)**:
The 3-coboundary of every Čech–Bianchi defect `d₂ Φ` vanishes identically. -/
theorem cechCoboundary3_bianchi_eq_zero (Φ : ι → ι → ι → ℝ) (a b c d e : ι) :
    cechCoboundary3 (cechBianchi Φ) a b c d e = 0 := by
  unfold cechCoboundary3 cechBianchi
  ring

end UniformCoverDivergence

end IncommensurateCut.Conjecture4
```

### `lean/IncommensurateCut/Conjecture4/CombinatorialHodge.lean` (153 lines)

```lean
import Mathlib.LinearAlgebra.Matrix.DotProduct
import Mathlib.Tactic

/-!
# Eckmann Combinatorial 2-Hodge Orthogonal Decomposition & Homological Cycle Pairing
(Conjecture 4, Theorem 3)

For finite real coboundary matrices `D1 : Matrix (Fin n2) (Fin n1) ℝ` and
`D2 : Matrix (Fin n3) (Fin n2) ℝ` forming a cochain complex (`D2 * D1 = 0`), define the
combinatorial 2-Hodge Laplacian `hodgeLap2 D1 D2 := D1 * D1ᵀ + D2ᵀ * D2`.

1. **Exact–Coexact Orthogonality (`exact_orthog_coexact`)**:
   `(D1.mulVec α) ⬝ᵥ (D2ᵀ.mulVec β) = 0`.
2. **Harmonic Kernel Characterization (`hodgeLap2_ker_iff`)**:
   `(hodgeLap2 D1 D2).mulVec γ = 0 ↔ D1ᵀ.mulVec γ = 0 ∧ D2.mulVec γ = 0`.
3. **Pythagorean 2-Hodge Decomposition (`hodge_pythagorean_norm`)**:
   If `Φ = D1.mulVec α + D2ᵀ.mulVec β + γ` with `(hodgeLap2 D1 D2).mulVec γ = 0`, then
   `Φ ⬝ᵥ Φ = (D1.mulVec α) ⬝ᵥ (D1.mulVec α) + (D2ᵀ.mulVec β) ⬝ᵥ (D2ᵀ.mulVec β) + γ ⬝ᵥ γ`.
4. **Homological Slice Invariance & Exact-Cycle Vanishing (`cycle_pairing_homology_invariant`)**:
   For closed 2-cycles `Z0, Z1` (`D1ᵀ.mulVec Z0 = 0`, `D1ᵀ.mulVec Z1 = 0`) differing by a
   3-boundary (`Z1 - Z0 = D2ᵀ.mulVec η`), every closed/harmonic 2-cochain `γ` (`D2.mulVec γ = 0`)
   satisfies `γ ⬝ᵥ Z1 = γ ⬝ᵥ Z0`, and every exact 2-cochain satisfies `(D1.mulVec α) ⬝ᵥ Z0 = 0`.
-/

namespace IncommensurateCut.Conjecture4

open Matrix

section CombinatorialHodge

variable {n1 n2 n3 : ℕ}

/-- Eckmann's combinatorial 2-Hodge Laplacian `Δ₂ := D₁ D₁ᵀ + D₂ᵀ D₂`. -/
def hodgeLap2 (D1 : Matrix (Fin n2) (Fin n1) ℝ) (D2 : Matrix (Fin n3) (Fin n2) ℝ) :
    Matrix (Fin n2) (Fin n2) ℝ :=
  D1 * D1ᵀ + D2ᵀ * D2

/-- Adjoint identity for real matrices: `(A *ᵥ x) ⬝ᵥ y = x ⬝ᵥ (Aᵀ *ᵥ y)`. -/
lemma dotProduct_mulVec_transpose {m k : ℕ} (A : Matrix (Fin m) (Fin k) ℝ)
    (x : Fin k → ℝ) (y : Fin m → ℝ) :
    (A.mulVec x) ⬝ᵥ y = x ⬝ᵥ (Aᵀ.mulVec y) := by
  simp only [dotProduct, Matrix.mulVec, Matrix.transpose_apply, Finset.sum_mul, Finset.mul_sum]
  rw [Finset.sum_comm]
  refine Finset.sum_congr rfl fun j _ => Finset.sum_congr rfl fun i _ => ?_
  ring

/-- Reverse adjoint identity: `x ⬝ᵥ (Aᵀ *ᵥ y) = (A *ᵥ x) ⬝ᵥ y`. -/
lemma dotProduct_transpose_mulVec {m k : ℕ} (A : Matrix (Fin m) (Fin k) ℝ)
    (x : Fin k → ℝ) (y : Fin m → ℝ) :
    x ⬝ᵥ (Aᵀ.mulVec y) = (A.mulVec x) ⬝ᵥ y :=
  (dotProduct_mulVec_transpose A x y).symm

/-- Nonnegativity of real Euclidean squared norm `v ⬝ᵥ v ≥ 0`. -/
lemma dotProduct_self_nonneg {m : ℕ} (v : Fin m → ℝ) : 0 ≤ v ⬝ᵥ v := by
  simp only [dotProduct]
  exact Finset.sum_nonneg fun i _ => mul_self_nonneg (v i)

/-- Real Euclidean squared norm vanishes iff the vector is identically zero. -/
lemma dotProduct_self_eq_zero_iff {m : ℕ} (v : Fin m → ℝ) : v ⬝ᵥ v = 0 ↔ v = 0 := by
  constructor
  · intro h
    simp only [dotProduct] at h
    have hall : ∀ i ∈ (Finset.univ : Finset (Fin m)), v i * v i = 0 :=
      (Finset.sum_eq_zero_iff_of_nonneg (fun i _ => mul_self_nonneg (v i))).mp h
    funext i
    exact mul_self_eq_zero.mp (hall i (Finset.mem_univ i))
  · rintro rfl
    simp

/-- **Main Theorem 3a (Exact–Coexact Orthogonality)**:
Whenever `D2 * D1 = 0`, `im(D1) ⊥ im(D2ᵀ)`. -/
theorem exact_orthog_coexact
    {D1 : Matrix (Fin n2) (Fin n1) ℝ} {D2 : Matrix (Fin n3) (Fin n2) ℝ}
    (h_complex : D2 * D1 = 0) (α : Fin n1 → ℝ) (β : Fin n3 → ℝ) :
    (D1.mulVec α) ⬝ᵥ (D2ᵀ.mulVec β) = 0 := by
  rw [dotProduct_transpose_mulVec D2 (D1.mulVec α) β, Matrix.mulVec_mulVec, h_complex,
    Matrix.zero_mulVec, zero_dotProduct]

/-- **Main Theorem 3b (Harmonic Kernel Characterization)**:
`Δ₂ γ = 0 ↔ D₁ᵀ γ = 0 ∧ D₂ γ = 0` (simultaneously divergence-free and Bianchi-closed). -/
theorem hodgeLap2_ker_iff
    (D1 : Matrix (Fin n2) (Fin n1) ℝ) (D2 : Matrix (Fin n3) (Fin n2) ℝ) (γ : Fin n2 → ℝ) :
    (hodgeLap2 D1 D2).mulVec γ = 0 ↔ D1ᵀ.mulVec γ = 0 ∧ D2.mulVec γ = 0 := by
  constructor
  · intro h
    have hquad : γ ⬝ᵥ ((hodgeLap2 D1 D2).mulVec γ) = 0 := by
      rw [h, dotProduct_zero]
    have hexpand :
        γ ⬝ᵥ ((hodgeLap2 D1 D2).mulVec γ) =
          (D1ᵀ.mulVec γ) ⬝ᵥ (D1ᵀ.mulVec γ) + (D2.mulVec γ) ⬝ᵥ (D2.mulVec γ) := by
      unfold hodgeLap2
      rw [Matrix.add_mulVec, dotProduct_add, ← Matrix.mulVec_mulVec, ← Matrix.mulVec_mulVec]
      have h1 : γ ⬝ᵥ (D1.mulVec (D1ᵀ.mulVec γ)) = (D1ᵀ.mulVec γ) ⬝ᵥ (D1ᵀ.mulVec γ) := by
        rw [dotProduct_comm, dotProduct_mulVec_transpose]
      have h2 : γ ⬝ᵥ (D2ᵀ.mulVec (D2.mulVec γ)) = (D2.mulVec γ) ⬝ᵥ (D2.mulVec γ) := by
        rw [dotProduct_transpose_mulVec]
      rw [h1, h2]
    rw [hexpand] at hquad
    have hnn1 : 0 ≤ (D1ᵀ.mulVec γ) ⬝ᵥ (D1ᵀ.mulVec γ) := dotProduct_self_nonneg _
    have hnn2 : 0 ≤ (D2.mulVec γ) ⬝ᵥ (D2.mulVec γ) := dotProduct_self_nonneg _
    have h01 : (D1ᵀ.mulVec γ) ⬝ᵥ (D1ᵀ.mulVec γ) = 0 := by linarith
    have h02 : (D2.mulVec γ) ⬝ᵥ (D2.mulVec γ) = 0 := by linarith
    exact ⟨(dotProduct_self_eq_zero_iff _).mp h01, (dotProduct_self_eq_zero_iff _).mp h02⟩
  · rintro ⟨h1, h2⟩
    unfold hodgeLap2
    rw [Matrix.add_mulVec, ← Matrix.mulVec_mulVec, ← Matrix.mulVec_mulVec, h1, h2,
      Matrix.mulVec_zero, Matrix.mulVec_zero, add_zero]

/-- **Main Theorem 3c (Pythagorean 2-Hodge Norm Identity)**:
Every 2-cochain decomposition `Φ = D₁ α + D₂ᵀ β + γ` with `Δ₂ γ = 0` obeys the exact
orthogonal Pythagorean sum of squared norms. -/
theorem hodge_pythagorean_norm
    {D1 : Matrix (Fin n2) (Fin n1) ℝ} {D2 : Matrix (Fin n3) (Fin n2) ℝ}
    (h_complex : D2 * D1 = 0)
    (Φ γ : Fin n2 → ℝ) (α : Fin n1 → ℝ) (β : Fin n3 → ℝ)
    (hdecomp : Φ = D1.mulVec α + D2ᵀ.mulVec β + γ)
    (hharm : (hodgeLap2 D1 D2).mulVec γ = 0) :
    Φ ⬝ᵥ Φ =
      (D1.mulVec α) ⬝ᵥ (D1.mulVec α) +
      (D2ᵀ.mulVec β) ⬝ᵥ (D2ᵀ.mulVec β) +
      γ ⬝ᵥ γ := by
  obtain ⟨hγ1, hγ2⟩ := (hodgeLap2_ker_iff D1 D2 γ).mp hharm
  have hab : (D1.mulVec α) ⬝ᵥ (D2ᵀ.mulVec β) = 0 := exact_orthog_coexact h_complex α β
  have hag : (D1.mulVec α) ⬝ᵥ γ = 0 := by
    rw [dotProduct_mulVec_transpose, hγ1, dotProduct_zero]
  have hbg : (D2ᵀ.mulVec β) ⬝ᵥ γ = 0 := by
    rw [dotProduct_comm, dotProduct_transpose_mulVec, hγ2, zero_dotProduct]
  have hba : (D2ᵀ.mulVec β) ⬝ᵥ (D1.mulVec α) = 0 := by rw [dotProduct_comm, hab]
  have hga : γ ⬝ᵥ (D1.mulVec α) = 0 := by rw [dotProduct_comm, hag]
  have hgb : γ ⬝ᵥ (D2ᵀ.mulVec β) = 0 := by rw [dotProduct_comm, hbg]
  rw [hdecomp]
  simp only [add_dotProduct, dotProduct_add, hab, hag, hbg, hba, hga, hgb, add_zero, zero_add]

/-- **Main Theorem 3d (Homological Cycle-Pairing Invariance & Exact-Cycle Vanishing)**:
If `Z0, Z1` are closed 2-cycles (`D1ᵀ Z0 = 0`, `D1ᵀ Z1 = 0`) in the same homology class
(`Z1 - Z0 = D2ᵀ η`), then every closed/harmonic 2-cochain `γ` (`D2 γ = 0`) has identical
period on `Z0` and `Z1`, and every exact 2-cochain `D1 α` pairs to zero with `Z0`. -/
theorem cycle_pairing_homology_invariant
    (D1 : Matrix (Fin n2) (Fin n1) ℝ) (D2 : Matrix (Fin n3) (Fin n2) ℝ)
    (Z0 Z1 γ : Fin n2 → ℝ) (α : Fin n1 → ℝ) (η : Fin n3 → ℝ)
    (hZ0 : D1ᵀ.mulVec Z0 = 0) (_hZ1 : D1ᵀ.mulVec Z1 = 0)
    (hhom : Z1 - Z0 = D2ᵀ.mulVec η) (hclosed : D2.mulVec γ = 0) :
    γ ⬝ᵥ Z1 = γ ⬝ᵥ Z0 ∧ (D1.mulVec α) ⬝ᵥ Z0 = 0 := by
  constructor
  · have hdiff : γ ⬝ᵥ (Z1 - Z0) = 0 := by
      rw [hhom, dotProduct_transpose_mulVec, hclosed, zero_dotProduct]
    rw [dotProduct_sub] at hdiff
    linarith
  · rw [dotProduct_mulVec_transpose, hZ0, dotProduct_zero]

end CombinatorialHodge

end IncommensurateCut.Conjecture4
```

### `lean/IncommensurateCut/Conjecture4/ChiralTriangleFlux.lean` (208 lines)

```lean
import IncommensurateCut.Conjecture4.CechCurvature
import Mathlib.NumberTheory.Zsqrtd.GaussianInt

/-!
# Exact `-64 / 121` Non-Vanishing `ℤ[i]` Chiral Triangle Witness at `E₀ = 1/2`
(Conjecture 4, Theorem 4)

Formalizes the minimal `3 × 3` Hermitian Gaussian-integer chiral 3-cycle `H_tri`
(`H_{01} = H_{12} = H_{20} = +i`, lifted from `GaussianInt`) with singleton vertex
projections `P_tri 0, P_tri 1, P_tri 2` at rational shift `E₀ = 1/2`:

1. Exact Hermitian Gaussian-integer lift `H_tri` (`H_tri_isHermitian`).
2. Exact rational inverse `G_tri = -2·I + (4/11)·H_tri + (8/11)·H_tri²` proving
   `IsUnit (H_tri - (1 / 2 : ℂ) • 1)` (`G_tri_left_inv`, `G_tri_right_inv`,
   `isUnit_H_tri_sub_half`).
3. Exact non-vanishing Čech–Wilson flux:
   `cechFlux P_tri G_tri 0 1 2 = -(64 / 121 : ℝ)` (`≠ 0`), certifying that bare
   `ℚ(i)` resolvent curvature is strictly non-trivial with zero auxiliary scaffolding.
-/

namespace IncommensurateCut.Conjecture4

open Matrix

section ChiralTriangleFlux

/-- Minimal `3 × 3` chiral 3-cycle adjacency matrix over `GaussianInt`:
`H_{01} = H_{12} = H_{20} = +i`, `H_{10} = H_{21} = H_{02} = -i`. -/
def H_tri_gauss : Matrix (Fin 3) (Fin 3) GaussianInt :=
  Matrix.of fun i j =>
    match i.val, j.val with
    | 0, 1 => ⟨0, 1⟩
    | 1, 2 => ⟨0, 1⟩
    | 2, 0 => ⟨0, 1⟩
    | 1, 0 => ⟨0, -1⟩
    | 2, 1 => ⟨0, -1⟩
    | 0, 2 => ⟨0, -1⟩
    | _, _ => ⟨0, 0⟩

/-- Complex lift `H_tri` of the exact `ℤ[i]` chiral 3-cycle. -/
def H_tri : Matrix (Fin 3) (Fin 3) ℂ :=
  H_tri_gauss.map GaussianInt.toComplex

/-- Exact closed-form rational resolvent `G_tri = (H_tri - (1/2) I)⁻¹`. -/
noncomputable def G_tri : Matrix (Fin 3) (Fin 3) ℂ :=
  (-2 : ℂ) • (1 : Matrix (Fin 3) (Fin 3) ℂ) +
    (4 / 11 : ℂ) • H_tri +
    (8 / 11 : ℂ) • (H_tri * H_tri)

/-- Singleton coordinate projectors `P_tri a = |a⟩⟨a|` on `Fin 3`. -/
def P_tri (a : Fin 3) : Matrix (Fin 3) (Fin 3) ℂ :=
  Matrix.of fun i j => if i = a ∧ j = a then 1 else 0

lemma toComplex_I : GaussianInt.toComplex ⟨0, 1⟩ = Complex.I := by
  simp [GaussianInt.toComplex]

lemma toComplex_neg_I : GaussianInt.toComplex ⟨0, -1⟩ = -Complex.I := by
  simp [GaussianInt.toComplex]

lemma toComplex_zero : GaussianInt.toComplex ⟨0, 0⟩ = 0 := by
  simp [GaussianInt.toComplex]

/-- Entrywise evaluation helper for `H_tri`. -/
lemma H_tri_apply (i j : Fin 3) :
    H_tri i j =
      match i.val, j.val with
      | 0, 1 => Complex.I
      | 1, 2 => Complex.I
      | 2, 0 => Complex.I
      | 1, 0 => -Complex.I
      | 2, 1 => -Complex.I
      | 0, 2 => -Complex.I
      | _, _ => 0 := by
  fin_cases i <;> fin_cases j <;>
    simp [H_tri, H_tri_gauss, toComplex_I, toComplex_neg_I, toComplex_zero]

/-- `H_tri` is strictly Hermitian (`H_triᴴ = H_tri`). -/
theorem H_tri_isHermitian : H_tri.IsHermitian := by
  ext i j
  simp only [Matrix.conjTranspose_apply]
  fin_cases i <;> fin_cases j <;> simp [H_tri_apply]

/-- `G_tri` is strictly Hermitian (`G_triᴴ = G_tri`). -/
theorem G_tri_isHermitian : G_tri.IsHermitian := by
  unfold G_tri
  ext i j
  simp only [Matrix.conjTranspose_apply, Matrix.add_apply, Matrix.smul_apply, Matrix.one_apply,
    Matrix.mul_apply, Fin.sum_univ_three, smul_eq_mul]
  fin_cases i <;> fin_cases j <;> simp [H_tri_apply]

/-- **Main Theorem 4a(i) (Exact Left Inverse)**:
`G_tri * (H_tri - (1 / 2) • 1) = 1`. -/
theorem G_tri_left_inv : G_tri * (H_tri - (1 / 2 : ℂ) • 1) = 1 := by
  ext i j
  unfold G_tri
  simp only [Matrix.mul_apply, Matrix.sub_apply, Matrix.add_apply, Matrix.smul_apply,
    Matrix.one_apply, Fin.sum_univ_three, smul_eq_mul]
  fin_cases i <;> fin_cases j <;>
    simp [H_tri_apply] <;> ring_nf <;> simp [Complex.I_sq] <;> norm_num

/-- **Main Theorem 4a(ii) (Exact Right Inverse)**:
`(H_tri - (1 / 2) • 1) * G_tri = 1`. -/
theorem G_tri_right_inv : (H_tri - (1 / 2 : ℂ) • 1) * G_tri = 1 := by
  ext i j
  unfold G_tri
  simp only [Matrix.mul_apply, Matrix.sub_apply, Matrix.add_apply, Matrix.smul_apply,
    Matrix.one_apply, Fin.sum_univ_three, smul_eq_mul]
  fin_cases i <;> fin_cases j <;>
    simp [H_tri_apply] <;> ring_nf <;> simp [Complex.I_sq] <;> norm_num

/-- **Main Theorem 4a(iii) (Invertibility at `E₀ = 1/2`)**:
`IsUnit (H_tri - (1 / 2 : ℂ) • 1)`. -/
theorem isUnit_H_tri_sub_half : IsUnit (H_tri - (1 / 2 : ℂ) • 1) :=
  ⟨⟨H_tri - (1 / 2 : ℂ) • 1, G_tri, G_tri_right_inv, G_tri_left_inv⟩, rfl⟩

/-- Entrywise values of `G_tri` on the reverse cycle `(0, 2), (2, 1), (1, 0)`. -/
lemma G_tri_entries_rev :
    G_tri 0 2 = (-8 - 4 * Complex.I) / 11 ∧
    G_tri 2 1 = (-8 - 4 * Complex.I) / 11 ∧
    G_tri 1 0 = (-8 - 4 * Complex.I) / 11 := by
  refine ⟨?_, ?_, ?_⟩ <;>
    (unfold G_tri;
     simp only [Matrix.add_apply, Matrix.smul_apply, Matrix.one_apply, Matrix.mul_apply,
       Fin.sum_univ_three, smul_eq_mul, H_tri_apply];
     ring_nf;
     simp;
     ring)

/-- Left multiplication by singleton projector `P_tri a` isolates row `a`. -/
lemma P_tri_mul_apply (a : Fin 3) (M : Matrix (Fin 3) (Fin 3) ℂ) (i j : Fin 3) :
    (P_tri a * M) i j = if i = a then M a j else 0 := by
  simp only [Matrix.mul_apply, P_tri, Matrix.of_apply]
  by_cases hi : i = a
  · subst hi
    simp only [true_and, ite_true]
    rw [Finset.sum_eq_single i]
    · simp
    · intro k _ hki
      simp [hki]
    · intro h
      exact absurd (Finset.mem_univ i) h
  · simp [hi]

/-- Trace of `P_tri a * M` isolates the `(a, a)` diagonal entry `M a a`. -/
lemma trace_P_tri_mul (a : Fin 3) (M : Matrix (Fin 3) (Fin 3) ℂ) :
    Matrix.trace (P_tri a * M) = M a a := by
  simp only [Matrix.trace, Matrix.diag, P_tri_mul_apply]
  rw [Finset.sum_eq_single a]
  · simp
  · intro i _ hia
    simp [hia]
  · intro h
    exact absurd (Finset.mem_univ a) h

/-- Entrywise rank-1 factorization `(G * (P_tri a * M)) i j = G i a * M a j`. -/
lemma mul_P_tri_mul_apply (G M : Matrix (Fin 3) (Fin 3) ℂ) (a i j : Fin 3) :
    (G * (P_tri a * M)) i j = G i a * M a j := by
  rw [Matrix.mul_apply]
  simp only [P_tri_mul_apply]
  rw [Finset.sum_eq_single a]
  · simp
  · intro k _ hka
    simp [hka]
  · intro h
    exact absurd (Finset.mem_univ a) h

/-- **Main Theorem 4b (Exact `-64 / 121` Non-Vanishing `ℤ[i]` Chiral Triangle Flux)**:
`cechFlux P_tri G_tri 0 1 2 = -(64 / 121 : ℝ)`. -/
theorem chiral_triangle_cechFlux_eq :
    cechFlux P_tri G_tri 0 1 2 = -(64 / 121 : ℝ) := by
  unfold cechFlux
  have htr :
      Matrix.trace (P_tri 0 * G_tri * P_tri 2 * G_tri * P_tri 1 * G_tri) =
        G_tri 0 2 * G_tri 2 1 * G_tri 1 0 := by
    have hassoc :
        P_tri 0 * G_tri * P_tri 2 * G_tri * P_tri 1 * G_tri =
          P_tri 0 * (G_tri * (P_tri 2 * (G_tri * (P_tri 1 * G_tri)))) := by
      simp only [Matrix.mul_assoc]
    rw [hassoc, trace_P_tri_mul, mul_P_tri_mul_apply, mul_P_tri_mul_apply, mul_assoc]
  rw [htr]
  obtain ⟨h02, h21, h10⟩ := G_tri_entries_rev
  rw [h02, h21, h10]
  have hprod :
      ((-8 - 4 * Complex.I) / 11) * ((-8 - 4 * Complex.I) / 11) * ((-8 - 4 * Complex.I) / 11) =
        (-128 / 1331 : ℂ) + (-(64 / 121 : ℝ) : ℂ) * Complex.I := by
    apply Complex.ext
    · simp only [Complex.add_re, Complex.mul_re, Complex.sub_re, Complex.div_ofNat_re,
        Complex.ofReal_re, Complex.ofReal_im, Complex.I_re, Complex.I_im,
        Complex.neg_re, Complex.mul_im, Complex.sub_im, Complex.div_ofNat_im, Complex.neg_im]
      norm_num
    · simp only [Complex.add_im, Complex.mul_im, Complex.sub_im, Complex.div_ofNat_im,
        Complex.ofReal_re, Complex.ofReal_im, Complex.I_re, Complex.I_im,
        Complex.neg_im, Complex.mul_re, Complex.sub_re, Complex.div_ofNat_re, Complex.neg_re]
      norm_num
  rw [hprod]
  simp only [Complex.add_im, Complex.div_ofNat_im, Complex.neg_im, Complex.ofReal_im,
    Complex.mul_im, Complex.I_re, Complex.I_im]
  norm_num

/-- Corollary: `cechFlux P_tri G_tri 0 1 2 ≠ 0`. -/
theorem chiral_triangle_cechFlux_ne_zero :
    cechFlux P_tri G_tri 0 1 2 ≠ 0 := by
  rw [chiral_triangle_cechFlux_eq]
  norm_num

end ChiralTriangleFlux

end IncommensurateCut.Conjecture4
```

### `lean/IncommensurateCut/Conjecture4.lean` (47 lines)

```lean
import IncommensurateCut.Conjecture4.CechCurvature
import IncommensurateCut.Conjecture4.UniformCoverDivergence
import IncommensurateCut.Conjecture4.CombinatorialHodge
import IncommensurateCut.Conjecture4.ChiralTriangleFlux

/-!
# Conjecture 4 Formalization Root Aggregator & Axiom Audit

Imports all four finite-`N` Čech–Wilson curvature and combinatorial 2-Hodge theorems of
Conjecture 4 and prints the exact axiom footprint of every headline theorem.
Permitted axioms: `{propext, Classical.choice, Quot.sound}` (or any subset thereof).
ZERO `sorryAx`, ZERO custom axioms.
-/

-- Theorem 1: Bare Resolvent Holonomy, Local U(M_a) Gauge Invariance & Alternating 2-Cochain
#print axioms IncommensurateCut.Conjecture4.trace_wilsonLoop_eq_proj
#print axioms IncommensurateCut.Conjecture4.wilsonLoop_gauge_conj
#print axioms IncommensurateCut.Conjecture4.trace_wilsonLoop_gauge_invariant
#print axioms IncommensurateCut.Conjecture4.im_trace_wilsonLoop_gauge_invariant
#print axioms IncommensurateCut.Conjecture4.cechFlux_cyclic
#print axioms IncommensurateCut.Conjecture4.cechFlux_swap_bc
#print axioms IncommensurateCut.Conjecture4.cechFlux_swap_ab
#print axioms IncommensurateCut.Conjecture4.cechFlux_swap_ac
#print axioms IncommensurateCut.Conjecture4.cechFlux_self_ab
#print axioms IncommensurateCut.Conjecture4.cechFlux_self_bc
#print axioms IncommensurateCut.Conjecture4.cechFlux_self_ac
#print axioms IncommensurateCut.Conjecture4.cechFlux_real_eq_zero

-- Theorem 2: Uniform k-Fold Cover Divergence & Čech–Bianchi Coboundary Identities
#print axioms IncommensurateCut.Conjecture4.sum_cechFlux_uniform_cover
#print axioms IncommensurateCut.Conjecture4.cechBianchi_curl_eq_zero
#print axioms IncommensurateCut.Conjecture4.cechCoboundary3_bianchi_eq_zero

-- Theorem 3: Eckmann Combinatorial 2-Hodge Orthogonal Decomposition & Homological Cycle Pairing
#print axioms IncommensurateCut.Conjecture4.exact_orthog_coexact
#print axioms IncommensurateCut.Conjecture4.hodgeLap2_ker_iff
#print axioms IncommensurateCut.Conjecture4.hodge_pythagorean_norm
#print axioms IncommensurateCut.Conjecture4.cycle_pairing_homology_invariant

-- Theorem 4: Exact -64/121 Non-Vanishing Z[i] Chiral Triangle Witness at E_0 = 1/2
#print axioms IncommensurateCut.Conjecture4.H_tri_isHermitian
#print axioms IncommensurateCut.Conjecture4.G_tri_isHermitian
#print axioms IncommensurateCut.Conjecture4.G_tri_left_inv
#print axioms IncommensurateCut.Conjecture4.G_tri_right_inv
#print axioms IncommensurateCut.Conjecture4.isUnit_H_tri_sub_half
#print axioms IncommensurateCut.Conjecture4.chiral_triangle_cechFlux_eq
#print axioms IncommensurateCut.Conjecture4.chiral_triangle_cechFlux_ne_zero
```

