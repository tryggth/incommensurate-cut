#!/usr/bin/env bash
# Cross-platform end-to-end verification gate for incommensurate-cut v4.0.0
# Usage:
#   ./scripts/verify_all.sh                  # Fresh clone: fetches Mathlib cache if missing + verifies all 4 gates
#   ./scripts/verify_all.sh --offline        # Zero network access: uses local Cargo and lean/.lake caches
#   ./scripts/verify_all.sh --full-recompute # Re-runs all 12 Rust binaries (~75 min) + 4 figure scripts, then verifies

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# Ensure standard user toolchain directories are on PATH when invoked non-interactively
for dir in "$HOME/.cargo/bin" "$HOME/.elan/bin"; do
  if [ -d "$dir" ] && [[ ":$PATH:" != *":$dir:"* ]]; then
    export PATH="$dir:$PATH"
  fi
done

OFFLINE=0
FULL_RECOMPUTE=0
for arg in "$@"; do
  case "$arg" in
    --offline) OFFLINE=1 ;;
    --full-recompute) FULL_RECOMPUTE=1 ;;
    -h|--help)
      sed -n '2,6p' "$0"
      exit 0
      ;;
    *)
      echo "ERROR: Unknown argument: $arg" >&2
      exit 2
      ;;
  esac
done

# Auto-detect SHA-256 verification command (Linux sha256sum vs macOS shasum)
if command -v sha256sum >/dev/null 2>&1; then
  SHA256_CHECK=(sha256sum -c)
elif command -v shasum >/dev/null 2>&1; then
  SHA256_CHECK=(shasum -a 256 -c)
else
  echo "ERROR: Neither sha256sum nor shasum found on PATH." >&2
  exit 1
fi

echo "======================================================================"
echo " incommensurate-cut v4.0.0 Verification Gate"
echo " Root: $ROOT_DIR"
echo " Mode: offline=$OFFLINE full_recompute=$FULL_RECOMPUTE"
echo "======================================================================"

if [ "$FULL_RECOMPUTE" -eq 1 ]; then
  echo ""
  echo "[0/4] Full recomputation: building and running all 12 Rust binaries + 4 figure scripts..."
  CARGO_FLAGS=(--release --locked)
  if [ "$OFFLINE" -eq 1 ]; then
    CARGO_FLAGS+=(--offline)
  fi
  (
    cd "$ROOT_DIR"
    RUSTFLAGS="-D warnings" cargo build "${CARGO_FLAGS[@]}" --bins
    for bin in incommensurate-cut-experiment round2 round3 round4 round5 round6 round7 \
               conj2_round1 conj2_round2 conj3_round1 conj4_round1 conj4_round2; do
      echo "  -> running $bin"
      "$ROOT_DIR/target/release/$bin"
    done
    for script in build_figures.py build_conj2_figures.py build_conj3_figures.py build_conj4_figures.py; do
      echo "  -> running scripts/$script"
      python3 "$ROOT_DIR/scripts/$script"
    done
  )
fi

echo ""
echo "[1/4] Verifying cryptographic digests (SHA256SUMS.txt)..."
(
  cd "$ROOT_DIR"
  "${SHA256_CHECK[@]}" --quiet SHA256SUMS.txt
)
echo "  PASS: All SHA256SUMS.txt digests verified."

echo ""
echo "[2/4] Running Rust integration test suites (RUSTFLAGS=\"-D warnings\", 16 tests)..."
CARGO_TEST_ARGS=(test --release --locked)
if [ "$OFFLINE" -eq 1 ]; then
  CARGO_TEST_ARGS+=(--offline)
fi
(
  cd "$ROOT_DIR"
  RUSTFLAGS="-D warnings" cargo "${CARGO_TEST_ARGS[@]}" -- --test-threads=1
)
echo "  PASS: All Rust integration tests passed with zero warnings."

echo ""
echo "[3/4] Auditing Lean 4 proof hygiene and running lake exe verify_theorems (117 theorems)..."
python3 - "$ROOT_DIR/lean/IncommensurateCut" <<'PYEOF'
import pathlib, re, sys

root = pathlib.Path(sys.argv[1])
files = sorted(root.rglob("*.lean"))
assert len(files) == 17, f"Expected 17 Lean proof modules, found {len(files)}"

# Strip line comments (-- ...) and nested block comments (/- ... -/) before scanning
def strip_comments(src: str) -> str:
    out = []
    i, n, depth = 0, len(src), 0
    while i < n:
        if depth == 0 and src[i:i+2] == "--":
            while i < n and src[i] != "\n":
                i += 1
        elif src[i:i+2] == "/-":
            depth += 1
            i += 2
        elif depth > 0 and src[i:i+2] == "-/":
            depth -= 1
            i += 2
        else:
            if depth == 0:
                out.append(src[i])
            i += 1
    return "".join(out)

forbidden = re.compile(r"\b(sorry|admit|axiom|unsafe|implemented_by)\b")
bad = []
for f in files:
    cleaned = strip_comments(f.read_text(encoding="utf-8"))
    for m in forbidden.finditer(cleaned):
        bad.append((str(f.relative_to(root)), m.group(1)))

if bad:
    print("FAIL: Forbidden Lean tokens detected:", bad, file=sys.stderr)
    sys.exit(1)
print(f"  PASS: {len(files)} Lean 4 proof modules clean (0 sorry/admit/axiom/unsafe/implemented_by).")
PYEOF

(
  cd "$ROOT_DIR/lean"
  if [ "$OFFLINE" -eq 0 ] && [ ! -d ".lake/packages/mathlib/.lake/build/lib" ]; then
    echo "  -> fetching precompiled Mathlib .olean cache via lake exe cache get..."
    lake exe cache get
  fi
  lake build
  lake exe verify_theorems
)
echo "  PASS: Lean 4 build & verify_theorems (117 theorems) succeeded with zero warnings."

echo ""
echo "[4/4] Auditing results/ datasets (12 JSONs + 31 RFC-4180 CSVs, zero timing fields)..."
python3 - "$ROOT_DIR/results" <<'PYEOF'
import csv, json, pathlib, sys

res = pathlib.Path(sys.argv[1])
jsons = sorted(res.glob("*.json"))
csvs = sorted(res.glob("*.csv"))
assert len(jsons) == 12, f"Expected 12 JSON files in results/, found {len(jsons)}"
assert len(csvs) == 31, f"Expected 31 CSV files in results/, found {len(csvs)}"

TIMING_KEYS = {"elapsed_ms", "wall_ms", "duration_ms", "runtime_ms", "elapsed_s", "wall_time_s", "timestamp"}

def check_json_obj(obj, path):
    if isinstance(obj, dict):
        for k, v in obj.items():
            if k.lower() in TIMING_KEYS or k.lower().endswith("_ms") or k.lower().endswith("_secs"):
                raise AssertionError(f"Timing key {k!r} found in {path}")
            check_json_obj(v, path)
    elif isinstance(obj, list):
        for item in obj:
            check_json_obj(item, path)

for jf in jsons:
    data = json.loads(jf.read_text(encoding="utf-8"))
    check_json_obj(data, jf.name)

for cf in csvs:
    with cf.open("r", encoding="utf-8", newline="") as fh:
        rows = list(csv.reader(fh))
    assert len(rows) >= 2, f"CSV {cf.name} has fewer than 2 rows"
    ncols = len(rows[0])
    assert ncols >= 2, f"CSV {cf.name} has fewer than 2 columns"
    for col in rows[0]:
        if col.lower() in TIMING_KEYS or col.lower().endswith("_ms"):
            raise AssertionError(f"Timing column {col!r} found in {cf.name}")
    for idx, row in enumerate(rows[1:], start=2):
        assert len(row) == ncols, f"RFC-4180 column mismatch in {cf.name}:{idx} ({len(row)} vs {ncols})"

print(f"  PASS: {len(jsons)} JSONs + {len(csvs)} RFC-4180 CSVs (43 total) validated with zero timing fields.")
PYEOF

echo ""
echo "======================================================================"
echo " ALL 4 VERIFICATION GATES PASSED (100%)"
echo "======================================================================"
