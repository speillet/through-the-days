import { DEPTH_OPTIONS } from "../../domain/copy";
import { isIsoDate, isValidTimeZone } from "../../domain/dates";
import {
  JOURNAL_MARK_TYPES,
  JOURNAL_NODE_TYPES,
  MAX_DOCUMENT_DEPTH,
} from "../../domain/document";
import { isEmotionId } from "../../domain/emotions";
import { isBlank } from "../../domain/entry";
import {
  DEFAULT_PREFERENCES,
  isTextScale,
  TIMELINE_METRICS,
  THEME_OPTIONS,
  TIMELINE_RANGES,
} from "../../domain/preferences";
import type { CommandError, Entry, ErrorCode, Preferences } from "../types";
import { MAX_REVISION } from "./context";

type Failure = (code: ErrorCode) => CommandError;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

export function createMemoryValidation(failure: Failure) {
  function copy<T>(value: T): T {
    return JSON.parse(JSON.stringify(value)) as T;
  }

  function rejectUnknownKeys(
    value: Record<string, unknown>,
    allowed: readonly string[],
  ): void {
    if (Object.keys(value).some((key) => !allowed.includes(key))) {
      throw failure("document");
    }
  }

  function stringField(
    value: Record<string, unknown>,
    key: string,
    fallback?: string,
  ): string {
    const field = value[key];
    if (field === undefined && fallback !== undefined) return fallback;
    if (typeof field !== "string") throw failure("document");
    return field;
  }

  function booleanField(
    value: Record<string, unknown>,
    key: string,
    fallback: boolean,
  ): boolean {
    const field = value[key];
    if (field === undefined) return fallback;
    if (typeof field !== "boolean") throw failure("document");
    return field;
  }

  function scoreField(
    value: Record<string, unknown>,
    key: string,
  ): number | null {
    const field = value[key];
    if (field === undefined || field === null) return null;
    if (typeof field !== "number" || !Number.isInteger(field)) {
      throw failure("score");
    }
    return field;
  }

  const ENTRY_KEYS = [
    "id",
    "date",
    "slot",
    "document",
    "revision",
    "mood",
    "energy",
    "complete",
    "title",
    "pride",
    "progress",
    "emotion",
    "anotherEmotion",
    "depth",
    "reflection",
    "actions",
    "wins",
    "createdTimeZone",
    "includeInInsights",
  ] as const;
  const REFLECTION_KEYS = [
    "intention",
    "proudOf",
    "difficulty",
    "nextStep",
    "helped",
    "learned",
  ] as const;

  function normaliseEntry(input: unknown): Entry {
    if (!isRecord(input)) throw failure("document");
    rejectUnknownKeys(input, ENTRY_KEYS);
    const slot = input.slot;
    if (slot !== "morning" && slot !== "evening") throw failure("document");
    const depth = input.depth ?? "daily";
    if (depth !== "quick" && depth !== "daily" && depth !== "deep") {
      throw failure("document");
    }
    const revision = input.revision;
    if (
      typeof revision !== "number" ||
      !Number.isInteger(revision) ||
      revision < 0 ||
      revision > MAX_REVISION
    ) {
      throw failure("document");
    }
    if (!isRecord(input.document)) throw failure("document");
    const reflectionInput = input.reflection ?? {};
    if (!isRecord(reflectionInput)) throw failure("document");
    rejectUnknownKeys(reflectionInput, REFLECTION_KEYS);
    const reflection = Object.fromEntries(
      REFLECTION_KEYS.map((key) => [
        key,
        stringField(reflectionInput, key, ""),
      ]),
    ) as unknown as Entry["reflection"];
    const actions = input.actions ?? [];
    const wins = input.wins ?? [];
    if (!Array.isArray(actions) || !Array.isArray(wins)) {
      throw failure("document");
    }
    return {
      id: stringField(input, "id"),
      date: stringField(input, "date"),
      slot,
      document: copy(input.document),
      revision,
      mood: scoreField(input, "mood"),
      energy: scoreField(input, "energy"),
      complete: booleanField(input, "complete", false),
      title: stringField(input, "title", ""),
      pride: scoreField(input, "pride"),
      progress: scoreField(input, "progress"),
      emotion: stringField(input, "emotion", ""),
      anotherEmotion: stringField(input, "anotherEmotion", ""),
      depth,
      reflection,
      actions: actions.map((action: unknown) => {
        if (!isRecord(action)) throw failure("document");
        rejectUnknownKeys(action, ["id", "text", "category"]);
        return {
          id: stringField(action, "id"),
          text: stringField(action, "text"),
          category: stringField(action, "category"),
        };
      }),
      wins: wins.map((win: unknown) => {
        if (!isRecord(win)) throw failure("document");
        rejectUnknownKeys(win, ["id", "text", "origin", "includeInInsights"]);
        if (typeof win.includeInInsights !== "boolean") {
          throw failure("document");
        }
        return {
          id: stringField(win, "id"),
          text: stringField(win, "text"),
          origin: stringField(win, "origin") as Entry["wins"][number]["origin"],
          includeInInsights: win.includeInInsights,
        };
      }),
      createdTimeZone: stringField(input, "createdTimeZone", "Europe/Paris"),
      includeInInsights: booleanField(input, "includeInInsights", true),
    };
  }

  const UUID =
    /^(?:urn:uuid:)?(?:[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|\{[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\}|[0-9a-f]{32})$/i;
  const DOCUMENT_NODE_TYPES: ReadonlySet<string> = new Set(JOURNAL_NODE_TYPES);
  const DOCUMENT_MARK_TYPES: ReadonlySet<string> = new Set(JOURNAL_MARK_TYPES);

  function validateNode(node: unknown, depth: number): void {
    if (depth > MAX_DOCUMENT_DEPTH) throw failure("document");
    if (
      !isRecord(node) ||
      typeof node.type !== "string" ||
      !DOCUMENT_NODE_TYPES.has(node.type)
    ) {
      throw failure("document");
    }
    if (
      node.type === "text" &&
      (typeof node.text !== "string" || node.text === "")
    ) {
      throw failure("document");
    }
    if (node.marks !== undefined) {
      if (!Array.isArray(node.marks)) throw failure("document");
      for (const mark of node.marks) {
        if (
          !isRecord(mark) ||
          typeof mark.type !== "string" ||
          !DOCUMENT_MARK_TYPES.has(mark.type)
        ) {
          throw failure("document");
        }
      }
    }
    if (node.content !== undefined) {
      if (!Array.isArray(node.content)) throw failure("document");
      for (const child of node.content) validateNode(child, depth + 1);
    }
  }

  function validateEntry(entry: Entry): void {
    const inRange = (value: number | null, min: number) =>
      value === null || (value >= min && value <= 10);
    if (!inRange(entry.mood, 0) || !inRange(entry.energy, 0)) {
      throw failure("score");
    }
    if (!inRange(entry.pride, 1) || !inRange(entry.progress, 1)) {
      throw failure("score");
    }
    if (entry.emotion !== "" && !isEmotionId(entry.emotion)) {
      throw failure("emotion");
    }
    if (!isValidTimeZone(entry.createdTimeZone)) throw failure("date");
    const actionIds = new Set<string>();
    for (const action of entry.actions) {
      if (
        action.id === "" ||
        isBlank(action.text) ||
        actionIds.has(action.id)
      ) {
        throw failure("reflection");
      }
      actionIds.add(action.id);
    }
    const winIds = new Set<string>();
    let promoted = false;
    for (const win of entry.wins) {
      if (win.id === "" || isBlank(win.text) || winIds.has(win.id)) {
        throw failure("reflection");
      }
      if (win.origin !== "manual" && win.origin !== "pride") {
        throw failure("reflection");
      }
      winIds.add(win.id);
      if (win.origin === "pride") {
        if (promoted) throw failure("reflection");
        promoted = true;
      }
    }
    if (!isIsoDate(entry.date)) throw failure("date");
    if (!UUID.test(entry.id) || entry.document.type !== "doc") {
      throw failure("document");
    }
    validateNode(entry.document, 1);
  }

  const PREFERENCE_KEYS = Object.keys(
    DEFAULT_PREFERENCES,
  ) as (keyof Preferences)[];

  function normalisePreferences(input: unknown): Preferences {
    if (!isRecord(input)) throw failure("document");
    rejectUnknownKeys(input, PREFERENCE_KEYS);
    const merged = { ...DEFAULT_PREFERENCES, ...input } as Record<
      string,
      unknown
    >;
    for (const key of PREFERENCE_KEYS) {
      const expected = typeof DEFAULT_PREFERENCES[key];
      if (typeof merged[key] !== expected) throw failure("document");
    }
    const preferences = merged as unknown as Preferences;
    if (!isValidTimeZone(preferences.timeZone)) throw failure("date");
    if (!THEME_OPTIONS.some((option) => option.id === preferences.theme)) {
      throw failure("document");
    }
    if (
      !DEPTH_OPTIONS.some((option) => option.id === preferences.defaultDepth)
    ) {
      throw failure("document");
    }
    if (!isTextScale(preferences.textScale)) throw failure("document");
    if (
      !TIMELINE_RANGES.includes(preferences.timelineDays) ||
      !Array.isArray(preferences.timelineMetrics) ||
      preferences.timelineMetrics.some(
        (metric) => !TIMELINE_METRICS.includes(metric),
      )
    ) {
      throw failure("document");
    }
    return preferences;
  }

  return { normaliseEntry, validateEntry, normalisePreferences };
}
