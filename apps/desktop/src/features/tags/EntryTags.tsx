import { TAB_STOP } from "../../components/keyboard";
import { useId, useState } from "react";
import type { TagTarget } from "@through-the-days/contracts";
import { Button } from "../../components/Button";
import { Notice } from "../../components/Notice";
import {
  assignedTags,
  newTag,
  sortedTags,
  resolveTag,
  sameTagTarget,
} from "../../domain/tags";
import { TagManager } from "./TagManager";
import { useTags } from "./useTags";
import "./tags.css";

export function EntryTags({
  entryId,
  date,
}: {
  entryId?: string;
  date: string;
}) {
  const state = useTags();
  const { library, busy, error, change, reload } = state;
  const [scope, setScope] = useState<"entry" | "date">(
    entryId ? "entry" : "date",
  );
  const [query, setQuery] = useState("");
  const [managing, setManaging] = useState(false);
  const optionsId = useId();
  const target: TagTarget =
    scope === "entry" && entryId
      ? { kind: "entry", id: entryId }
      : { kind: "date", date };
  const tags = library ? assignedTags(library, target) : [];
  const dateTags = library ? assignedTags(library, { kind: "date", date }) : [];
  const visibleNames = [
    ...new Set([...tags, ...dateTags].map((tag) => tag.name)),
  ];
  const choices = library ? sortedTags(library, query) : [];
  const exact = choices.find((tag) =>
    [tag.name, ...tag.aliases].some(
      (name) => name.toLowerCase() === query.trim().toLowerCase(),
    ),
  );
  return (
    <details className="entry-tags">
      <summary tabIndex={TAB_STOP}>
        Tags{visibleNames.length ? ` · ${visibleNames.join(", ")}` : ""}
      </summary>
      {target.kind === "entry" && dateTags.length ? (
        <p className="reading-meta">
          Date tags: {dateTags.map((tag) => tag.name).join(", ")}
        </p>
      ) : null}
      <p className="reading-meta">
        Your journal annotations ·{" "}
        {target.kind === "entry" ? "this entry" : "this date"}
      </p>
      {error && !managing ? (
        <Notice
          tone="error"
          actions={
            <Button disabled={busy} onClick={() => void reload()}>
              Reload tags
            </Button>
          }
        >
          {error}
        </Notice>
      ) : null}
      {!library ? (
        <p role="status">{error ? "Tags are unavailable." : "Loading tags…"}</p>
      ) : (
        <>
          <div className="tag-controls">
            <label>
              Tag applies to
              <select
                tabIndex={TAB_STOP}
                disabled={busy}
                value={target.kind}
                onChange={(e) => {
                  setScope(e.target.value as "entry" | "date");
                  setQuery("");
                }}
              >
                <option value="entry" disabled={!entryId}>
                  This entry
                </option>
                <option value="date">Both slots on this date</option>
              </select>
            </label>
            <label>
              Find or create a tag
              <input
                tabIndex={TAB_STOP}
                list={optionsId}
                disabled={busy}
                maxLength={80}
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Work, reading, a project…"
              />
            </label>
            <datalist id={optionsId}>
              {choices.map((tag) => (
                <option key={tag.id} value={tag.name}>
                  {tag.favourite ? "Favourite · " : ""}
                  {tag.aliases.join(", ")}
                </option>
              ))}
            </datalist>
            <Button
              disabled={busy || !query.trim() || !exact}
              onClick={() =>
                void (async () => {
                  if (
                    exact &&
                    (await change({
                      action: "assign",
                      tagId: exact.id,
                      target,
                      assigned: true,
                    }))
                  )
                    setQuery("");
                })()
              }
            >
              Add tag
            </Button>
            <Button
              disabled={busy || !query.trim() || !!exact}
              onClick={() =>
                void (async () => {
                  if (
                    await change({
                      action: "createAndAssign",
                      tag: newTag(query.trim()),
                      target,
                    })
                  )
                    setQuery("");
                })()
              }
            >
              Create and add tag
            </Button>
          </div>
          <div className="tag-chips" aria-label="Assigned tags">
            {tags.map((tag) => (
              <Button
                key={tag.id}
                size="small"
                variant="quiet"
                disabled={busy}
                aria-label={`Remove ${tag.name} from ${target.kind === "entry" ? "this entry" : "this date"}`}
                onClick={() =>
                  void change({
                    action: "assign",
                    tagId: tag.id,
                    target,
                    assigned: false,
                  })
                }
              >
                {tag.favourite ? "★ " : ""}
                {tag.name} ×
              </Button>
            ))}
          </div>
          {choices.filter(
            (tag) =>
              tag.favourite && !tags.some((assigned) => assigned.id === tag.id),
          ).length ? (
            <div className="tag-chips" aria-label="Favourite tags">
              {choices
                .filter(
                  (tag) =>
                    tag.favourite &&
                    !tags.some((assigned) => assigned.id === tag.id),
                )
                .map((tag) => (
                  <Button
                    key={tag.id}
                    size="small"
                    variant="quiet"
                    disabled={busy}
                    onClick={() =>
                      void change({
                        action: "assign",
                        tagId: tag.id,
                        target,
                        assigned: true,
                      })
                    }
                  >
                    Add {tag.name}
                  </Button>
                ))}
            </div>
          ) : null}
          <Button
            size="small"
            variant="quiet"
            disabled={busy || !library.tags.length}
            onClick={() => setManaging(true)}
          >
            Manage tags
          </Button>
          {tags.length ? (
            <details className="tag-origins">
              <summary tabIndex={TAB_STOP}>Tag origins</summary>
              <ul>
                {library.annotations
                  .filter((a) => sameTagTarget(a.target, target))
                  .map((a, index) => (
                    <li key={`${a.tagId}:${index}`}>
                      {resolveTag(library, a.tagId)?.name}:{" "}
                      {a.origin === "manual"
                        ? "Added manually."
                        : a.provenance?.explanation}
                    </li>
                  ))}
              </ul>
            </details>
          ) : null}
          {managing ? (
            <TagManager
              {...state}
              library={library}
              close={() => setManaging(false)}
            />
          ) : null}
        </>
      )}
    </details>
  );
}
