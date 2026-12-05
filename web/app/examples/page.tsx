/**
 * Examples page — RSC, reads real example file names from workspace crates/ examples/ sources.
 * Each example file exercises a specific capability cluster in its crate.
 */

import fs from "fs/promises";
import path from "path";

export const dynamic = "force-dynamic";

interface ExampleEntry {
  crate: string;
  crateDir: string;
  name: string;
  title: string;
  doc: string;
}

async function readCratePackageName(cratePath: string, fallback: string): Promise<string> {
  try {
    const cargoToml = await fs.readFile(path.join(cratePath, "Cargo.toml"), "utf8");
    const match = cargoToml.match(/^name\s*=\s*"([^"]+)"/m);
    return match ? match[1] : fallback;
  } catch {
    return fallback;
  }
}

async function getExamples(): Promise<ExampleEntry[]> {
  const cratesDir = path.resolve(process.cwd(), "../crates");
  let crateEntries;
  try {
    crateEntries = await fs.readdir(cratesDir, { withFileTypes: true });
  } catch {
    return [];
  }

  const examples: ExampleEntry[] = [];
  for (const entry of crateEntries) {
    if (!entry.isDirectory()) continue;
    const crateDir = entry.name;
    const cratePath = path.join(cratesDir, crateDir);
    const examplesDir = path.join(cratePath, "examples");

    let files: string[];
    try {
      files = (await fs.readdir(examplesDir))
        .filter((f) => f.endsWith(".rs"))
        .sort();
    } catch {
      continue;
    }

    if (files.length === 0) continue;
    const pkgName = await readCratePackageName(cratePath, crateDir);

    for (const f of files) {
      let src: string;
      try {
        src = await fs.readFile(path.join(examplesDir, f), "utf8");
      } catch {
        continue;
      }
      // Extract the first //! doc comment block
      const docLines: string[] = [];
      for (const line of src.split("\n")) {
        if (line.startsWith("//!")) {
          docLines.push(line.replace(/^\/\/! ?/, ""));
        } else if (docLines.length > 0) {
          break;
        }
      }
      // Extract title from first doc line (after "# ")
      const name = f.replace(/\.rs$/, "");
      const title = docLines[0]?.replace(/^#\s*/, "") || name;
      examples.push({
        crate: pkgName,
        crateDir,
        name,
        title,
        doc: docLines.join("\n"),
      });
    }
  }

  return examples.sort((a, b) =>
    `${a.crate}/${a.name}`.localeCompare(`${b.crate}/${b.name}`)
  );
}

export default async function ExamplesPage() {
  const examples = await getExamples();

  return (
    <>
      <a href="/" className="back-link">← Home</a>
      <h1>Running Examples</h1>
      <p>
        {examples.length} example files in <code>crates/*/examples/</code> — each
        exercises a real capability cluster. Run with:{" "}
        <code>cargo run --example &lt;name&gt; -p &lt;crate&gt;</code>
      </p>
      <div className="source-notice">
        File names and doc comments read live from <code>crates/*/examples/*.rs</code>.
      </div>

      <div className="module-grid">
        {examples.map((ex) => (
          <div key={`${ex.crateDir}/${ex.name}`} className="module-card">
            <h3>{ex.title}</h3>
            <div style={{ fontSize: 10, color: "var(--muted)", marginBottom: 6 }}>
              <code>crates/{ex.crateDir}/examples/{ex.name}.rs</code>
            </div>
            <div style={{ fontSize: 10, color: "var(--muted)", marginBottom: 10 }}>
              <code>cargo run --example {ex.name} -p {ex.crate}</code>
            </div>
            <p style={{ fontSize: 11, color: "var(--muted)", margin: 0, whiteSpace: "pre-wrap" }}>
              {ex.doc.split("\n").slice(1, 4).join("\n")}
            </p>
          </div>
        ))}
      </div>
    </>
  );
}
