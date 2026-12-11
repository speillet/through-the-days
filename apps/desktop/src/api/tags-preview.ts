// Synthetic browser-preview rules. Production persists and validates tags through journal-core.
import type {
  Entry,
  TagChange,
  TagLibrary,
  TagTarget,
} from "@through-the-days/contracts";
import { emptyTagLibrary, resolveTag, sameTagTarget } from "../domain/tags";
import { isJournalDate } from "../domain/dates";

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const targetValid = (target: TagTarget) =>
  target.kind === "entry"
    ? UUID.test(target.id)
    : target.kind === "date" && isJournalDate(target.date);

export function validateTagLibrary(library: TagLibrary): boolean {
  if (
    !Number.isInteger(library.revision) ||
    library.revision < 0 ||
    library.revision > 4_294_967_295 ||
    !Array.isArray(library.tags) ||
    !Array.isArray(library.annotations)
  )
    return false;
  const ids = new Set<string>();
  const names = new Map<string, string>();
  for (const tag of library.tags) {
    if (
      !UUID.test(tag.id) ||
      ids.has(tag.id) ||
      !resolveTag(library, tag.id) ||
      ![null, "topic", "activity", "context", "strategy", "project"].includes(
        tag.kind,
      ) ||
      typeof tag.favourite !== "boolean" ||
      !Array.isArray(tag.aliases)
    )
      return false;
    ids.add(tag.id);
    for (const name of [tag.name, ...tag.aliases]) {
      if (
        typeof name !== "string" ||
        name.trim() !== name ||
        !name ||
        [...name].length > 80 ||
        /\p{Cc}/u.test(name)
      )
        return false;
      if (!tag.mergedInto) {
        const key = name.toLowerCase();
        if (names.has(key) && names.get(key) !== tag.id) return false;
        names.set(key, tag.id);
      }
    }
  }
  const annotations = new Set<string>();
  for (const a of library.annotations) {
    const key = JSON.stringify([a.tagId, a.target]);
    if (
      !((a.origin === "manual" && a.provenance === undefined) ||
        (a.origin === "lexicalRule" && a.target.kind === "entry" && a.provenance && UUID.test(a.provenance.keywordId) &&
          a.provenance.keywordRevision > 0 && a.provenance.entryRevision > 0 &&
          a.provenance.startOffset < a.provenance.endOffset && a.provenance.field &&
          a.provenance.explanation.trim() && [...a.provenance.explanation].length <= 512)) ||
      !targetValid(a.target) ||
      !resolveTag(library, a.tagId) ||
      annotations.has(key)
    )
      return false;
    annotations.add(key);
  }
  return true;
}

export function changePreviewTags(
  library: TagLibrary,
  change: TagChange,
): void {
  if (change.action === "createAndAssign") {
    if (library.tags.some((tag) => tag.id === change.tag.id))
      throw new Error("conflict");
    changePreviewTags(library, { action: "save", tag: change.tag });
    changePreviewTags(library, {
      action: "assign",
      tagId: change.tag.id,
      target: change.target,
      assigned: true,
    });
  } else if (change.action === "save") {
    const tag = structuredClone(change.tag);
    if (tag.mergedInto) throw new Error("document");
    tag.name = tag.name.trim();
    tag.aliases = tag.aliases.map((name) => name.trim()).filter(Boolean);
    const old = library.tags.find((item) => item.id === tag.id);
    if (old) {
      if (old.mergedInto) throw new Error("notFound");
      if (old.name !== tag.name && !tag.aliases.includes(old.name))
        tag.aliases.push(old.name);
      Object.assign(old, tag);
    } else library.tags.push(tag);
  } else if (change.action === "merge") {
    const from = resolveTag(library, change.fromId);
    const into = resolveTag(library, change.intoId);
    if (!from || !into) throw new Error("notFound");
    if (from.id === into.id) throw new Error("document");
    from.mergedInto = into.id;
    into.aliases.push(from.name, ...from.aliases);
    into.favourite ||= from.favourite;
  } else {
    const tag = resolveTag(library, change.tagId);
    if (!tag) throw new Error("notFound");
    const match = (a: TagLibrary["annotations"][number]) =>
      sameTagTarget(a.target, change.target) &&
      resolveTag(library, a.tagId)?.id === tag.id;
    if (!change.assigned)
      library.annotations = library.annotations.filter((a) => !match(a));
    else if (!library.annotations.some(match))
      library.annotations.push({
        tagId: tag.id,
        target: change.target,
        origin: "manual",
      });
  }
  if (!validateTagLibrary(library)) throw new Error("document");
}
export function scrubTagSources(journal: {
  tags?: TagLibrary;
  entries: { entry: Entry }[];
}): void {
  if (!journal.tags) return;
  const ids = new Set(journal.entries.map((row) => row.entry.id));
  const kept = journal.tags.annotations.filter(
    (a) => a.target.kind === "date" || ids.has(a.target.id),
  );
  if (kept.length !== journal.tags.annotations.length) {
    journal.tags.annotations = kept;
    journal.tags.revision += 1;
  }
}
export { emptyTagLibrary };

export function validateTagSnapshot(journal: {
  tags?: TagLibrary;
  entries: { entry: Entry }[];
}): boolean {
  try {
    if (!journal.tags) return true;
    if (!validateTagLibrary(journal.tags) || journal.tags.revision === 0)
      return false;
    const ids = new Set(journal.entries.map((row) => row.entry.id));
    return journal.tags.annotations.every(
      (a) => a.target.kind === "date" || ids.has(a.target.id),
    );
  } catch {
    return false;
  }
}
