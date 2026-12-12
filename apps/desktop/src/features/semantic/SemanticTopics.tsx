import { useState } from "react";
import type {
  Keyword,
  KeywordMatch,
  SemanticPassage,
  SemanticSourceChoice,
} from "@through-the-days/contracts";
import { useSemanticTopics } from "./useSemanticTopics";
import { Button } from "../../components/Button";
import { Notice } from "../../components/Notice";
import { Dialog } from "../../components/Dialog";
import { TAB_STOP } from "../../components/keyboard";
import { usePreferences } from "../../state/preferences";
import { SemanticResults } from "./SemanticResults";
import "./semantic.css";
export function SemanticTopics({
  keyword,
  from,
  to,
  onOpen,
}: {
  keyword: Keyword;
  from: string;
  to: string;
  onOpen(match: KeywordMatch): void;
}) {
  const { preferences } = usePreferences();
  const [open, setOpen] = useState(false);
  const session = useSemanticTopics(keyword, from, to);
  const {
    status,
    sources,
    chosen,
    setChosen,
    runs,
    preview,
    result,
    error,
    busy,
    changed,
    identify,
    cancel,
  } = session;
  function read(p: SemanticPassage, s: SemanticSourceChoice) {
    onOpen({
      entryId: s.selection.entryId,
      entryRevision: s.selection.revision,
      date: s.date,
      slot: s.slot,
      field: s.selection.field,
      label: s.label,
      startOffset: p.startOffset,
      endOffset: p.endOffset,
      quote: p.quote,
      excerpt: p.quote,
      excerptStartOffset: p.startOffset,
      term: keyword.term,
    });
  }
  const selected = sources.filter((s) => chosen.includes(identify(s)));
  const bytes = selected.reduce((sum, s) => sum + s.bytes, 0);
  const dateCount = new Set(selected.map((s) => s.date)).size;
  const over = selected.length > 12 || bytes > 8000 || dateCount > 7;
  return (
    <section className="semantic-topics" aria-label="Semantic topics (AI)">
      <Button
        onClick={() => {
          if (open) cancel();
          setOpen(!open);
        }}
        aria-expanded={open}
      >
        Semantic topics (AI)
      </Button>
      {open ? (
        <>
          <p>
            Explore possible associations with “{keyword.term}”. AI
            interpretations can be wrong. They are separate from literal matches
            and self-reported events; accepting an association does not confirm
            an episode.
          </p>
          {changed ? (
            <Notice>
              Sources may have changed. Choose fields again before another
              preview.
            </Notice>
          ) : null}
          {error ? <Notice tone="error">{error}</Notice> : null}
          {!status?.ready ? (
            <Notice>
              {status?.enabled
                ? "Connect OpenAI and choose the tested model in Settings before requesting an analysis."
                : "Semantic sending is unavailable until its own model evaluation passes. Local exploration remains available."}
            </Notice>
          ) : null}
          <fieldset disabled={busy || !!preview}>
            <legend>Choose journal fields to preview</legend>
            <p>
              Choose up to 12 fields on 7 dates, totalling at most 8,000 UTF-8
              bytes. No text is sent while choosing.
            </p>
            {!sources.length ? (
              <p>
                No eligible fields in this period. Sources excluded from
                insights are unavailable.
              </p>
            ) : null}
            <div className="semantic-choices">
              {sources.map((s) => (
                <label key={identify(s)}>
                  <input
                    type="checkbox"
                    tabIndex={TAB_STOP}
                    checked={chosen.includes(identify(s))}
                    onChange={(e) =>
                      setChosen((old) =>
                        e.target.checked
                          ? [...old, identify(s)]
                          : old.filter((id) => id !== identify(s)),
                      )
                    }
                  />
                  <span>
                    <strong>
                      {s.date} · {s.slot} · {s.label}
                    </strong>
                    <br />
                    {s.preview}
                    <small>{s.bytes} bytes</small>
                  </span>
                </label>
              ))}
            </div>
          </fieldset>
          <p className="reading-meta">
            {selected.length}/12 fields · {dateCount}/7 dates · {bytes}/8,000
            bytes
          </p>
          {over ? (
            <Notice>
              Choose a smaller selection. Nothing will be truncated or sent
              automatically.
            </Notice>
          ) : null}
          <Button
            disabled={
              busy || !status?.ready || !selected.length || over || !!preview
            }
            onClick={session.prepare}
          >
            Preview exact AI input
          </Button>
          {busy ? <Button onClick={cancel}>Cancel analysis</Button> : null}
          {result && preview ? (
            <section aria-label="Unsaved semantic result">
              <h3>Review this interpretation</h3>
              <p>
                This reply is temporary. Save it only if you want to review its
                associations later.
              </p>
              <SemanticResults
                mode={result.output.mode}
                matches={result.output.matches}
                passages={preview.manifest.passages}
                sources={preview.manifest.sources.map((s) => s.choice)}
                onOpen={read}
              />
              <div className="reading-row">
                {result.output.mode !== "urgentHumanSupport" &&
                result.output.mode !== "pause" ? (
                  <Button disabled={busy} onClick={session.save}>
                    Save results for later review
                  </Button>
                ) : null}
                <Button onClick={cancel}>Discard result</Button>
              </div>
            </section>
          ) : null}
          <h3>Saved semantic runs</h3>
          {!runs.length ? <p>No semantic runs saved.</p> : null}
          {runs.map((run) => (
            <section key={run.run.id} aria-label="Saved semantic run">
              <p className="reading-meta">
                {run.run.selection.from} to {run.run.selection.to} ·{" "}
                {new Date(run.run.createdAt * 1000).toLocaleString("en-GB")} ·{" "}
                {run.run.method.model} · {run.run.method.promptVersion} ·{" "}
                {run.run.method.schemaVersion}
              </p>
              {run.current ? (
                <SemanticResults
                  mode={run.run.mode}
                  matches={run.run.matches.map((m) => ({
                    ...m.interpretation,
                    review: m.review,
                  }))}
                  passages={run.passages}
                  sources={run.sources}
                  counts={preferences.gentle ? null : run.counts}
                  onOpen={read}
                  onReview={(id, value) => session.review(run, id, value)}
                />
              ) : (
                <p>
                  Sources or topic changed. Passages and counts are unavailable.
                  A new analysis requires a fresh preview.
                </p>
              )}
              <Button
                size="small"
                disabled={busy}
                onClick={() => session.remove(run)}
              >
                Delete saved run
              </Button>
            </section>
          ))}
        </>
      ) : null}
      <Dialog
        open={!!preview && !result}
        title="Preview semantic topic input"
        onClose={cancel}
        description="Nothing is sent until you choose Send to OpenAI."
      >
        {preview ? (
          <>
            <p>Provider: OpenAI · Model: {preview.model}</p>
            <p>Topic: {preview.manifest.topicTerm}</p>
            <p>
              The app also sends a fixed instruction to classify the following
              original passages. It sends no other journal fields. Your key
              stays in the native app. OpenAI processes the selected text under
              its API terms; a request may cost money.
            </p>
            <a
              href="https://developers.openai.com/api/docs/guides/your-data"
              target="_blank"
              rel="noreferrer"
            >
              OpenAI API data use
            </a>
            {preview.manifest.sources.map((s) => (
              <article key={s.id}>
                <h3>
                  {s.choice.date} · {s.choice.slot} · {s.choice.label}
                </h3>
                <pre className="semantic-preview">{s.text}</pre>
              </article>
            ))}
            <p>
              Only technical request metadata is retained automatically. Saving
              the result is a separate choice.
            </p>
            <div className="reading-row">
              <Button disabled={busy} onClick={session.send} variant="primary">
                Send to OpenAI
              </Button>
              <Button onClick={cancel}>Cancel</Button>
            </div>
          </>
        ) : null}
      </Dialog>
    </section>
  );
}
