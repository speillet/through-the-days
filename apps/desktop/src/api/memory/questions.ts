// Synthetic browser counterpart; provider networking exists only in native Ai.
import type {
  CommandError,
  Entry,
  ErrorCode,
  MemoryPort,
  MemoryQuery,
  MemorySourceRef,
  QuestionPort,
  QuestionManifest,
  QuestionModelReply,
  QuestionPreview,
  QuestionAnswer,
  QuestionAnswerView,
  QuestionPassage,
} from "@through-the-days/contracts";
import type { Loaded, PersistedState } from "./context";
import {
  validMemorySource,
  memoryTitle,
  memoryUuid,
} from "./memories-validation";
import {
  resolveMemorySource,
  sourceFingerprint as hash,
} from "./source-excerpts";
import {
  QUESTION_CONTEXT,
  QUESTION_METHOD,
  validQuestionAnswer,
  validQuestionReply,
} from "./questions-validation";
export interface QuestionFixture {
  respond(
    manifest: QuestionManifest,
  ): QuestionModelReply | Promise<QuestionModelReply>;
}
interface Context {
  load(): Loaded;
  commit(loaded: Loaded): void;
  requireReady(): void;
  nowUnix(): number;
  activeEntries(state: PersistedState): Entry[];
  failure(code: ErrorCode): CommandError;
}
const clone = <T>(value: T): T => structuredClone(value);
const sameSource = (a: MemorySourceRef, b: MemorySourceRef) =>
  a.entryId === b.entryId &&
  a.entryRevision === b.entryRevision &&
  a.field === b.field &&
  a.startOffset === b.startOffset &&
  a.endOffset === b.endOffset &&
  a.fingerprint === b.fingerprint;
export function createMemoryQuestionAdapter(
  c: Context,
  memory: MemoryPort,
  fixture?: QuestionFixture,
): QuestionPort {
  let generation = 0;
  const completed = new Set<string>();
  let operation: {
    preview: QuestionPreview;
    attempted: boolean;
    output?: QuestionModelReply;
  } | null = null;
  const fail = (code: ErrorCode = "question"): never => {
    throw c.failure(code);
  };
  const loaded = () => {
    c.requireReady();
    return c.load();
  };
  const scope = (query: Pick<MemoryQuery, "from" | "to" | "slot">) =>
    hash(
      JSON.stringify(
        c
          .activeEntries(loaded().state)
          .filter(
            (e) =>
              e.includeInInsights &&
              e.date >= query.from &&
              e.date <= query.to &&
              (!query.slot || e.slot === query.slot),
          )
          .sort((a, b) => a.id.localeCompare(b.id))
          .map((e) => [e.id, e.revision]),
      ),
    );
  async function manifest(
    question: string,
    query: MemoryQuery,
    chosen: MemorySourceRef[],
  ): Promise<QuestionManifest> {
    if (
      typeof question !== "string" ||
      !question.trim() ||
      new TextEncoder().encode(question).length > 1024 ||
      /[\u0000-\u0008\u000e-\u001f\u007f-\u009f]/u.test(question) ||
      !chosen.length ||
      chosen.length > 5
    )
      fail();
    const result = await memory.lookingBack(query);
    const state = loaded().state,
      seen = new Set<string>();
    const passages = chosen.map((source, i) => {
      if (!validMemorySource(source)) fail();
      const key = source.entryId + ":" + source.field;
      if (seen.has(key)) fail();
      seen.add(key);
      const original =
        result.excerpts.find((e) => sameSource(e.source, source)) ??
        fail("conflict");
      const current = resolveMemorySource(c.activeEntries(state), source, () =>
        fail(),
      );
      if (!current || current.quote !== original.quote) fail("conflict");
      return { id: "passage-" + (i + 1), excerpt: clone(original) };
    });
    const value: QuestionManifest = {
      question,
      query: clone(query),
      retrievalMethod: result.method,
      offsets: result.offsets,
      contextVersion: QUESTION_CONTEXT,
      scopeFingerprint: scope(query),
      coverage: result.coverage,
      passages,
      fingerprint: "",
    };
    value.fingerprint = hash(JSON.stringify(value));
    return value;
  }
  async function current(preview: QuestionPreview) {
    const m = preview.manifest;
    const latest = await manifest(
      m.question,
      m.query,
      m.passages.map((p) => p.excerpt.source),
    );
    if (latest.fingerprint !== m.fingerprint) fail("conflict");
  }
  const pending = (id: string): NonNullable<typeof operation> => {
    const current = operation;
    return current?.preview.id === id ? current : fail("aiCancelled");
  };
  const repetition = (m: QuestionManifest) =>
    hash(
      JSON.stringify([
        m.question,
        m.query.from,
        m.query.to,
        m.query.slot,
        m.scopeFingerprint,
        m.passages.map((p) => p.excerpt.source),
      ]),
    );
  function view(data: Loaded, record: QuestionAnswer): QuestionAnswerView {
    if (!validQuestionAnswer(record)) fail();
    const answer = clone(record);
    let active = scope(answer) === answer.scopeFingerprint;
    let passages: QuestionPassage[] = [];
    if (active) {
      for (const source of answer.sources) {
        const excerpt = resolveMemorySource(
          c.activeEntries(data.state),
          source.source,
          () => fail(),
        );
        if (!excerpt) {
          active = false;
          break;
        }
        if (excerpt.date !== source.date || excerpt.slot !== source.slot)
          fail();
        passages.push({ id: source.id, excerpt });
      }
    }
    if (!active) {
      passages = [];
      answer.interpretations = [];
    }
    return { answer, current: active, passages };
  }
  return {
    async journalQuestionStatus() {
      return {
        enabled: !!fixture,
        ready: !!fixture,
        model: fixture ? QUESTION_METHOD.model : null,
        promptVersion: QUESTION_METHOD.promptVersion,
        schemaVersion: QUESTION_METHOD.schemaVersion,
      };
    },
    async cancelJournalQuestion() {
      generation++;
      operation = null;
    },
    async prepareJournalQuestion(model, question, query, chosen) {
      if (!fixture || model !== QUESTION_METHOD.model) fail("aiNotReady");
      generation++;
      operation = null;
      const expected = generation;
      const m = await manifest(question, query, chosen);
      if (completed.has(repetition(m))) fail("aiRepeated");
      if (generation !== expected) fail("aiCancelled");
      const preview: QuestionPreview = {
        id: crypto.randomUUID(),
        model,
        manifest: m,
        input: {
          question: m.question,
          scope: { from: m.query.from, to: m.query.to, slot: m.query.slot },
          passages: m.passages.map((p) => ({
            id: p.id,
            date: p.excerpt.date,
            slot: p.excerpt.slot,
            field: p.excerpt.label,
            quote: p.excerpt.quote,
          })),
        },
      };
      operation = { preview, attempted: false };
      return clone(preview);
    },
    async sendJournalQuestion(id) {
      const op = pending(id);
      const responder = fixture ?? fail("aiNotReady");
      if (op.attempted) fail("aiNotReady");
      op.attempted = true;
      const expected = generation;
      await current(op.preview);
      const output = await responder.respond(clone(op.preview.manifest));
      if (expected !== generation || operation !== op) fail("aiCancelled");
      if (
        !validQuestionReply(
          output,
          op.preview.manifest.passages.map((p) => p.id),
        )
      )
        fail("aiInvalidOutput");
      await current(op.preview);
      if (expected !== generation || operation !== op) fail("aiCancelled");
      op.output = clone(output);
      completed.add(repetition(op.preview.manifest));
      return { id, ...QUESTION_METHOD, output: clone(output) };
    },
    async saveQuestionAnswer(id, operationId, title, keep) {
      const op = pending(id);
      const output = op.output ?? fail("aiNotReady");
      if (
        !memoryUuid(operationId) ||
        !memoryTitle(title) ||
        output.mode !== "answer" ||
        !keep.length ||
        keep.length > 3 ||
        new Set(keep.map((k) => k.index)).size !== keep.length
      )
        fail();
      const chosen = keep.map((k) => {
        const interpretation = output.interpretations[k.index];
        if (
          !Number.isInteger(k.index) ||
          !interpretation ||
          !["unreviewed", "rejected", "hidden"].includes(k.review)
        )
          fail();
        return { interpretation: clone(interpretation), review: k.review };
      });
      const retention = {
        method: QUESTION_METHOD,
        output: {
          mode: "answer",
          interpretations: chosen.map((i) => i.interpretation),
        },
        reviews: chosen.map((i) => i.review),
      };
      const creation = hash(
        JSON.stringify([title, op.preview.manifest.fingerprint, retention]),
      );
      const data = loaded(),
        ids = (data.state.journal.questionIds ??= {}),
        answers = (data.state.journal.questionAnswers ??= []);
      if (Object.hasOwn(ids, operationId)) {
        if (ids[operationId] !== creation) fail("conflict");
        return view(
          data,
          answers.find((a) => a.id === operationId) ?? fail("notFound"),
        );
      }
      await current(op.preview);
      // Re-read after the asynchronous source check so another acknowledged write is preserved.
      const target = loaded(),
        m = op.preview.manifest,
        used = new Set(chosen.flatMap((i) => i.interpretation.passageIds));
      if (operation !== op) fail("aiCancelled");
      if (
        scope(m.query) !== m.scopeFingerprint ||
        m.passages.some(
          (p) =>
            !resolveMemorySource(
              c.activeEntries(target.state),
              p.excerpt.source,
              () => fail(),
            ),
        )
      )
        fail("conflict");
      const currentHash = target.state.journal.questionIds?.[operationId];
      if (currentHash !== undefined) {
        if (currentHash !== creation) fail("conflict");
        return view(
          target,
          target.state.journal.questionAnswers?.find(
            (a) => a.id === operationId,
          ) ?? fail("notFound"),
        );
      }
      const answer: QuestionAnswer = {
        id: operationId,
        revision: 1,
        createdAt: c.nowUnix(),
        title,
        from: m.query.from,
        to: m.query.to,
        slot: m.query.slot,
        method: { ...QUESTION_METHOD },
        contextVersion: m.contextVersion,
        offsets: m.offsets,
        scopeFingerprint: m.scopeFingerprint,
        fingerprint: m.fingerprint,
        coverage: clone(m.coverage),
        sources: m.passages
          .filter((p) => used.has(p.id))
          .map((p) => ({
            id: p.id,
            source: clone(p.excerpt.source),
            date: p.excerpt.date,
            slot: p.excerpt.slot,
          })),
        interpretations: chosen,
      };
      if (!validQuestionAnswer(answer)) fail();
      (target.state.journal.questionIds ??= {})[operationId] = creation;
      (target.state.journal.questionAnswers ??= []).push(answer);
      c.commit(target);
      return view(target, answer);
    },
    async getQuestionAnswers() {
      const data = loaded();
      return [...(data.state.journal.questionAnswers ?? [])]
        .sort((a, b) => b.createdAt - a.createdAt || a.id.localeCompare(b.id))
        .map((a) => view(data, a));
    },
    async reviewQuestionInterpretation(id, revision, index, review) {
      const data = loaded(),
        answer =
          data.state.journal.questionAnswers?.find((a) => a.id === id) ??
          fail("notFound");
      if (answer.revision !== revision || revision >= 4294967295)
        fail("conflict");
      if (
        !Number.isInteger(index) ||
        !answer.interpretations[index] ||
        !["unreviewed", "rejected", "hidden"].includes(review)
      )
        fail();
      answer.revision++;
      answer.interpretations[index].review = review;
      c.commit(data);
      return view(data, answer);
    },
    async deleteQuestionAnswer(id, revision) {
      const data = loaded(),
        answer = data.state.journal.questionAnswers?.find((a) => a.id === id);
      if (answer && answer.revision !== revision) fail("conflict");
      data.state.journal.questionAnswers =
        data.state.journal.questionAnswers?.filter((a) => a.id !== id);
      c.commit(data);
    },
  };
}
