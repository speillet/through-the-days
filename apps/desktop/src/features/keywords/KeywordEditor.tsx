import { isValidKeywordTerm, normalizeKeyword } from "../../domain/keywords";
import { useState } from "react";
import type {
  Keyword,
  KeywordLibrary,
  TagLibrary,
} from "@through-the-days/contracts";
import { toCommandError, useKeywordPort } from "../../api/client";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { Notice } from "../../components/Notice";
import { TAB_STOP } from "../../components/keyboard";
import { sortedTags } from "../../domain/tags";

export function KeywordEditor({
  initial,
  library,
  tags,
  close,
  saved,
}: {
  initial: Keyword;
  library: KeywordLibrary;
  tags: TagLibrary | null;
  close(): void;
  saved(keyword: Keyword): void;
}) {
  const api = useKeywordPort();
  const [draft, setDraft] = useState(initial);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  async function save() {
    if (busy) return;
    setBusy(true);
    setError(null);
    try {
      const terms = [
        draft.term.trim(),
        ...draft.forms.map((f) => f.trim()).filter(Boolean),
      ];
      if (
        terms.some((term) => !isValidKeywordTerm(term)) ||
        terms.length > 65
      ) {
        setError(
          "Use words or phrases containing letters or numbers, up to 160 characters each and 64 related forms.",
        );
        return;
      }
      if (
        new Set(
          terms.map((term) => normalizeKeyword(term, draft.caseSensitive)),
        ).size !== terms.length
      ) {
        setError(
          "Each approved form must differ from the primary term and the other forms.",
        );
        return;
      }
      const next = await api.saveKeyword(
        {
          ...draft,
          term: draft.term.trim(),
          forms: draft.forms.map((f) => f.trim()).filter(Boolean),
        },
        library.revision,
      );
      saved(next.keywords.find((keyword) => keyword.id === draft.id)!);
    } catch (reason) {
      setError(toCommandError(reason).message);
    } finally {
      setBusy(false);
    }
  }
  return (
    <Dialog
      open
      title={initial.revision ? "Edit keyword" : "Save keyword"}
      onClose={() => {
        if (!busy) close();
      }}
      description="Only the forms you explicitly approve are included in this local word family. No AI or automatic inflections."
      footer={
        <>
          <Button disabled={busy} onClick={close}>
            Cancel
          </Button>
          <Button
            busy={busy}
            disabled={!draft.term.trim()}
            onClick={() => void save()}
          >
            Save approved terms
          </Button>
        </>
      }
    >
      {error ? <Notice tone="error">{error}</Notice> : null}
      <div className="keyword-form">
        <label>
          Primary word or phrase
          <input
            value={draft.term}
            maxLength={160}
            disabled={busy}
            onChange={(e) => setDraft({ ...draft, term: e.target.value })}
          />
        </label>
        <label>
          Approved related forms, one per line
          <textarea
            rows={4}
            disabled={busy}
            value={draft.forms.join("\n")}
            onChange={(e) =>
              setDraft({ ...draft, forms: e.target.value.split("\n") })
            }
          />
        </label>
        <label className="keyword-checkbox">
          <input
            type="checkbox"
            tabIndex={TAB_STOP}
            disabled={busy}
            checked={draft.caseSensitive}
            onChange={(e) =>
              setDraft({ ...draft, caseSensitive: e.target.checked })
            }
          />
          Match letter case
        </label>
        <label className="keyword-checkbox">
          <input
            type="checkbox"
            tabIndex={TAB_STOP}
            disabled={busy}
            checked={draft.hidden}
            onChange={(e) => setDraft({ ...draft, hidden: e.target.checked })}
          />
          Hide from exploration and comparisons
        </label>
        <label>
          Optional tag suggestion rule
          <select
            tabIndex={TAB_STOP}
            disabled={busy || !tags}
            value={draft.tagId ?? ""}
            onChange={(e) =>
              setDraft({ ...draft, tagId: e.target.value || null })
            }
          >
            <option value="">No suggestions</option>
            {tags
              ? sortedTags(tags).map((tag) => (
                  <option key={tag.id} value={tag.id}>
                    {tag.name}
                  </option>
                ))
              : null}
          </select>
        </label>
        <p className="reading-meta">
          A matching passage may propose this tag. It is added only when you
          approve it. A match does not establish that an event happened.
        </p>
      </div>
    </Dialog>
  );
}
