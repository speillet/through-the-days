// @vitest-environment node
import { existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { expect, it } from "vitest";
import { APP_ROOT, listFiles, read, SRC_ROOT, displayPath } from "./sources";

const HOTSPOT_CEILINGS = [
  ["api/memory.ts", 250],
  ["api/practice-preview/index.ts", 200],
  ["features/startup/StartupGate.tsx", 150],
  ["features/reading/PathView.tsx", 250],
] as const;

const PRACTICE_ROOT = resolve(APP_ROOT, "../../crates/journal-core/src/domains/practice");

it("keeps reflection models, status and reviewed catalogue independent of legacy storage", () => {
  const modelRoot = join(PRACTICE_ROOT, "model");
  for (const file of ["thought_record.rs", "guided.rs", "reflection_status.rs", "catalog.rs"]) {
    expect(existsSync(join(modelRoot, file))).toBe(true);
  }
  const guided = read(join(modelRoot, "guided.rs"));
  const thought = read(join(modelRoot, "thought_record.rs"));
  expect(guided).not.toMatch(/\b(?:CbtSession|RetainedCbtPrompt)\b|\bcbt::/);
  expect(thought).not.toMatch(/\b(?:GuidedExercise|GuidedTemplate|guided_catalog)\b/);
  for (const source of [guided, thought]) expect(source).toMatch(/reflection_status::/);
  for (const file of ["reflection_status.rs", "catalog.rs"]) {
    expect(read(join(modelRoot, file))).not.toMatch(/\b(?:CbtSession|GuidedExercise)\b/);
  }
});

it("keeps Practice aggregate models independent of persistence and application adapters", () => {
  const modelRoot = join(PRACTICE_ROOT, "model");
  expect(existsSync(modelRoot)).toBe(true);
  const violations = listFiles(modelRoot)
    .filter(path => /\.rs$/.test(path))
    .filter(path => /\b(?:Journal|rusqlite|EntryReader|ReadingReader|store|persistence|preservation|tauri|reqwest)\b|\bstd::(?:fs|net)\b/.test(read(path)))
    .map(displayPath);
  expect(violations).toEqual([]);
});

it("keeps the Practice schedule policy independent of either aggregate", () => {
  const policy = join(PRACTICE_ROOT, "model/schedule.rs");
  expect(existsSync(policy)).toBe(true);
  expect(read(policy)).not.toMatch(/\b(?:CbtActionPlan|CbtPractice)\b/);
  expect(read(join(PRACTICE_ROOT, "model/path.rs"))).not.toMatch(/\bCbtActionPlan\b/);
  for (const file of ["action_plans.rs", "paths.rs"]) {
    expect(read(join(PRACTICE_ROOT, file))).not.toMatch(/CbtActionPlan::(?:local_instant|valid_recorded_time|schedule_instant)/);
  }
});

/** Follow local module dependencies, including type contracts, re-exports and literal dynamic imports. */
function dependencies(entry: string, seen = new Set<string>()): string[] {
  if (seen.has(entry)) return [];
  seen.add(entry);
  const imports = Array.from(
    read(entry).matchAll(
      /\b(?:import|export)\s+(?:[^;'"`]*?\s+from\s*)?['"]([^'"]+)['"]|\bimport\s*\(\s*['"]([^'"]+)['"]/g,
    ),
    (match) => match[1] ?? match[2],
  );
  return imports.flatMap((specifier) => {
    if (!specifier.startsWith("."))
      return [`${displayPath(entry)} → ${specifier}`];
    const base = resolve(dirname(entry), specifier);
    const target = [
      base,
      `${base}.ts`,
      `${base}.tsx`,
      join(base, "index.ts"),
    ].find((path) => existsSync(path) && /\.(?:tsx?|json)$/.test(path));
    if (!target)
      throw new Error(
        `Unresolved local dependency: ${displayPath(entry)} → ${specifier}`,
      );
    return [
      `${displayPath(entry)} → ${displayPath(target)}`,
      ...(/\.tsx?$/.test(target) ? dependencies(target, seen) : []),
    ];
  });
}

it("keeps native and memory adapters independent of React composition", () => {
  const imports = ["tauri.ts", "memory.ts"].flatMap((name) =>
    dependencies(join(SRC_ROOT, "api", name)),
  );
  expect(
    imports.filter((edge) =>
      /→ (?:react(?:\/|$)|src\/api\/client\.ts$)/.test(edge),
    ),
  ).toEqual([]);
});

it("keeps journal contracts and command errors independent of renderer composition", () => {
  const imports = ["contracts.ts", "errors.ts"].flatMap((name) =>
    dependencies(join(SRC_ROOT, "api", name)),
  );
  expect(
    imports.filter((edge) =>
      /→ (?:react(?:\/|$)|@tauri-apps\/|src\/(?:state|features|components)\/|src\/api\/(?:client|memory|tauri)\.ts$)/.test(
        edge,
      ),
    ),
  ).toEqual([]);
});

it("keeps the analysis session independent of React, transport adapters and browser UI", () => {
  const path = join(SRC_ROOT, "features/cbt/analysis/session.ts");
  const imports = dependencies(path);
  expect(
    read(path).match(/\b(?:window|document|localStorage|navigator)\s*[.[]/g) ??
      [],
  ).toEqual([]);
  expect(
    imports.filter((edge) =>
      /→ (?:react(?:\/|$)|@tauri-apps\/|src\/(?:state|components)\/|src\/api\/(?:client|memory|tauri)\.ts$)/.test(
        edge,
      ),
    ),
  ).toEqual([]);
});

it("keeps renderer domain modules independent of UI, state, React and transports", () => {
  const domainFiles = listFiles(join(SRC_ROOT, "domain")).filter(
    (path) => /\.tsx?$/.test(path) && !/\.test\.tsx?$/.test(path),
  );
  const imports = domainFiles.flatMap((path) => dependencies(path));
  expect(
    imports.filter((edge) =>
      /→ (?:react(?:\/|$)|@tauri-apps\/|src\/(?:features|state|components)\/|src\/api\/(?:client|memory|tauri)\.ts$)/.test(
        edge,
      ),
    ),
  ).toEqual([]);
});

it("keeps leaf API contracts independent of React composition and concrete transports", () => {
  const typeModules = [
    "contracts.ts",
    "errors.ts",
    "types.ts",
    "cbt-types.ts",
    "practice-types.ts",
    "guided-types.ts",
    "ports/journal.ts",
    "ports/reading.ts",
    "ports/preservation.ts",
    "ports/ai.ts",
    "ports/desktop.ts",
  ].flatMap((name) => dependencies(join(SRC_ROOT, "api", name)));
  expect(
    typeModules.filter((edge) =>
      /→ (?:react(?:\/|$)|@tauri-apps\/|src\/(?:state|features|components)\/|src\/api\/(?:client|memory|tauri)\.ts$)/.test(
        edge,
      ),
    ),
  ).toEqual([]);
});

it("keeps feature and state consumers off the composed API hook", () => {
  const consumers = ["features", "state"].flatMap((directory) =>
    listFiles(join(SRC_ROOT, directory)).filter(
      (path) => /\.(?:ts|tsx)$/.test(path) && !/\.test\.tsx?$/.test(path),
    ),
  );
  const violations = consumers.flatMap((path) =>
    read(path).includes("useApi()") ? [displayPath(path)] : [],
  );
  expect(violations).toEqual([]);
});

it("keeps the extracted contract package independent of renderer and native frameworks", () => {
  const contractRoot = resolve(APP_ROOT, "../../packages/journal-contracts/src");
  const imports = listFiles(contractRoot)
    .filter((path) => /\.ts$/.test(path))
    .flatMap((path) => dependencies(path));
  expect(imports.filter((edge) => /→ (?:react(?:\/|$)|@tauri-apps\/)/.test(edge))).toEqual([]);
});

it("keeps renderer hotspots within their measured composition ceilings", () => {
  expect(
    HOTSPOT_CEILINGS.map(([path, ceiling]) => {
      const lines = read(join(SRC_ROOT, path)).split("\n").length - 1;
      return { path, lines, ceiling };
    }).filter(({ lines, ceiling }) => lines > ceiling),
  ).toEqual([]);
});

it("keeps preview authorities independent of React, browser storage and Tauri", () => {
  const sources = ["api/memory.ts", "api/practice-preview.ts"].flatMap((path) =>
    dependencies(join(SRC_ROOT, path)),
  );
  expect(
    sources.filter((edge) =>
      /→ (?:react(?:\/|$)|@tauri-apps\/)|\b(?:window|localStorage)\b/.test(edge),
    ),
  ).toEqual([]);
  expect(
    ["memory/validation.ts"].flatMap((path) =>
      read(join(SRC_ROOT, "api", path)).match(
        /\b(?:window|localStorage|navigator)\s*[.[]/g,
      ) ?? [],
    ),
  ).toEqual([]);
});

it("keeps native AI workflows independent of command and application-state internals", () => {
  const aiRoot = resolve(APP_ROOT, "src-tauri/src/ai");
  const workflowRoot = join(aiRoot, "application");
  if (!existsSync(workflowRoot)) return;
  const imports = listFiles(workflowRoot)
    .filter((path) => /\.rs$/.test(path))
    .flatMap((path) => {
      const source = read(path);
      return /crate::(?:commands|state)\b/.test(source)
        ? [displayPath(path)]
        : [];
    });
  expect(imports).toEqual([]);
  const composition = read(join(aiRoot, "mod.rs"));
  expect(composition.split("\n").length - 1).toBeLessThanOrEqual(250);
});

it("keeps startup and backup workflows on narrow renderer ports", () => {
  const sources = ["features/startup", "features/backup"].flatMap((directory) =>
    listFiles(join(SRC_ROOT, directory)).filter(
      (path) => /\.(?:ts|tsx)$/.test(path) && !/\.test\.tsx?$/.test(path),
    ),
  );
  const violations = sources.flatMap((path) => {
    const source = read(path);
    return /JournalApi|useApi\(\)|src\/api\/(?:memory|tauri|contracts)/.test(
      source,
    )
      ? [displayPath(path)]
      : [];
  });
  expect(violations).toEqual([]);
});
