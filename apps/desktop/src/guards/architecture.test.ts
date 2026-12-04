// @vitest-environment node
import { existsSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { expect, it } from 'vitest';
import { read, SRC_ROOT, displayPath } from './sources';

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
    if (!specifier.startsWith('.')) return [`${displayPath(entry)} → ${specifier}`];
    const base = resolve(dirname(entry), specifier);
    const target = [base, `${base}.ts`, `${base}.tsx`, join(base, 'index.ts')].find(
      (path) => existsSync(path) && /\.(?:tsx?|json)$/.test(path),
    );
    if (!target) throw new Error(`Unresolved local dependency: ${displayPath(entry)} → ${specifier}`);
    return [
      `${displayPath(entry)} → ${displayPath(target)}`,
      ...(/\.tsx?$/.test(target) ? dependencies(target, seen) : []),
    ];
  });
}

it('keeps native and memory adapters independent of React composition', () => {
  const imports = ['tauri.ts', 'memory.ts'].flatMap((name) => dependencies(join(SRC_ROOT, 'api', name)));
  expect(imports.filter((edge) => /→ (?:react(?:\/|$)|src\/api\/client\.ts$)/.test(edge))).toEqual([]);
});

it('keeps journal contracts and command errors independent of renderer composition', () => {
  const imports = ['contracts.ts', 'errors.ts'].flatMap((name) => dependencies(join(SRC_ROOT, 'api', name)));
  expect(
    imports.filter((edge) =>
      /→ (?:react(?:\/|$)|@tauri-apps\/|src\/(?:state|features|components)\/|src\/api\/(?:client|memory|tauri)\.ts$)/.test(
        edge,
      ),
    ),
  ).toEqual([]);
});

it('keeps the analysis session independent of React, transport adapters and browser UI', () => {
  const path = join(SRC_ROOT, 'features/cbt/analysis/session.ts');
  const imports = dependencies(path);
  expect(read(path).match(/\b(?:window|document|localStorage|navigator)\s*[.[]/g) ?? []).toEqual([]);
  expect(
    imports.filter((edge) =>
      /→ (?:react(?:\/|$)|@tauri-apps\/|src\/(?:state|components)\/|src\/api\/(?:client|memory|tauri)\.ts$)/.test(
        edge,
      ),
    ),
  ).toEqual([]);
});
