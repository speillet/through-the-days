import type {
  CommandError,
  Entry,
  ErrorCode,
  Keyword,
  KeywordLibrary,
  KeywordPort,
  KeywordRun,
  KeywordMatch,
} from "@through-the-days/contracts";
import type { Loaded, PersistedState } from "./context";
import { emptyKeywordLibrary, newKeyword } from "../../domain/keywords";
import { emptyTagLibrary, matchesTag, resolveTag } from "../../domain/tags";
import { changePreviewTags } from "../tags-preview";
import { calculateKeywords } from "../keyword-preview/calculation";
import {
  validKeyword,
  validKeywordLibrary,
} from "../keyword-preview/validation";

interface Context {
  load(): Loaded;
  commit(loaded: Loaded): void;
  requireReady(): void;
  nowUnix(): number;
  activeEntries(state: PersistedState): Entry[];
  failure(code: ErrorCode): CommandError;
}
function publish(library: KeywordLibrary, entries: Entry[]): KeywordLibrary {
  const hidden = new Set(
    library.keywords.filter((k) => k.hidden).map((k) => k.id),
  );
  for (const run of library.runs) {
    const current = entries
      .filter(
        (e) => e.includeInInsights && e.date >= run.from && e.date <= run.to,
      )
      .map((e) => ({ entryId: e.id, revision: e.revision }))
      .sort((a, b) => a.entryId.localeCompare(b.entryId));
    const retained = [...run.sourceRevisions].sort((a, b) =>
      a.entryId.localeCompare(b.entryId),
    );
    if (
      hidden.has(run.keywordId) ||
      JSON.stringify(current) !== JSON.stringify(retained)
    )
      run.counts = null;
  }
  return library;
}
export function createMemoryKeywordAdapter(c: Context): KeywordPort {
  const read = () => {
    c.requireReady();
    const loaded = c.load();
    const library = loaded.state.journal.keywords ?? emptyKeywordLibrary();
    if (!validKeywordLibrary(library)) throw c.failure("damaged");
    return { loaded, library };
  };
  const expected = (library: KeywordLibrary, revision: number) => {
    if (revision !== library.revision || revision >= 4_294_967_295)
      throw c.failure("conflict");
  };
  const commit = (loaded: Loaded, library: KeywordLibrary) => {
    if (!validKeywordLibrary(library)) throw c.failure("document");
    const published = publish(
      structuredClone(library),
      c.activeEntries(loaded.state),
    );
    loaded.state.journal.keywords = library;
    c.commit(loaded);
    return published;
  };
  const current = (library: KeywordLibrary, id: string) => {
    const keyword = library.keywords.find(
      (item) => item.id === id && !item.hidden,
    );
    if (!keyword) throw c.failure("notFound");
    return keyword;
  };
  return {
    async getKeywordLibrary() {
      const { loaded, library } = read();
      return publish(library, c.activeEntries(loaded.state));
    },
    async saveKeyword(input, revision) {
      const { loaded, library } = read();
      expected(library, revision);
      if (!validKeyword(input)) throw c.failure("document");
      if (
        input.tagId &&
        !resolveTag(loaded.state.journal.tags ?? emptyTagLibrary(), input.tagId)
      )
        throw c.failure("notFound");
      const keyword: Keyword = structuredClone(input);
      const index = library.keywords.findIndex((k) => k.id === keyword.id);
      if (
        keyword.revision !== (library.keywords[index]?.revision ?? 0) ||
        keyword.revision === 4_294_967_295
      )
        throw c.failure("conflict");
      keyword.revision += 1;
      if (index >= 0) library.keywords[index] = keyword;
      else library.keywords.push(keyword);
      library.revision += 1;
      return commit(loaded, library);
    },
    async deleteKeyword(id, revision) {
      const { loaded, library } = read();
      expected(library, revision);
      if (!library.keywords.some((k) => k.id === id))
        throw c.failure("notFound");
      library.keywords = library.keywords.filter((k) => k.id !== id);
      library.runs = library.runs.filter((r) => r.keywordId !== id);
      loaded.state.journal.semanticRuns=loaded.state.journal.semanticRuns?.filter(run=>run.selection.keywordId!==id);
      library.revision += 1;
      return commit(loaded, library);
    },
    async analyseKeywords(request) {
      const { loaded, library } = read();
      const keyword =
        request.selection.kind === "saved"
          ? current(library, request.selection.id)
          : {
              ...newKeyword(request.selection.term),
              term: request.selection.term,
              caseSensitive: request.selection.caseSensitive,
            };
      if (!validKeyword(keyword)) throw c.failure("document");
      const method =
        request.selection.kind === "saved" ? request.selection.method : "exact";
      if (!["exact", "lexicalFamily"].includes(method))
        throw c.failure("document");
      let report;
      try {
        report = calculateKeywords(
          c.activeEntries(loaded.state),
          request,
          keyword,
          method,
        );
      } catch {
        throw c.failure("date");
      }
      if (request.selection.kind === "saved") {
        expected(library, library.revision);
        const tags = loaded.state.journal.tags ?? emptyTagLibrary();
        const tag = keyword.tagId ? resolveTag(tags, keyword.tagId) : undefined;
        const proposed = new Set<string>();
        for (const passage of report.matches) {
          if (
            tag &&
            !proposed.has(passage.entryId) &&
            !matchesTag(tags, tag.id, {
              id: passage.entryId,
              date: passage.date,
            })
          ) {
            report.suggestions.push({
              keywordId: keyword.id,
              keywordRevision: keyword.revision,
              method,
              tagId: tag.id,
              passage,
            });
            proposed.add(passage.entryId);
          }
        }
        const run: KeywordRun = {
          id: crypto.randomUUID(),
          keywordId: keyword.id,
          keywordRevision: keyword.revision,
          method,
          from: report.from,
          to: report.to,
          createdAt: c.nowUnix(),
          algorithm: report.algorithm,
          tokenization: report.tokenization,
          normalization: report.normalization,
          offsets: report.offsets,
          terms: [
            keyword.term,
            ...(method === "lexicalFamily" ? keyword.forms : []),
          ],
          sourceFingerprint: report.sourceFingerprint,
          sourceRevisions: report.sourceRevisions,
          counts: report.counts,
        };
        report.run = run;
        library.runs.push(run);
        library.revision += 1;
        commit(loaded, library);
      }
      return report;
    },
    async approveKeywordTag(suggestion, revision) {
      const { loaded, library } = read();
      const keyword = current(library, suggestion.keywordId);
      const tags = loaded.state.journal.tags ?? emptyTagLibrary();
      if (tags.revision !== revision || revision === 4_294_967_295)
        throw c.failure("conflict");
      if (keyword.revision !== suggestion.keywordRevision)
        throw c.failure("conflict");
      const tag = keyword.tagId ? resolveTag(tags, keyword.tagId) : undefined;
      if (!tag) throw c.failure("notFound");
      if (resolveTag(tags, suggestion.tagId)?.id !== tag.id)
        throw c.failure("conflict");
      const entry = c
        .activeEntries(loaded.state)
        .find((e) => e.id === suggestion.passage.entryId);
      if (!entry) throw c.failure("notFound");
      if (
        entry.revision !== suggestion.passage.entryRevision ||
        !entry.includeInInsights
      )
        throw c.failure("conflict");
      const actual = calculateKeywords(
        [entry],
        {
          from: entry.date,
          to: entry.date,
          selection: {
            kind: "saved",
            id: keyword.id,
            method: suggestion.method,
          },
        },
        keyword,
        suggestion.method,
      );
      if (
        !actual.matches.some((match) =>
          Object.keys(match).every(
            (key) =>
              match[key as keyof KeywordMatch] ===
              suggestion.passage[key as keyof KeywordMatch],
          ),
        )
      )
        throw c.failure("conflict");
      if (matchesTag(tags, tag.id, entry)) return tags;
      changePreviewTags(tags, {
        action: "assign",
        tagId: tag.id,
        target: { kind: "entry", id: entry.id },
        assigned: true,
      });
      const annotation = tags.annotations.find(
        (a) =>
          a.tagId === tag.id &&
          a.target.kind === "entry" &&
          a.target.id === entry.id,
      )!;
      annotation.origin = "lexicalRule";
      annotation.provenance = {
        keywordId: keyword.id,
        keywordRevision: keyword.revision,
        entryRevision: entry.revision,
        method: suggestion.method,
        field: suggestion.passage.field,
        startOffset: suggestion.passage.startOffset,
        endOffset: suggestion.passage.endOffset,
        explanation: `Approved from a local ${suggestion.method === "exact" ? "exact" : "approved word family"} match for ‘${keyword.term}’ in ${suggestion.passage.label}.`,
      };
      tags.revision += 1;
      loaded.state.journal.tags = tags;
      c.commit(loaded);
      return tags;
    },
  };
}
