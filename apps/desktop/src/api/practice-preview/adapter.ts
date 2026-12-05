// Browser-only practice authority. It stores synthetic records and cannot contact a provider.
import { templateForExercise } from "../../domain/guided";
import type {
  CbtApproach,
  CbtAnalysisPreview,
  CbtAnalysisResult,
  CbtPractice,
  CbtPracticeApi,
  CbtRetainedAnalysis,
} from "../practice-types";
import type { Entry } from "../types";
import { EXERCISES } from "../../domain/practice";
import {
  checkedOutput,
  journalSources,
  sourceManifest,
  visible,
} from "./sources";
import { normalizePracticeSnapshot } from "./snapshot";
import {
  clone,
  fail,
  type Access,
  type JournalAnalysisFixture,
  type Writers,
} from "./shared";
import { createPracticeAttempts } from "./attempts";

/** Injectable synthetic provider boundary for browser tests; no key, HTTP or real model. */
export type { JournalAnalysisFixture, PracticeSnapshot } from "./shared";
export { journalSources, sourceManifest } from "./sources";
export {
  normalizePracticeSnapshot,
  purgePractice,
  scrubPracticeSources,
  validatePracticeSnapshot,
} from "./snapshot";
export function createPracticePreview(
  access: Access,
  now: () => number,
  entries: () => Entry[],
  writers: Writers,
  fixture?: JournalAnalysisFixture,
): CbtPracticeApi {
  const { rows, find, record, attempt, createAttempt, createStart } =
    createPracticeAttempts(now, entries, writers);
  let generation = 0;
  const completedFingerprints = new Set<string>();
  const versions = (approach: CbtApproach) =>
    approach === "cbt"
      ? {
          promptVersion: "journal-cbt-13",
          schemaVersion: "journal-cbt-schema-7",
        }
      : {
          promptVersion: "journal-act-1",
          schemaVersion: "journal-act-schema-1",
        };
  let current: {
    preview: CbtAnalysisPreview;
    result: CbtAnalysisResult | null;
  } | null = null;
  function check(id: string) {
    const operation =
      current?.preview.id === id ? current : fail("aiCancelled");
    if (
      sourceManifest(entries(), operation.preview.manifest.sources)
        .fingerprint !== operation.preview.manifest.fingerprint
    )
      fail("conflict");
    return operation;
  }
  return {
    async cbtJournalSources(from, to) {
      return journalSources(entries(), from, to);
    },
    async cbtSourceManifest(selections) {
      return sourceManifest(entries(), selections);
    },
    async cbtPractices() {
      return access((data) =>
        rows(data)
          .filter((row) => row.trashedAt === null)
          .map((row) => visible(row.record, entries()))
          .sort((a, b) => b.createdAt - a.createdAt),
      );
    },
    async cbtPractice(id) {
      return access((data) => visible(find(data, id).record, entries()));
    },
    async cbtPracticeHistory(id) {
      return access((data) => {
        if (!rows(data).some((row) => row.record.id === id)) fail("notFound");
        return (data.cbtPracticeHistory?.[id] ?? []).map((path) =>
          visible(path, entries()),
        );
      });
    },
    async cbtPracticeAttempts(id) {
      return access((data) => {
        find(data, id);
        return clone(
          (data.cbtPracticeLinks ?? [])
            .filter((link) => link.practiceId === id)
            .map((link) => attempt(data, link))
            .filter((a) => a.session || a.plan || a.guided)
            .sort((a, b) =>
              (a.session?.date ?? a.plan?.date ?? a.guided!.date).localeCompare(
                b.session?.date ?? b.plan?.date ?? b.guided!.date,
              ),
            ),
        );
      });
    },
    async createCbtPractice(request) {
      return access((data) => createStart(data, request), true);
    },
    async saveCbtPractice(input) {
      return access((data) => {
        const row = find(data, input.id),
          previous = row.record;
        if (previous.revision !== input.revision) fail("conflict");
        const target =
          previous.targetOrigin === "aiAccepted" &&
          input.targetOrigin === "aiAccepted" &&
          (!input.target || !previous.analysis)
            ? previous.target
            : input.target;
        const path: CbtPractice = {
          ...clone(input),
          target,
          targetOrigin:
            input.targetOrigin === "person" || target !== previous.target
              ? "person"
              : previous.targetOrigin,
          analysis: clone(previous.analysis),
          createdAt: previous.createdAt,
          updatedAt: Math.max(now(), previous.updatedAt),
          revision: input.revision + 1,
          finishedAt:
            previous.finishedAt ?? (input.status === "finished" ? now() : null),
          reviewAt:
            input.reviewLocalTime === previous.reviewLocalTime &&
            input.reviewTimeZone === previous.reviewTimeZone
              ? previous.reviewAt
              : writers.instant(input.reviewLocalTime, input.reviewTimeZone),
        };
        record(data, path);
        row.record = path;
        return visible(path, entries());
      }, true);
    },
    async clearCbtPracticeAnalysis(id, revision) {
      return access((data) => {
        const row = find(data, id);
        if (row.record.revision !== revision) fail("conflict");
        const clear = (path: CbtPractice): CbtPractice => ({
          ...path,
          analysis: null,
          target: path.targetOrigin === "aiAccepted" ? "" : path.target,
        });
        data.cbtPracticeHistory ??= {};
        data.cbtPracticeHistory[id] = (data.cbtPracticeHistory[id] ?? []).map(
          clear,
        );
        const path = {
          ...clear(row.record),
          revision: revision + 1,
          updatedAt: Math.max(now(), row.record.updatedAt),
        };
        record(data, path);
        row.record = path;
        return clone(path);
      }, true);
    },
    async createCbtPracticeAttempt(id, revision, date, exercise, operationId) {
      return access((data) => {
        normalizePracticeSnapshot(data);
        const path = find(data, id).record;
        const retry =
          data.cbtPracticeOperations?.some(
            (operation) => operation.operationId === operationId,
          ) ||
          data.cbtPracticeLinks?.some(
            (link) => link.operationId === operationId,
          );
        if (
          retry &&
          (!Number.isInteger(revision) ||
            revision <= 0 ||
            revision > path.revision)
        )
          fail("conflict");
        if (!retry && path.revision !== revision) fail("conflict");
        return createAttempt(data, id, date, exercise, operationId);
      }, true);
    },
    async trashCbtPractice(id, revision) {
      access((data) => {
        const row = find(data, id);
        if (row.record.revision !== revision) fail("conflict");
        row.trashedAt = now();
      }, true);
    },
    async cbtPracticeTrash() {
      return access((data) =>
        rows(data)
          .filter((row) => row.trashedAt !== null)
          .map((row) => ({
            practice: visible(row.record, entries()),
            deletedAt: row.trashedAt!,
            expiresAt: row.trashedAt! + 30 * 86_400,
          })),
      );
    },
    async restoreCbtPractice(id) {
      return access((data) => {
        const row =
          rows(data).find(
            (row) =>
              row.record.id === id &&
              row.trashedAt !== null &&
              row.trashedAt > now() - 30 * 86_400,
          ) ?? fail("notFound");
        const path = {
          ...row.record,
          revision: row.record.revision + 1,
          updatedAt: Math.max(now(), row.record.updatedAt),
        };
        record(data, path);
        row.record = path;
        row.trashedAt = null;
        return visible(path, entries());
      }, true);
    },
    async deleteCbtPracticePermanently(id) {
      access((data) => {
        normalizePracticeSnapshot(data);
        const index = rows(data).findIndex(
          (row) => row.record.id === id && row.trashedAt !== null,
        );
        if (index < 0) fail("notFound");
        rows(data).splice(index, 1);
        delete data.cbtPracticeHistory?.[id];
        data.cbtPracticeLinks = data.cbtPracticeLinks?.filter(
          (link) => link.practiceId !== id,
        );
        data.cbtPracticeOperations = data.cbtPracticeOperations?.filter(
          (operation) => operation.practiceId !== id,
        );
      }, true);
    },
    async cbtAnalysisStatus(approach = "cbt") {
      return {
        approach,
        enabled: !!fixture,
        ready: !!fixture,
        model: fixture?.model ?? null,
        ...versions(approach),
      };
    },
    async prepareCbtJournalAnalysis(model, selections, approach = "cbt") {
      if (!fixture || fixture.model !== model) fail("aiNotReady");
      const manifest = sourceManifest(entries(), selections);
      if (completedFingerprints.has(`${approach}:${manifest.fingerprint}`))
        fail("aiRepeated");
      generation++;
      current = {
        preview: { id: crypto.randomUUID(), model, manifest, approach },
        result: null,
      };
      return clone(current.preview);
    },
    async sendCbtJournalAnalysis(id) {
      if (!fixture) fail("aiNotReady");
      const operation = check(id),
        epoch = generation;
      if (operation.result) fail("aiRepeated");
      const raw = clone(
        await fixture.respond(
          clone(operation.preview.manifest),
          operation.preview.approach ?? "cbt",
        ),
      );
      if (epoch !== generation) fail("aiCancelled");
      check(id);
      const output = checkedOutput(
        raw,
        operation.preview.manifest,
        operation.preview.approach ?? "cbt",
      );
      if (epoch !== generation) fail("aiCancelled");
      check(id);
      completedFingerprints.add(
        `${operation.preview.approach ?? "cbt"}:${operation.preview.manifest.fingerprint}`,
      );
      return clone(
        (operation.result = {
          id,
          approach: operation.preview.approach ?? "cbt",
          model: fixture.model,
          ...versions(operation.preview.approach ?? "cbt"),
          ...output,
        }),
      );
    },
    async acceptCbtJournalAnalysis(request) {
      const operation = check(request.id),
        hypothesis =
          operation.result?.hypotheses[request.candidate] ??
          fail("aiInvalidOutput");
      const approach = operation.preview.approach ?? "cbt";
      if (
        !Object.hasOwn(EXERCISES, request.exercise) ||
        (approach === "act" && !templateForExercise(request.exercise)) ||
        (approach === "cbt" && templateForExercise(request.exercise))
      )
        fail("aiInvalidOutput");
      const analysis: CbtRetainedAnalysis = {
        approach: operation.preview.approach ?? "cbt",
        model: operation.preview.model,
        promptVersion: operation.result!.promptVersion,
        schemaVersion: operation.result!.schemaVersion,
        hypothesis: clone(hypothesis),
        sources: operation.preview.manifest.sources.map((source) => ({
          selection: {
            entryId: source.entryId,
            revision: source.revision,
            field: source.field,
          },
          date: source.date,
          slot: source.slot,
        })),
      };
      return access((data) => createStart(data, request, analysis), true);
    },
    async cancelCbtJournalAnalysis() {
      generation++;
      current = null;
    },
  };
}
