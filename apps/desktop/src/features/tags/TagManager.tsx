import { TAB_STOP } from "../../components/keyboard";
import { useLayoutEffect, useRef, useState } from "react";
import type {
  Tag,
  TagChange,
  TagKind,
  TagLibrary,
} from "@through-the-days/contracts";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { Notice } from "../../components/Notice";
import { sortedTags } from "../../domain/tags";

type Props = {
  library: TagLibrary;
  busy: boolean;
  error: string | null;
  change(change: TagChange): Promise<boolean>;
  reload(): Promise<void>;
  close(): void;
};
export function TagManager({
  library,
  busy,
  error,
  change,
  reload,
  close,
}: Props) {
  const [draft, setDraft] = useState<Tag | null>(null);
  const [into, setInto] = useState("");
  const tagSelect = useRef<HTMLSelectElement>(null);
  const returnFocus = useRef(false);
  useLayoutEffect(() => {
    if (!busy && returnFocus.current) {
      tagSelect.current?.focus();
      returnFocus.current = false;
    }
  }, [busy, draft]);
  const tags = sortedTags(library);
  return (
    <Dialog
      open
      title="Manage tags"
      onClose={() => {
        if (!busy) close();
      }}
      description="Rename a tag or merge it into another. Existing annotations stay linked to their journal sources."
      footer={
        <Button disabled={busy} onClick={close}>
          Done
        </Button>
      }
    >
      {error ? (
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
      <div className="tag-manager">
        <label>
          Tag to edit
          <select
            tabIndex={TAB_STOP}
            ref={tagSelect}
            disabled={busy}
            value={draft?.id ?? ""}
            onChange={(e) => {
              setDraft(tags.find((tag) => tag.id === e.target.value) ?? null);
              setInto("");
            }}
          >
            <option value="">Choose a tag</option>
            {tags.map((tag) => (
              <option key={tag.id} value={tag.id}>
                {tag.name}
              </option>
            ))}
          </select>
        </label>
        {draft ? (
          <>
            <label>
              Tag name
              <input
                tabIndex={TAB_STOP}
                disabled={busy}
                maxLength={80}
                value={draft.name}
                onChange={(e) => setDraft({ ...draft, name: e.target.value })}
              />
            </label>
            <label>
              Tag type
              <select
                tabIndex={TAB_STOP}
                disabled={busy}
                value={draft.kind ?? ""}
                onChange={(e) =>
                  setDraft({
                    ...draft,
                    kind: (e.target.value || null) as TagKind | null,
                  })
                }
              >
                <option value="">No type</option>
                {(
                  [
                    "topic",
                    "activity",
                    "context",
                    "strategy",
                    "project",
                  ] as const
                ).map((kind) => (
                  <option key={kind} value={kind}>
                    {kind}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Aliases, one per line
              <textarea
                disabled={busy}
                rows={3}
                value={draft.aliases.join("\n")}
                onChange={(e) =>
                  setDraft({ ...draft, aliases: e.target.value.split("\n") })
                }
              />
            </label>
            <label className="tag-checkbox">
              <input
                tabIndex={TAB_STOP}
                type="checkbox"
                disabled={busy}
                checked={draft.favourite}
                onChange={(e) =>
                  setDraft({ ...draft, favourite: e.target.checked })
                }
              />
              Favourite
            </label>
            <Button
              disabled={busy || !draft.name.trim()}
              onClick={() =>
                void (async () => {
                  if (await change({ action: "save", tag: draft })) {
                    returnFocus.current = true;
                    setDraft(null);
                  }
                })()
              }
            >
              Save tag
            </Button>
            <hr />
            <label>
              Merge into
              <select
                tabIndex={TAB_STOP}
                disabled={busy}
                value={into}
                onChange={(e) => setInto(e.target.value)}
              >
                <option value="">Choose a surviving tag</option>
                {tags
                  .filter((tag) => tag.id !== draft.id)
                  .map((tag) => (
                    <option key={tag.id} value={tag.id}>
                      {tag.name}
                    </option>
                  ))}
              </select>
            </label>
            {into ? (
              <p>
                All annotations of “
                {library.tags.find((tag) => tag.id === draft.id)?.name}” will
                also appear under “{tags.find((tag) => tag.id === into)?.name}”.
                Original annotation identities are retained.
              </p>
            ) : null}
            <Button
              disabled={busy || !into}
              onClick={() =>
                void (async () => {
                  if (
                    await change({
                      action: "merge",
                      fromId: draft.id,
                      intoId: into,
                    })
                  ) {
                    returnFocus.current = true;
                    setDraft(null);
                    setInto("");
                  }
                })()
              }
            >
              Confirm merge
            </Button>
          </>
        ) : null}
      </div>
    </Dialog>
  );
}
