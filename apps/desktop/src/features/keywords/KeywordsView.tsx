import { SemanticTopics } from "../semantic/SemanticTopics";
import { useCallback, useEffect, useRef, useState } from "react";
import type {
  Keyword,
  KeywordLibrary,
  KeywordMatch,
  KeywordMethod,
  KeywordReport,
  KeywordRequest,
} from "@through-the-days/contracts";
import { toCommandError, useKeywordPort } from "../../api/client";
import { Button } from "../../components/Button";
import { Notice } from "../../components/Notice";
import { Dialog } from "../../components/Dialog";
import { TAB_STOP } from "../../components/keyboard";
import {
  daysInMonth,
  isoWeekStart,
  FIRST_JOURNAL_DATE,
  LAST_JOURNAL_DATE,
  stepDays,
} from "../../domain/dates";
import { newKeyword, isValidKeywordTerm } from "../../domain/keywords";
import { useToday } from "../../state/clock";
import { usePreferences } from "../../state/preferences";
import { useTags } from "../tags/useTags";
import { TagManager } from "../tags/TagManager";
import { KeywordEditor } from "./KeywordEditor";
import { KeywordHistory, KeywordResults } from "./KeywordResults";
import "./keywords.css";

export function KeywordsView({
  initialRequest,
  initialTerm,
  onOpenSource,
}: {
  initialRequest?: KeywordRequest;
  initialTerm?: string;
  onOpenSource(match: KeywordMatch, request: KeywordRequest): void;
}) {
  const api = useKeywordPort();
  const { preferences } = usePreferences();
  const tags = useTags();
  const { today } = useToday();
  const [library, setLibrary] = useState<KeywordLibrary | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [term, setTerm] = useState(
    initialTerm ??
      (initialRequest?.selection.kind === "text"
        ? initialRequest.selection.term
        : ""),
  );
  const [selected, setSelected] = useState(
    !initialTerm && initialRequest?.selection.kind === "saved"
      ? initialRequest.selection.id
      : "",
  );
  const [method, setMethod] = useState<KeywordMethod>(
    initialRequest?.selection.kind === "saved"
      ? initialRequest.selection.method
      : "exact",
  );
  const [sensitive, setSensitive] = useState(
    initialRequest?.selection.kind === "text"
      ? initialRequest.selection.caseSensitive
      : false,
  );
  const [from, setFrom] = useState(
    initialRequest?.from ?? stepDays(today, -29) ?? FIRST_JOURNAL_DATE,
  );
  const [to, setTo] = useState(initialRequest?.to ?? today);
  const [showHidden, setShowHidden] = useState(false);
  const [editor, setEditor] = useState<Keyword | null>(null);
  const [managing, setManaging] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const [result, setResult] = useState<{
    key: string;
    report: KeywordReport;
  } | null>(null);
  const [changed, setChanged] = useState(false);
  const generation = useRef(0);
  const readGeneration = useRef(0);
  const mounted = useRef(false);
  const pending = useRef(false);
  const request: KeywordRequest = {
    from,
    to,
    selection: selected
      ? { kind: "saved", id: selected, method }
      : { kind: "text", term: term.trim(), caseSensitive: sensitive },
  };
  const key = JSON.stringify(request);
  const active = library?.keywords.find((k) => k.id === selected);
  const reload = useCallback(async () => {
    const version = ++readGeneration.current;
    try {
      const next = await api.getKeywordLibrary();
      if (mounted.current && version === readGeneration.current) {
        setLibrary(next);
        setError(null);
      }
    } catch (reason) {
      if (mounted.current && version === readGeneration.current)
        setError(toCommandError(reason).message);
    }
  }, [api]);
  useEffect(() => {
    mounted.current = true;
    void reload();
    const changedSources = () => {
      generation.current += 1;
      setResult(null);
      setChanged(true);
      void reload();
    };
    window.addEventListener("journal-changed", changedSources);
    window.addEventListener("focus", changedSources);
    return () => {
      mounted.current = false;
      generation.current += 1;
      readGeneration.current += 1;
      window.removeEventListener("journal-changed", changedSources);
      window.removeEventListener("focus", changedSources);
    };
  }, [reload]);
  async function analyse() {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    setError(null);
    setChanged(false);
    const version = ++generation.current;
    try {
      const report = await api.analyseKeywords(request);
      if (mounted.current && version === generation.current) {
        setResult({ key, report });
        await reload();
      }
    } catch (reason) {
      if (mounted.current && version === generation.current)
        setError(toCommandError(reason).message);
    } finally {
      pending.current = false;
      if (mounted.current) setBusy(false);
    }
  }
  function range(length: number) {
    setFrom(stepDays(today, 1 - length) ?? FIRST_JOURNAL_DATE);
    setTo(today);
  }
  return (
    <div className="view reading-view keywords-view">
      <header className="view-header">
        <h1 className="view-title">Keywords &amp; Tags</h1>
        <p>Explore your own words, with clear sources and counting rules.</p>
      </header>
      {error ? (
        <Notice
          tone="error"
          actions={
            <Button onClick={() => void reload()}>
              Reload keyword library
            </Button>
          }
        >
          {error}
        </Notice>
      ) : null}
      <form
        className="keyword-controls"
        onSubmit={(event) => {
          event.preventDefault();
          void analyse();
        }}
      >
        <label>
          Saved keyword
          <select
            tabIndex={TAB_STOP}
            value={selected}
            onChange={(e) => setSelected(e.target.value)}
          >
            <option value="">Enter a word or phrase</option>
            {selected &&
            !library?.keywords.some(
              (k) => k.id === selected && (!k.hidden || showHidden),
            ) ? (
              <option value={selected}>Unavailable or hidden keyword</option>
            ) : null}
            {library?.keywords
              .filter((k) => !k.hidden || showHidden)
              .map((k) => (
                <option key={k.id} value={k.id}>
                  {k.term}
                  {k.hidden ? " (hidden)" : ""}
                </option>
              ))}
          </select>
        </label>
        {!selected ? (
          <>
            <label>
              Word or phrase
              <input
                value={term}
                maxLength={160}
                onChange={(e) => setTerm(e.target.value)}
              />
            </label>
            <label className="keyword-checkbox">
              <input
                type="checkbox"
                tabIndex={TAB_STOP}
                checked={sensitive}
                onChange={(e) => setSensitive(e.target.checked)}
              />
              Match letter case
            </label>
          </>
        ) : (
          <label>
            Counting method
            <select
              tabIndex={TAB_STOP}
              value={method}
              onChange={(e) => setMethod(e.target.value as KeywordMethod)}
            >
              <option value="exact">Exact matches</option>
              <option value="lexicalFamily">Approved word family</option>
            </select>
          </label>
        )}
        <div className="reading-row">
          {[7, 30, 90].map((n) => (
            <Button key={n} size="small" onClick={() => range(n)}>
              Last {n} days
            </Button>
          ))}
          <Button
            size="small"
            onClick={() => {
              const start = isoWeekStart(today);
              setFrom(start);
              setTo(stepDays(start, 6) ?? LAST_JOURNAL_DATE);
            }}
          >
            Calendar week
          </Button>
          <Button
            size="small"
            onClick={() => {
              setFrom(`${today.slice(0, 7)}-01`);
              setTo(
                `${today.slice(0, 7)}-${daysInMonth(Number(today.slice(0, 4)), Number(today.slice(5, 7)))}`,
              );
            }}
          >
            Calendar month
          </Button>
        </div>
        <div className="reading-row">
          <label>
            From
            <input
              type="date"
              lang="en-GB"
              value={from}
              onChange={(e) => setFrom(e.target.value)}
            />
          </label>
          <label>
            To
            <input
              type="date"
              lang="en-GB"
              value={to}
              onChange={(e) => setTo(e.target.value)}
            />
          </label>
          <Button
            type="submit"
            variant="primary"
            busy={busy}
            disabled={
              selected
                ? !active || active.hidden
                : !isValidKeywordTerm(term.trim())
            }
          >
            Analyse locally
          </Button>
        </div>
      </form>
      {active && !active.hidden ? <SemanticTopics key={`${active.id}:${active.revision}:${from}:${to}`} keyword={active} from={from} to={to} onOpen={match=>onOpenSource(match,request)}/> : null}
      <div className="reading-row">
        <Button
          disabled={
            !library || busy || (!selected && !isValidKeywordTerm(term.trim()))
          }
          onClick={() =>
            setEditor(
              active ?? { ...newKeyword(term), caseSensitive: sensitive },
            )
          }
        >
          {selected ? "Edit approved terms" : "Save to keyword list"}
        </Button>
        <Button
          disabled={!tags.library?.tags.length}
          onClick={() => setManaging(true)}
        >
          Manage tags
        </Button>
        {active ? (
          <Button
            disabled={busy}
            variant="quiet"
            onClick={() => setDeleting(true)}
          >
            Remove saved keyword
          </Button>
        ) : null}
      </div>
      <label className="keyword-checkbox">
        <input
          type="checkbox"
          tabIndex={TAB_STOP}
          checked={showHidden}
          onChange={(e) => {
            setShowHidden(e.target.checked);
            if (!e.target.checked && active?.hidden) setSelected("");
          }}
        />
        Show hidden keywords for editing
      </label>
      <p className="reading-meta">
        Source: Journal. Analysis stays on this device and runs only when
        requested.
      </p>
      {changed ? (
        <Notice>
          Sources or definitions changed. Run local analysis again to see
          current passages.
        </Notice>
      ) : null}
      {result?.key === key && !active?.hidden ? (
        <KeywordResults
          key={
            result.report.run?.id ?? `${key}:${result.report.sourceFingerprint}`
          }
          report={result.report}
          showMetrics={!preferences.gentle}
          request={request}
          tags={tags.library}
          onOpenSource={onOpenSource}
        />
      ) : null}
      {library && selected ? (
        <KeywordHistory
          library={library}
          keywordId={selected}
          showMetrics={!preferences.gentle}
        />
      ) : null}
      {editor && library ? (
        <KeywordEditor
          initial={editor}
          library={library}
          tags={tags.library}
          close={() => setEditor(null)}
          saved={(keyword) => {
            setSelected(keyword.id);
            setEditor(null);
            void reload();
          }}
        />
      ) : null}
      {managing && tags.library ? (
        <TagManager
          {...tags}
          library={tags.library}
          close={() => setManaging(false)}
        />
      ) : null}
      <Dialog
        open={deleting && !!active}
        title="Remove saved keyword?"
        description="This removes the keyword and its historical run metadata. Journal writing and approved tags remain."
        onClose={() => {
          if (!busy) setDeleting(false);
        }}
        footer={
          <>
            <Button disabled={busy} onClick={() => setDeleting(false)}>
              Cancel
            </Button>
            <Button
              variant="danger"
              busy={busy}
              onClick={() =>
                void (async () => {
                  if (!library || !active || pending.current) return;
                  pending.current = true;
                  setBusy(true);
                  try {
                    const next = await api.deleteKeyword(
                      active.id,
                      library.revision,
                    );
                    setLibrary(next);
                    setSelected("");
                    setDeleting(false);
                    setResult(null);
                  } catch (reason) {
                    setError(toCommandError(reason).message);
                  } finally {
                    pending.current = false;
                    setBusy(false);
                  }
                })()
              }
            >
              Remove keyword
            </Button>
          </>
        }
      />
    </div>
  );
}
