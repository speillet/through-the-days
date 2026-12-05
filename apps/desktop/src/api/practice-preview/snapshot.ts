import type { CbtSnapshot } from "../cbt-preview";
import { guidedTemplate } from "../../domain/guided";
import type { CbtPractice } from "../practice-types";
import { fail, UUID, type PracticeSnapshot } from "./shared";

/** Older preview stores lacked retry ledgers; infer only metadata from existing records. */
export function normalizePracticeSnapshot(data: CbtSnapshot) {
  const paths = data.cbtPractices ?? [];
  if (data.cbtPracticeCreationIds === undefined) {
    data.cbtPracticeCreationIds = paths.map((row) => row.operationId);
  }
  data.cbtPracticeOperations ??= [];
  for (const link of data.cbtPracticeLinks ?? []) {
    if (
      data.cbtPracticeOperations.some(
        (operation) => operation.operationId === link.operationId,
      )
    ) {
      continue;
    }
    const path = paths.find((row) => row.record.id === link.practiceId);
    const original = data.cbtPracticeHistory?.[link.practiceId]?.find(
      (record) => record.revision === 1,
    );
    const session = link.sessionId
      ? (data.cbtSessions?.find((row) => row.record.id === link.sessionId)
          ?.record ?? data.cbtSessionHistory?.[link.sessionId]?.[0])
      : null;
    const plan = link.planId
      ? (data.cbtPlanHistory?.[link.planId]?.[0] ??
        data.cbtPlans?.find((row) => row.record.id === link.planId)?.record)
      : null;
    const guided = link.guidedId
      ? (data.guidedExercises?.find((row) => row.record.id === link.guidedId)
          ?.record ?? data.guidedHistory?.[link.guidedId]?.[0])
      : null;
    const legacy = path as typeof path & { start?: { date?: string } };
    const date =
      session?.date ?? plan?.date ?? guided?.date ?? legacy?.start?.date;
    const exercise =
      path?.operationId === link.operationId
        ? original?.exercise
        : session
          ? "thoughtRecord"
          : plan
            ? plan.kind === "activation"
              ? "smallAction"
              : "problemSolving"
            : guided
              ? guidedTemplate(guided.templateId)?.exercise
              : undefined;
    if (date && exercise) {
      data.cbtPracticeOperations.push({
        operationId: link.operationId,
        practiceId: link.practiceId,
        date,
        exercise,
      });
    }
  }
  for (const row of paths) {
    delete (row as typeof row & { start?: unknown }).start;
  }
}

export function validatePracticeSnapshot(data: CbtSnapshot) {
  normalizePracticeSnapshot(data);
  const ids = data.cbtPracticeCreationIds!;
  if (
    !Array.isArray(ids) ||
    ids.some((id) => typeof id !== "string" || !UUID.test(id)) ||
    new Set(ids).size !== ids.length
  ) {
    fail("cbt");
  }
  if ((data.cbtPractices ?? []).some((row) => !ids.includes(row.operationId))) {
    fail("cbt");
  }
}

export function purgePractice(data: CbtSnapshot, now: number) {
  normalizePracticeSnapshot(data);
  const expired = (data.cbtPractices ?? [])
    .filter(
      (row) => row.trashedAt !== null && row.trashedAt <= now - 30 * 86_400,
    )
    .map((row) => row.record.id);
  data.cbtPractices = (data.cbtPractices ?? []).filter(
    (row) => !expired.includes(row.record.id),
  );
  for (const id of expired) delete data.cbtPracticeHistory?.[id];
  data.cbtPracticeLinks = (data.cbtPracticeLinks ?? []).filter(
    (link) => !expired.includes(link.practiceId),
  );
  data.cbtPracticeOperations = data.cbtPracticeOperations?.filter(
    (operation) => !expired.includes(operation.practiceId),
  );
  return expired.length > 0;
}

export function scrubPracticeSources(
  data: PracticeSnapshot,
  allIds: Set<string>,
) {
  const scrub = (path: CbtPractice) => {
    if (
      path.analysis?.sources.some(
        (source) => !allIds.has(source.selection.entryId),
      )
    ) {
      path.analysis = null;
      if (path.targetOrigin === "aiAccepted") path.target = "";
    }
  };
  for (const row of data.cbtPractices ?? []) scrub(row.record);
  for (const row of data.cbtPractices ?? []) {
    delete (row as typeof row & { start?: unknown }).start;
  }
  for (const versions of Object.values(data.cbtPracticeHistory ?? {})) {
    for (const path of versions) scrub(path);
  }
}
