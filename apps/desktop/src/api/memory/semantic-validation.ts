import type { JournalSnapshot } from "./context";
/** Source-free recovery validation for synthetic browser backups. */
export function validSemanticSnapshot(snapshot: JournalSnapshot): boolean {
  try {
    const ids = snapshot.semanticIds ?? [],
      runs = snapshot.semanticRuns ?? [];
    if (
      !Array.isArray(ids) ||
      !Array.isArray(runs) ||
      new Set(ids).size !== ids.length ||
      new Set(runs.map((r) => r.id)).size !== runs.length
    )
      return false;
    const uuid = (s: string) =>
      /^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/i.test(s);
    return (
      ids.every(uuid) &&
      runs.every(
        (r) =>
          uuid(r.id) &&
          ids.includes(r.id) &&
          snapshot.keywords?.keywords.some(
            (k) => k.id === r.selection.keywordId,
          ) &&
          Number.isInteger(r.revision) &&
          r.revision > 0 &&
          r.revision <= 4294967295 &&
          r.catalogueVersion === "semantic-passages-v1" &&
          /^[0-9a-f]{64}$/i.test(r.fingerprint) &&
          r.selection.fields.length > 0 &&
          r.selection.fields.length <= 12 &&
          r.selection.fields.every(
            (s) => uuid(s.entryId) && s.revision > 0 && s.field.length <= 80,
          ) &&
          r.matches.length <= 32 &&
          new Set(r.matches.map((m) => m.interpretation.passageId)).size ===
            r.matches.length &&
          Object.keys(r).every((k) =>
            [
              "id",
              "revision",
              "createdAt",
              "method",
              "selection",
              "fingerprint",
              "catalogueVersion",
              "tokenization",
              "offsets",
              "mode",
              "matches",
            ].includes(k),
          ) &&
          r.matches.every(
            (m) =>
              ["unreviewed", "accepted", "rejected"].includes(m.review) &&
              [
                "mention",
                "qualified",
                "deniedOrHypothetical",
                "uncertain",
              ].includes(m.interpretation.relation) &&
              ["supported", "tentative"].includes(
                m.interpretation.confidence,
              ) &&
              /^passage-[1-9][0-9]*$/.test(m.interpretation.passageId),
          ),
      )
    );
  } catch {
    return false;
  }
}
