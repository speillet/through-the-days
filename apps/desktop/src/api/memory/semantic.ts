// Synthetic browser authority. Native journal-core and its evaluated provider remain authoritative.
import type {
  CommandError,
  Entry,
  ErrorCode,
  SemanticTopicPort,
  SemanticSourceChoice,
  SemanticManifest,
  SemanticSelection,
  SemanticModelReply,
  SemanticRun,
  SemanticRunView,
  TopicPreview,
  TopicStatus,
} from "@through-the-days/contracts";
import type { TopicRecallQuery, TopicRecallChoice } from "@through-the-days/contracts";
export interface TopicRecallEvidence { run:SemanticRun; current:boolean; sources:[string,SemanticSourceChoice][]; passages:import("@through-the-days/contracts").SemanticPassage[] }
import type { Loaded, PersistedState } from "./context";
import { fields, countSelectedWords } from "../keyword-preview/calculation";
import { KEYWORD_TOKENIZATION, KEYWORD_OFFSETS } from "../../domain/keywords";
import { isJournalDate, stepDays } from "../../domain/dates";
import { fnv1a } from "../reading-preview";
export interface SemanticFixture {
  respond(
    manifest: SemanticManifest,
  ): SemanticModelReply | Promise<SemanticModelReply>;
}
interface Context {
  load(): Loaded;
  commit(loaded: Loaded): void;
  requireReady(): void;
  nowUnix(): number;
  activeEntries(state: PersistedState): Entry[];
  failure(code: ErrorCode): CommandError;
}
const METHOD = {
  model: "gpt-5.4-mini-2026-03-17",
  promptVersion: "semantic-topics-1",
  schemaVersion: "semantic-topics-schema-1",
};
const clone = <T>(value: T): T => structuredClone(value);
function validReply(reply: SemanticModelReply, m: SemanticManifest): boolean {
  const ids = new Set(m.passages.map((p) => p.id));
  const seen = new Set<string>();
  return (
    ["topics", "insufficientEvidence", "urgentHumanSupport", "pause"].includes(
      reply.mode,
    ) &&
    Object.keys(reply).sort().join() === "matches,mode" &&
    Array.isArray(reply.matches) &&
    reply.matches.length <= 32 &&
    (reply.mode === "topics") === !!reply.matches.length &&
    reply.matches.every(
      (p) =>
        Object.keys(p).sort().join() === "confidence,passageId,relation" &&
        ids.has(p.passageId) &&
        !seen.has(p.passageId) &&
        !!seen.add(p.passageId) &&
        ["mention", "qualified", "deniedOrHypothetical", "uncertain"].includes(
          p.relation,
        ) &&
        ["supported", "tentative"].includes(p.confidence) &&
        (p.relation !== "uncertain" || p.confidence === "tentative"),
    )
  );
}
export function createMemorySemanticAdapter(
  c: Context,
  fixture?: SemanticFixture,
): SemanticTopicPort & { cancel(): void; topicChoices(savedOnly?:boolean):TopicRecallChoice[]; topicEvidence(query:TopicRecallQuery):TopicRecallEvidence[] } {
  let generation = 0;
  let operation: {
    preview: TopicPreview;
    attempted: boolean;
    output?: SemanticModelReply;
  } | null = null;
  const fail = (code: ErrorCode = "semantic"): never => {
    throw c.failure(code);
  };
  const loaded = () => {
    c.requireReady();
    return c.load();
  };
  function choices(from: string, to: string): SemanticSourceChoice[] {
    if (
      !isJournalDate(from) ||
      !isJournalDate(to) ||
      from > to ||
      to > (stepDays(from, 89) ?? "9999-12-31")
    )
      fail("date");
    return c
      .activeEntries(loaded().state)
      .filter((e) => e.includeInInsights && e.date >= from && e.date <= to)
      .sort(
        (a, b) =>
          a.date.localeCompare(b.date) ||
          a.slot.localeCompare(b.slot) ||
          a.id.localeCompare(b.id),
      )
      .flatMap((e) =>
        fields(e)
          .filter(([, , t]) => t.trim())
          .map(([field, label, text]) => ({
            selection: { entryId: e.id, revision: e.revision, field },
            date: e.date,
            slot: e.slot,
            label,
            bytes: new TextEncoder().encode(text).length,
            words: countSelectedWords(text),
            preview: [...text].slice(0, 120).join(""),
          })),
      );
  }
  function manifest(selection: SemanticSelection): SemanticManifest {
    const state = loaded().state;
    const k = state.journal.keywords?.keywords.find(
      (k) => k.id === selection.keywordId && !k.hidden,
    );
    if (!k || k.revision !== selection.keywordRevision) fail("conflict");
    if (!selection.fields.length || selection.fields.length > 12) fail();
    const available = choices(selection.from, selection.to);
    const seen = new Set<string>();
    const sources = selection.fields.map((s, i) => {
      const key = s.entryId + ":" + s.field;
      if (seen.has(key)) fail();
      seen.add(key);
      const choice =
        available.find(
          (a) =>
            a.selection.entryId === s.entryId &&
            a.selection.revision === s.revision &&
            a.selection.field === s.field,
        ) ?? fail("conflict");
      const entry = c.activeEntries(state).find((e) => e.id === s.entryId)!;
      const text = fields(entry).find(([field]) => field === s.field)![2];
      return { id: `source-${i + 1}`, choice, text };
    });
    if (
      sources.reduce((sum, s) => sum + s.choice.bytes, 0) > 8000 ||
      new Set(sources.map((s) => s.choice.date)).size > 7
    )
      fail("aiTooLong");
    const passages: SemanticManifest["passages"] = [];
    for (const source of sources) {
      let start = 0,
        end = 0,
        n = 0;
      const points = [...source.text];
      for (let i = 0; i < points.length; i++) {
        const ch = points[i];
        end += ch.length;
        n++;
        if (
          ch === "\n" ||
          /[。！？]/u.test(ch) ||
          (/[.!?]/u.test(ch) &&
            (!points[i + 1] || /\s/u.test(points[i + 1]))) ||
          n === 280 ||
          i === points.length - 1
        ) {
          const quote = source.text.slice(start, end);
          if (quote.trim())
            passages.push({
              id: `passage-${passages.length + 1}`,
              sourceId: source.id,
              startOffset: start,
              endOffset: end,
              quote,
            });
          start = end;
          n = 0;
        }
      }
    }
    if (!passages.length || passages.length > 256) fail();
    return {
      selection: clone(selection),
      topicTerm: k!.term,
      catalogueVersion: "semantic-passages-v1",
      tokenization: KEYWORD_TOKENIZATION,
      offsets: KEYWORD_OFFSETS,
      sources,
      passages,
      words: sources.reduce((sum, s) => sum + s.choice.words, 0),
      recordedDates: new Set(sources.map((s) => s.choice.date)).size,
      calendarDays:
        Math.round(
          (Date.parse(selection.to) - Date.parse(selection.from)) / 86400000,
        ) + 1,
      fingerprint: fnv1a(JSON.stringify([selection, k!.term, sources]))
        .toString(16)
        .padStart(8, "0")
        .repeat(8),
    };
  }
  function view(run: SemanticRun): SemanticRunView {
    let m: SemanticManifest;
    try {
      m = manifest(run.selection);
      if (m.fingerprint !== run.fingerprint) throw c.failure("conflict");
    } catch {
      return {
        run: clone(run),
        current: false,
        counts: null,
        sources: [],
        passages: [],
      };
    }
    const passages = m.passages.filter((p) =>
      run.matches.some((x) => x.interpretation.passageId === p.id),
    );
    const matched = m.sources.filter((s) =>
      passages.some((p) => p.sourceId === s.id),
    );
    return {
      run: clone(run),
      current: true,
      sources: m.sources.map((s) => s.choice),
      passages,
      counts: {
        proposedPassages: passages.length,
        acceptedAssociations: run.matches.filter((m) => m.review === "accepted")
          .length,
        rejectedAssociations: run.matches.filter((m) => m.review === "rejected")
          .length,
        matchingEntries: new Set(matched.map((s) => s.choice.selection.entryId))
          .size,
        matchingDates: new Set(matched.map((s) => s.choice.date)).size,
        selectedWords: m.words,
        recordedDates: m.recordedDates,
        calendarDays: m.calendarDays,
        proposedPerThousandWords: m.words
          ? (passages.length * 1000) / m.words
          : null,
      },
    };
  }
  function current(id: string) {
    if (!operation || operation.preview.id !== id) fail("aiCancelled");
    if (
      manifest(operation!.preview.manifest.selection).fingerprint !==
      operation!.preview.manifest.fingerprint
    )
      fail("conflict");
    return operation!;
  }
  const status: TopicStatus = {
    enabled: !!fixture,
    ready: !!fixture,
    model: fixture ? METHOD.model : null,
    promptVersion: METHOD.promptVersion,
    schemaVersion: METHOD.schemaVersion,
  };
  return {
    topicChoices(savedOnly=true) {
      const {journal}=loaded().state;
      const ids=new Set((journal.semanticRuns??[]).map(r=>r.selection.keywordId));
      return (journal.keywords?.keywords??[]).filter(k=>!k.hidden&&(!savedOnly||ids.has(k.id))).map(k=>({id:k.id,revision:k.revision,term:k.term}));
    },
    topicEvidence(query) {
      const selected=(loaded().state.journal.semanticRuns??[]).filter(r=>r.selection.keywordId===query.keywordId&&r.selection.from<=query.to&&r.selection.to>=query.from).slice().reverse();
      if(selected.length>256) return fail("memory");
      return selected.map(run=>{
        const current=view(run);
        return {run:current.run,current:current.current,passages:current.passages,
          sources:current.sources.map((choice,i):[string,SemanticSourceChoice]=>[`source-${i+1}`,choice])};
      });
    },
    cancel() {
      generation++;
      operation = null;
    },
    async semanticTopicStatus() {
      return clone(status);
    },
    async semanticTopicSources(from, to) {
      return choices(from, to);
    },
    async prepareSemanticTopics(model, selection) {
      if (!fixture || model !== METHOD.model) fail("aiNotReady");
      generation++;
      const preview = {
        id: crypto.randomUUID(),
        model,
        manifest: manifest(selection),
      };
      operation = { preview, attempted: false };
      return clone(preview);
    },
    async sendSemanticTopics(id) {
      const op = current(id);
      if (!fixture || op.attempted) fail("aiNotReady");
      op.attempted = true;
      const version = generation;
      const reply = await fixture!.respond(clone(op.preview.manifest));
      if (version !== generation) fail("aiCancelled");
      current(id);
      if (!validReply(reply, op.preview.manifest)) fail("aiInvalidOutput");
      op.output = clone(reply);
      return { id, ...METHOD, output: clone(reply) };
    },
    async saveSemanticTopics(id, operationId) {
      const op = current(id);
      if (!op.output) fail("aiNotReady");
      const data = loaded();
      const runs = (data.state.journal.semanticRuns ??= []);
      const previous = runs.find((r) => r.id === operationId);
      if (previous) {
        if (
          previous.fingerprint !== op.preview.manifest.fingerprint ||
          previous.mode !== op.output!.mode ||
          JSON.stringify(previous.method) !== JSON.stringify(METHOD) ||
          JSON.stringify(previous.matches.map((m) => m.interpretation)) !==
            JSON.stringify(op.output!.matches)
        )
          fail("conflict");
        return view(previous);
      }
      const ids = (data.state.journal.semanticIds ??= []);
      if (ids.includes(operationId)) fail("notFound");
      const m = op.preview.manifest;
      const run: SemanticRun = {
        id: operationId,
        revision: 1,
        createdAt: c.nowUnix(),
        method: METHOD,
        selection: clone(m.selection),
        fingerprint: m.fingerprint,
        catalogueVersion: m.catalogueVersion,
        tokenization: m.tokenization,
        offsets: m.offsets,
        mode: op.output!.mode,
        matches: op.output!.matches.map((interpretation) => ({
          interpretation: clone(interpretation),
          review: "unreviewed",
        })),
      };
      runs.push(run);
      ids.push(run.id);
      c.commit(data);
      return view(run);
    },
    async getSemanticRuns(keywordId) {
      return (loaded().state.journal.semanticRuns ?? [])
        .filter((r) => r.selection.keywordId === keywordId)
        .reverse()
        .map(view);
    },
    async reviewSemanticMatch(id, revision, passageId, review) {
      const data = loaded();
      const run =
        data.state.journal.semanticRuns?.find((r) => r.id === id) ??
        fail("notFound");
      if (run.revision !== revision || !view(run).current) fail("conflict");
      const m =
        run.matches.find((m) => m.interpretation.passageId === passageId) ??
        fail("notFound");
      m.review = review;
      run.revision++;
      c.commit(data);
      return view(run);
    },
    async deleteSemanticRun(id, revision) {
      const data = loaded();
      const run = data.state.journal.semanticRuns?.find((r) => r.id === id);
      if (run && run.revision !== revision) fail("conflict");
      data.state.journal.semanticRuns = data.state.journal.semanticRuns?.filter(
        (r) => r.id !== id,
      );
      c.commit(data);
    },
  };
}
