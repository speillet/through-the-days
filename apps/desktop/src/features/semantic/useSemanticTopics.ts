import { useCallback, useEffect, useRef, useState } from "react";
import type {
  Keyword,
  SemanticSourceChoice,
  SemanticRunView,
  SemanticReview,
  TopicStatus,
  TopicPreview,
  TopicResult,
} from "@through-the-days/contracts";
import {
  useAiPort,
  useSemanticTopicPort,
  toCommandError,
} from "../../api/client";
/** Owns source freshness, ephemeral replies and cancellation independently of presentation. */
export function useSemanticTopics(keyword: Keyword, from: string, to: string) {
  const api = useSemanticTopicPort();
  const ai = useAiPort();
  const [status, setStatus] = useState<TopicStatus | null>(null);
  const [sources, setSources] = useState<SemanticSourceChoice[]>([]);
  const [chosen, setChosen] = useState<string[]>([]);
  const [runs, setRuns] = useState<SemanticRunView[]>([]);
  const [preview, setPreview] = useState<TopicPreview | null>(null);
  const [result, setResult] = useState<TopicResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [changed, setChanged] = useState(false);
  const generation = useRef(0);
  const mounted = useRef(false);
  const pending = useRef(false);
  const saveId = useRef<string | null>(null);
  const identify = (s: SemanticSourceChoice) =>
    `${s.selection.entryId}:${s.selection.field}`;
  const reload = useCallback(async () => {
    const version = ++generation.current;
    try {
      const [state, choices, history] = await Promise.all([
        api.semanticTopicStatus(),
        api.semanticTopicSources(from, to),
        api.getSemanticRuns(keyword.id),
      ]);
      if (mounted.current && version === generation.current) {
        setStatus(state);
        setSources(choices);
        setRuns(history);
      }
    } catch (reason) {
      if (mounted.current && version === generation.current)
        setError(toCommandError(reason).message);
    }
  }, [api, from, to, keyword.id]);
  useEffect(() => {
    mounted.current = true;
    const invalidate = () => {
      generation.current++;
      setPreview(null);
      setResult(null);
      setChosen([]);
      setRuns([]);
      setSources([]);
      setChanged(true);
      void ai.cancelOpenaiRequest().catch(() => {});
      void reload();
    };
    void reload();
    window.addEventListener("journal-changed", invalidate);
    window.addEventListener("focus", invalidate);
    return () => {
      mounted.current = false;
      generation.current++;
      window.removeEventListener("journal-changed", invalidate);
      window.removeEventListener("focus", invalidate);
      void ai.cancelOpenaiRequest().catch(() => {});
    };
  }, [ai, reload]);
  async function work(action: () => Promise<void>) {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    setError(null);
    const version = ++generation.current;
    try {
      await action();
    } catch (reason) {
      if (mounted.current && version === generation.current) {
        const failure = toCommandError(reason);
        setError(failure.message);
        if (["conflict", "notFound", "semantic"].includes(failure.code)) {
          setPreview(null);
          setResult(null);
          setChosen([]);
          setRuns([]);
          setSources([]);
          setChanged(true);
          void ai.cancelOpenaiRequest().catch(() => {});
          void reload();
        }
      }
    } finally {
      pending.current = false;
      if (mounted.current) setBusy(false);
    }
  }
  function cancel() {
    generation.current++;
    setPreview(null);
    setResult(null);
    saveId.current = null;
    void ai.cancelOpenaiRequest().catch((reason) => {
      if (mounted.current) setError(toCommandError(reason).message);
    });
  }
  async function prepare() {
    const version = generation.current;
    const next = await api.prepareSemanticTopics(status!.model!, {
      keywordId: keyword.id,
      keywordRevision: keyword.revision,
      from,
      to,
      fields: sources
        .filter((s) => chosen.includes(identify(s)))
        .map((s) => s.selection),
    });
    if (mounted.current && version === generation.current) {
      setPreview(next);
      setResult(null);
      setChanged(false);
      saveId.current = crypto.randomUUID();
    }
  }
  async function send() {
    if (!preview) return;
    const version = generation.current;
    try {
      const next = await api.sendSemanticTopics(preview.id);
      if (mounted.current && version === generation.current) {
        setResult(next);
      }
    } catch (reason) {
      if (mounted.current && version === generation.current) {
        setPreview(null);
        setResult(null);
        saveId.current = null;
      }
      throw reason;
    }
  }
  async function save() {
    if (!result || !saveId.current) return;
    const version = generation.current;
    const next = await api.saveSemanticTopics(result.id, saveId.current);
    if (mounted.current && version === generation.current) {
      setRuns((old) => [next, ...old.filter((r) => r.run.id !== next.run.id)]);
      setResult(null);
      setPreview(null);
      saveId.current = null;
      void ai.cancelOpenaiRequest().catch(() => {});
    }
  }
  async function review(
    run: SemanticRunView,
    id: string,
    value: SemanticReview,
  ) {
    const version = generation.current;
    const next = await api.reviewSemanticMatch(
      run.run.id,
      run.run.revision,
      id,
      value,
    );
    if (mounted.current && version === generation.current)
      setRuns((old) => old.map((r) => (r.run.id === next.run.id ? next : r)));
  }
  async function remove(run: SemanticRunView) {
    const version = generation.current;
    await api.deleteSemanticRun(run.run.id, run.run.revision);
    if (mounted.current && version === generation.current)
      setRuns((old) => old.filter((r) => r.run.id !== run.run.id));
  }
  return {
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
    prepare: () => void work(prepare),
    send: () => void work(send),
    save: () => void work(save),
    review: (run: SemanticRunView, id: string, value: SemanticReview) =>
      void work(() => review(run, id, value)),
    remove: (run: SemanticRunView) => void work(() => remove(run)),
  };
}
