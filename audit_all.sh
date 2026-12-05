#!/bin/bash
set -euo pipefail

echo "============================================================"
echo "    BCINR SUBSYSTEM AUDIT & ADMISSIBILITY VERIFICATION      "
echo "============================================================"

echo ""
echo "[1/3] Executing Maturity Auditor (SIS = 100/100, CC = 1)..."
AUDIT_OUTPUT="$(python3 maturity_auditor.py)"
NEEDS_WORK="$(printf '%s\n' "$AUDIT_OUTPUT" | awk '/NEEDS WORK/ { count++ } END { print count + 0 }')"
VERIFIED_COUNT="$(printf '%s\n' "$AUDIT_OUTPUT" | awk '/PhD-Verified/ { count++ } END { print count + 0 }')"
if [ "$NEEDS_WORK" -gt 0 ]; then
    echo "FAILED: Found $NEEDS_WORK modules that do not meet the PhD-Verified threshold."
    printf '%s\n' "$AUDIT_OUTPUT" | awk '/NEEDS WORK/'
    exit 1
elif [ "$VERIFIED_COUNT" -eq 0 ]; then
    echo "FAILED: Maturity Auditor found 0 modules."
    exit 1
else
    echo "SUCCESS: All $VERIFIED_COUNT modules are PhD-Verified (SIS 100/100)."
fi

echo ""
echo "[2/3] Executing Benchmark Coverage Scanner..."
python3 check_missing_benchmarks.py

echo ""
echo "[3/3] Executing T1 Admissibility Enforcer (< 100ns)..."
python3 check_benches.py

echo ""
echo "============================================================"
echo " ALL SYSTEMS NOMINAL. T1 ADMISSIBILITY LOCKED. GODSPEED.    "
echo "============================================================"
