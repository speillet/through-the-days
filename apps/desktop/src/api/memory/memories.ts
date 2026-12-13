import type {
  Entry,
  CommandError,
  ErrorCode,
  MemoryPort,
  MemoryExcerpt,
  MemorySourceRef,
  MemoryCard,
  MemoryCardView,
} from "@through-the-days/contracts";
import type { Loaded, PersistedState } from "./context";
import { fields } from "../keyword-preview/calculation";
import { fnv1a, previewSearchSpan } from "../reading-preview";
import { isJournalDate, stepDays } from "../../domain/dates";
import {
  MEMORY_METHOD,
  MEMORY_CARD_METHOD,
  MEMORY_OFFSETS,
  validMemorySource,
  validMemoryCard,
  memoryTitle,
  memoryUuid,
} from "./memories-validation";
interface Context {
  load(): Loaded;
  commit(loaded: Loaded): void;
  requireReady(): void;
  nowUnix(): number;
  activeEntries(state: PersistedState): Entry[];
  failure(code: ErrorCode): CommandError;
}
const clone = <T>(value: T): T => structuredClone(value);
// Source fingerprints in the synthetic browser preview are not cryptographic protection.
const hash = (s: string) => fnv1a(s).toString(16).padStart(8, "0").repeat(8);
export function createMemoryMemoriesAdapter(c: Context): MemoryPort {
  const fail = (code: ErrorCode = "memory"): never => {
    throw c.failure(code);
  };
  const load = () => {
    c.requireReady();
    return c.load();
  };
  function resolve(
    data: Loaded,
    source: MemorySourceRef,
  ): MemoryExcerpt | null {
    if (!validMemorySource(source)) fail();
    const entry = c
      .activeEntries(data.state)
      .find((e) => e.id === source.entryId);
    if (
      !entry ||
      !entry.includeInInsights ||
      entry.revision !== source.entryRevision
    )
      return null;
    const field = fields(entry).find(([field]) => field === source.field);
    if (!field || hash(field[2]) !== source.fingerprint) return null;
    const text = field[2],
      quote = text.slice(source.startOffset, source.endOffset);
    const scalarBoundary = (offset: number) =>
      !(
        offset > 0 &&
        offset < text.length &&
        /[\ud800-\udbff]/u.test(text[offset - 1]) &&
        /[\udc00-\udfff]/u.test(text[offset])
      );
    if (
      source.endOffset > text.length ||
      !scalarBoundary(source.startOffset) ||
      !scalarBoundary(source.endOffset) ||
      !quote.trim() ||
      [...quote].length > 384
    )
      fail();
    return {
      source: clone(source),
      date: entry.date,
      slot: entry.slot,
      label: field[1],
      quote,
    };
  }
  function view(data: Loaded, card: MemoryCard): MemoryCardView {
    if (!validMemoryCard(card)) fail();
    const excerpt = resolve(data, card.source);
    if (excerpt && (excerpt.date !== card.date || excerpt.slot !== card.slot))
      fail();
    return {
      card: clone(card),
      current: !!excerpt,
      excerpt: card.hidden ? null : excerpt,
    };
  }
  return {
    async lookingBack(query) {
      if (
        !isJournalDate(query.from) ||
        !isJournalDate(query.to) ||
        query.from > query.to ||
        query.to > (stepDays(query.from, 36599) ?? "9999-12-31")
      )
        fail("date");
      if (
        typeof query.text !== "string" ||
        !query.text.trim() ||
        new TextEncoder().encode(query.text).length > 256 ||
        /[\u0000-\u0008\u000e-\u001f\u007f-\u009f]/u.test(query.text) ||
        ![null, undefined, "morning", "evening"].includes(query.slot)
      )
        fail();
      if (
        Object.keys(query).some(
          (k) => !["text", "from", "to", "slot"].includes(k),
        )
      )
        fail();
      const entries = c
        .activeEntries(load().state)
        .filter(
          (e) =>
            e.includeInInsights &&
            e.date >= query.from &&
            e.date <= query.to &&
            (!query.slot || e.slot === query.slot),
        )
        .sort(
          (a, b) =>
            b.date.localeCompare(a.date) ||
            Number(a.slot === "evening") - Number(b.slot === "evening") ||
            a.id.localeCompare(b.id),
        );
      const selected = entries.flatMap((entry) =>
        fields(entry)
          .filter(([, , t]) => !!t.trim())
          .sort((a, b) => a[0].localeCompare(b[0]))
          .map((field) => ({ entry, field })),
      );
      if (
        selected.length > 4096 ||
        selected.reduce(
          (sum, s) => sum + new TextEncoder().encode(s.field[2]).length,
          0,
        ) > 8388608
      )
        fail();
      const matches = selected.flatMap((s) => {
        const span = previewSearchSpan(s.field[2], query.text);
        return span ? [{ ...s, span }] : [];
      });
      const excerpts: MemoryExcerpt[] = matches
        .slice(0, 5)
        .map(({ entry, field: [field, label, text], span }) => {
          const start =
            span.start -
            [...text.slice(0, span.start)].slice(-64).join("").length;
          const after =
            span.end + [...text.slice(span.end)].slice(0, 64).join("").length;
          const quote = [...text.slice(start, after)].slice(0, 384).join("");
          return {
            source: {
              entryId: entry.id,
              entryRevision: entry.revision,
              field,
              startOffset: start,
              endOffset: start + quote.length,
              fingerprint: hash(text),
            },
            date: entry.date,
            slot: entry.slot,
            label,
            quote,
          };
        });
      const from = new Date(query.from + "T00:00:00Z"),
        to = new Date(query.to + "T00:00:00Z");
      return {
        query: clone(query),
        method: MEMORY_METHOD,
        offsets: MEMORY_OFFSETS,
        coverage: {
          calendarDays:
            Math.round((to.getTime() - from.getTime()) / 86400000) + 1,
          eligibleEntries: new Set(selected.map((s) => s.entry.id)).size,
          recordedDates: new Set(selected.map((s) => s.entry.date)).size,
          matchingFields: matches.length,
        },
        excerpts,
      };
    },
    async pinMemory(id, title, source) {
      if (!memoryUuid(id) || !memoryTitle(title) || !validMemorySource(source))
        fail();
      const data = load(),
        ids = (data.state.journal.memoryIds ??= {}),
        cards = (data.state.journal.memoryCards ??= []);
      const canonical = {
        entryId: source.entryId,
        entryRevision: source.entryRevision,
        field: source.field,
        startOffset: source.startOffset,
        endOffset: source.endOffset,
        fingerprint: source.fingerprint,
      };
      const fingerprint = hash(JSON.stringify([title, canonical]));
      if (Object.hasOwn(ids, id)) {
        if (ids[id] !== fingerprint) fail("conflict");
        const card = cards.find((c) => c.id === id) ?? fail("notFound");
        return view(data, card);
      }
      const excerpt = resolve(data, source) ?? fail("conflict");
      const card: MemoryCard = {
        id,
        revision: 1,
        createdAt: c.nowUnix(),
        title,
        hidden: false,
        source: clone(source),
        date: excerpt.date,
        slot: excerpt.slot,
        method: MEMORY_CARD_METHOD,
        offsets: MEMORY_OFFSETS,
      };
      if (!validMemoryCard(card)) fail();
      ids[id] = fingerprint;
      cards.push(card);
      c.commit(data);
      return view(data, card);
    },
    async getMemoryCards(includeHidden) {
      const data = load();
      return [...(data.state.journal.memoryCards ?? [])]
        .filter((c) => includeHidden || !c.hidden)
        .sort((a, b) => b.createdAt - a.createdAt || a.id.localeCompare(b.id))
        .map((card) => view(data, card));
    },
    async updateMemoryCard(id, revision, title, hidden) {
      if (!memoryTitle(title) || typeof hidden !== "boolean") fail();
      const data = load(),
        card =
          data.state.journal.memoryCards?.find((c) => c.id === id) ??
          fail("notFound");
      if (card.revision !== revision || revision >= 4294967295)
        fail("conflict");
      card.revision++;
      card.title = title;
      card.hidden = hidden;
      c.commit(data);
      return view(data, card);
    },
    async deleteMemoryCard(id, revision) {
      const data = load(),
        card = data.state.journal.memoryCards?.find((c) => c.id === id);
      if (card && card.revision !== revision) fail("conflict");
      data.state.journal.memoryCards = data.state.journal.memoryCards?.filter(
        (c) => c.id !== id,
      );
      c.commit(data);
    },
  };
}
