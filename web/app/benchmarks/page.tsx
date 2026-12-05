/**
 * Benchmarks page — RSC.
 * Primary data: optional captured timing JSON (if present).
 * Fallback: #[divan::bench] function names from workspace crates/ benches/ sources.
 * Never shows placeholder numbers.
 */

import { getCriterionResults, getBenchFunctionNames } from "@/lib/benchmarks";

export const dynamic = "force-dynamic";

function formatTime(ns: number): string {
  if (ns < 1000) return `${ns.toFixed(1)} ns`;
  if (ns < 1_000_000) return `${(ns / 1000).toFixed(1)} μs`;
  return `${(ns / 1_000_000).toFixed(1)} ms`;
}

export default async function BenchmarksPage() {
  const [criterion, benchNames] = await Promise.all([
    getCriterionResults(),
    getBenchFunctionNames(),
  ]);

  return (
    <>
      <a href="/" className="back-link">← Home</a>
      <h1>Benchmarks</h1>

      {criterion.hasCriterionData ? (
        <>
          <p>
            Captured benchmark timing results —{" "}
            {criterion.totalBenches} measurements loaded.
          </p>
          <div className="source-notice">
            Data source: captured benchmark timing estimates (real measured ns). Run{" "}
            <code>cargo bench</code> to refresh the <code>divan</code> suite.
          </div>

          <div className="stats-grid" style={{ marginBottom: 32 }}>
            <div className="stat-card">
              <span className="value">{criterion.groups.length}</span>
              <span className="label">Benchmark Functions</span>
            </div>
            <div className="stat-card">
              <span className="value">{criterion.totalBenches}</span>
              <span className="label">Total Measurements</span>
            </div>
          </div>

          <h2>Results</h2>
          <div
            style={{
              display: "grid",
              gap: 2,
              fontFamily: "monospace",
              fontSize: 12,
            }}
          >
            <div
              style={{
                display: "grid",
                gridTemplateColumns: "2fr 1fr 1fr 1fr",
                padding: "6px 12px",
                color: "var(--muted)",
                borderBottom: "1px solid var(--border)",
              }}
            >
              <span>Function</span>
              <span>Mean</span>
              <span>Median</span>
              <span>Std Dev</span>
            </div>
            {criterion.groups.flatMap((g) =>
              g.results.map((r) => (
                <div
                  key={r.name}
                  style={{
                    display: "grid",
                    gridTemplateColumns: "2fr 1fr 1fr 1fr",
                    padding: "5px 12px",
                    borderBottom: "1px solid #111",
                  }}
                >
                  <span style={{ color: "var(--fg)" }}>{r.name}</span>
                  <span style={{ color: "var(--tier1)" }}>
                    {formatTime(r.meanNs)}
                  </span>
                  <span style={{ color: "var(--muted)" }}>
                    {formatTime(r.medianNs)}
                  </span>
                  <span style={{ color: "var(--muted)" }}>
                    ±{formatTime(r.stdDevNs)}
                  </span>
                </div>
              ))
            )}
          </div>
        </>
      ) : (
        <>
          <p>
            Benchmarks in this workspace use <code>divan</code> across{" "}
            <code>crates/*/benches/*.rs</code> — no captured timing report is
            present yet, showing registered <code>#[divan::bench]</code>{" "}
            function names from source.
          </p>
          <div className="source-notice">
            Run <code>cargo bench</code> from the repo root to execute the{" "}
            <code>divan</code> benchmark suite across workspace crates.
          </div>

          <div className="stats-grid" style={{ marginBottom: 32 }}>
            <div className="stat-card">
              <span className="value">{benchNames.length}</span>
              <span className="label">Registered Bench Functions</span>
            </div>
            <div className="stat-card">
              <span className="value" style={{ fontSize: 16, color: "var(--muted)" }}>
                NOT YET RUN
              </span>
              <span className="label">Timing Data</span>
            </div>
          </div>

          <h2>Registered Benchmark Functions ({benchNames.length})</h2>
          <p style={{ fontSize: 11 }}>
            These names are read from <code>crates/*/benches/*.rs</code>{" "}
            <code>#[divan::bench]</code> definitions — real bench registrations,
            no generated list.
          </p>
          <div className="algo-grid">
            {benchNames.map((name) => (
              <div key={name} className="algo-card">
                <div className="name">{name}</div>
              </div>
            ))}
          </div>
        </>
      )}
    </>
  );
}
