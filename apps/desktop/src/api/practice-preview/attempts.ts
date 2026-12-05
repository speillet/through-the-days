import type { CbtSnapshot } from "../cbt-preview";
import { newActionPlan, newThoughtRecord } from "../../domain/cbt";
import { isIsoDate } from "../../domain/dates";
import { newGuidedExercise, templateForExercise } from "../../domain/guided";
import { EXERCISES } from "../../domain/practice";
import type {
  CbtExercise,
  CbtPractice,
  CbtPracticeAttempt,
  CbtRetainedAnalysis,
} from "../practice-types";
import type { Entry } from "../types";
import { normalizePracticeSnapshot } from "./snapshot";
import {
  clone,
  fail,
  UUID,
  type PracticeSnapshot,
  type Writers,
} from "./shared";
import { visible } from "./sources";

export function createPracticeAttempts(
  now: () => number,
  entries: () => Entry[],
  writers: Writers,
) {
  const rows = (data: CbtSnapshot) => (data.cbtPractices ??= []);
  const find = (data: CbtSnapshot, id: string) =>
    rows(data).find((row) => row.record.id === id && row.trashedAt === null) ??
    fail("notFound");

  const record = (data: CbtSnapshot, path: CbtPractice) => {
    if (
      (!path.target.trim() && path.targetOrigin === "person") ||
      path.target.length > 10_000 ||
      path.notes.length > 100_000 ||
      !Number.isInteger(path.revision) ||
      path.revision < 1 ||
      path.revision > 4_294_967_295
    ) {
      fail("cbt");
    }
    writers.instant(path.reviewLocalTime, path.reviewTimeZone);
    ((data.cbtPracticeHistory ??= {})[path.id] ??= []).push(clone(path));
  };

  const attempt = (
    data: CbtSnapshot,
    link: NonNullable<PracticeSnapshot["cbtPracticeLinks"]>[number],
  ): CbtPracticeAttempt => ({
    session: link.sessionId
      ? (data.cbtSessions?.find(
          (row) => row.record.id === link.sessionId && row.trashedAt === null,
        )?.record ?? null)
      : null,
    plan: link.planId
      ? (data.cbtPlans?.find(
          (row) => row.record.id === link.planId && row.trashedAt === null,
        )?.record ?? null)
      : null,
    guided: link.guidedId
      ? (data.guidedExercises?.find(
          (row) => row.record.id === link.guidedId && row.trashedAt === null,
        )?.record ?? null)
      : null,
  });

  function createAttempt(
    data: CbtSnapshot,
    id: string,
    date: string,
    exercise: CbtExercise,
    operationId: string,
    source: string | null = null,
  ): CbtPracticeAttempt {
    if (!isIsoDate(date)) fail("date");
    const old = data.cbtPracticeLinks?.find(
      (link) => link.operationId === operationId,
    );
    const operation = data.cbtPracticeOperations?.find(
      (item) => item.operationId === operationId,
    );
    if (
      operation &&
      (operation.practiceId !== id ||
        operation.date !== date ||
        operation.exercise !== exercise)
    ) {
      fail("conflict");
    }
    if (operation && !old) fail("notFound");
    if (old) {
      if (old.practiceId !== id) fail("conflict");
      const previous = attempt(data, old);
      if (!previous.session && !previous.plan && !previous.guided) {
        fail("notFound");
      }
      return clone(previous);
    }
    if (!Object.hasOwn(EXERCISES, exercise)) fail("cbt");
    const template = templateForExercise(exercise);
    const result: CbtPracticeAttempt = template
      ? {
          session: null,
          plan: null,
          guided: writers.guided(
            data,
            newGuidedExercise(template, date, source),
          ),
        }
      : exercise === "thoughtRecord"
        ? {
            session: writers.session(data, newThoughtRecord(date, source)),
            plan: null,
          }
        : {
            session: null,
            plan: writers.plan(data, {
              ...newActionPlan(
                date,
                exercise === "smallAction" ? "activation" : "problemSolving",
                data.preferences?.timeZone ?? "Europe/Paris",
              ),
              sourceEntryId: source,
            }),
          };
    (data.cbtPracticeLinks ??= []).push({
      operationId,
      practiceId: id,
      sessionId: result.session?.id ?? null,
      planId: result.plan?.id ?? null,
      guidedId: result.guided?.id ?? null,
    });
    (data.cbtPracticeOperations ??= []).push({
      operationId,
      practiceId: id,
      date,
      exercise,
    });
    return clone(result);
  }

  function createStart(
    data: CbtSnapshot,
    request: {
      operationId: string;
      target: string;
      date: string;
      exercise: CbtExercise;
    },
    analysis: CbtRetainedAnalysis | null = null,
  ) {
    normalizePracticeSnapshot(data);
    const old = rows(data).find(
      (row) => row.operationId === request.operationId,
    );
    if (old) {
      const original =
        data.cbtPracticeHistory?.[old.record.id]?.find(
          (path) => path.revision === 1,
        ) ?? fail("conflict");
      const operation = data.cbtPracticeOperations?.find(
        (item) => item.operationId === request.operationId,
      );
      const canonical = (value: unknown): unknown =>
        Array.isArray(value)
          ? value.map(canonical)
          : value && typeof value === "object"
            ? Object.fromEntries(
                Object.entries(value)
                  .sort(([a], [b]) => a.localeCompare(b))
                  .map(([key, item]) => [key, canonical(item)]),
              )
            : value;
      const compared = (analysis: CbtRetainedAnalysis | null) =>
        canonical(
          analysis
            ? { ...analysis, approach: analysis.approach ?? "cbt" }
            : null,
        );
      if (
        !operation ||
        operation.practiceId !== old.record.id ||
        operation.date !== request.date ||
        operation.exercise !== request.exercise ||
        original.target !== request.target ||
        original.exercise !== request.exercise ||
        JSON.stringify(compared(original.analysis)) !==
          JSON.stringify(compared(analysis))
      ) {
        fail("conflict");
      }
      find(data, old.record.id);
      const link =
        data.cbtPracticeLinks?.find(
          (link) => link.operationId === request.operationId,
        ) ?? fail("notFound");
      const current = attempt(data, link);
      if (!current.session && !current.plan && !current.guided) {
        fail("notFound");
      }
      return {
        practice: visible(old.record, entries()),
        attempt: clone(current),
      };
    }
    if (data.cbtPracticeCreationIds!.includes(request.operationId)) {
      fail("notFound");
    }
    if (!UUID.test(request.operationId)) fail("cbt");
    if (!request.target.trim() || !isIsoDate(request.date)) fail("cbt");
    const defaultTarget =
      analysis?.hypothesis.cycle.thought?.quote ??
      analysis?.hypothesis.evidence[0]?.quote;
    const path: CbtPractice = {
      id: crypto.randomUUID(),
      revision: 1,
      target: request.target,
      targetOrigin:
        analysis && request.target === defaultTarget ? "aiAccepted" : "person",
      exercise: request.exercise,
      notes: "",
      status: "active",
      reviewLocalTime: "",
      reviewTimeZone: "UTC",
      reviewAt: null,
      createdAt: now(),
      updatedAt: now(),
      finishedAt: null,
      analysis,
    };
    record(data, path);
    rows(data).push({
      record: path,
      trashedAt: null,
      operationId: request.operationId,
    });
    data.cbtPracticeCreationIds!.push(request.operationId);
    return {
      practice: clone(path),
      attempt: createAttempt(
        data,
        path.id,
        request.date,
        request.exercise,
        request.operationId,
        analysis?.sources[0]?.selection.entryId ?? null,
      ),
    };
  }

  return { rows, find, record, attempt, createAttempt, createStart };
}
