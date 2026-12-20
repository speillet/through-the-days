import type { Tag, TagLibrary, TagTarget } from "@through-the-days/contracts";

export const emptyTagLibrary = (): TagLibrary => ({
  revision: 0,
  tags: [],
  annotations: [],
});
export const newTag = (name: string): Tag => ({
  id: crypto.randomUUID(),
  name,
  kind: null,
  aliases: [],
  favourite: false,
  mergedInto: null,
});
export function resolveTag(library: TagLibrary, id: string): Tag | undefined {
  let current = id;
  for (let n = 0; n <= library.tags.length; n += 1) {
    const tag = library.tags.find((item) => item.id === current);
    if (!tag || !tag.mergedInto) return tag;
    current = tag.mergedInto;
  }
  return undefined;
}
export function sameTagTarget(a: TagTarget, b: TagTarget): boolean {
  return a.kind === "entry" && b.kind === "entry"
    ? a.id === b.id
    : a.kind === "date" && b.kind === "date" && a.date === b.date;
}
export function assignedTags(library: TagLibrary, target: TagTarget): Tag[] {
  const ids = new Set(
    library.annotations
      .filter((a) => sameTagTarget(a.target, target))
      .map((a) => resolveTag(library, a.tagId)?.id),
  );
  return library.tags.filter((tag) => !tag.mergedInto && ids.has(tag.id));
}
export function matchesTag(
  library: TagLibrary,
  tagId: string,
  entry: { id: string; date: string },
): boolean {
  const tag = resolveTag(library, tagId);
  return (
    !!tag &&
    library.annotations.some(
      (a) =>
        resolveTag(library, a.tagId)?.id === tag.id &&
        (a.target.kind === "entry"
          ? a.target.id === entry.id
          : a.target.date === entry.date),
    )
  );
}
export function sortedTags(library: TagLibrary, query = ""): Tag[] {
  const term = query.trim().toLowerCase();
  return library.tags
    .filter(
      (tag) =>
        !tag.mergedInto &&
        [tag.name, ...tag.aliases].some((name) =>
          name.toLowerCase().includes(term),
        ),
    )
    .sort(
      (a, b) =>
        Number(b.favourite) - Number(a.favourite) ||
        a.name.localeCompare(b.name),
    );
}
