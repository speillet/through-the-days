import { useCallback, useEffect, useRef, useState } from "react";
import type {
  TopicRecallChoice,
  TopicRecallQuery,
  TopicRecallReport,
} from "@through-the-days/contracts";
import { toCommandError, useTopicRecallPort } from "../../api/client";
export function useTopicRecall() {
  const api = useTopicRecallPort();
  const [choices, setChoices] = useState<TopicRecallChoice[] | null>(null),
    [report, setReport] = useState<TopicRecallReport | null>(null);
  const [error, setError] = useState<string | null>(null),
    [choiceError, setChoiceError] = useState(false),
    [changed, setChanged] = useState(false),
    [busy, setBusy] = useState(false);
  const mounted = useRef(false),
    epoch = useRef(0),
    reads = useRef(0),
    pending = useRef(false);
  const reset = useCallback(() => {
    epoch.current++;
    if (mounted.current) {
      setReport(null);
      setError(null);
    }
  }, []);
  const load = useCallback(async () => {
    const token = ++reads.current;
    try {
      const next = await api.topicRecallOptions();
      if (mounted.current && token === reads.current) {
        setChoices(next);
        setChoiceError(false);
      }
    } catch {
      if (mounted.current && token === reads.current) {
        setChoices(null);
        setChoiceError(true);
      }
    }
  }, [api]);
  useEffect(() => {
    mounted.current = true;
    void load();
    const invalidate = () => {
      reset();
      setChoices(null);
      setChanged(true);
      void load();
    };
    window.addEventListener("journal-changed", invalidate);
    window.addEventListener("semantic-topics-changed", invalidate);
    window.addEventListener("focus", invalidate);
    return () => {
      mounted.current = false;
      epoch.current++;
      reads.current++;
      window.removeEventListener("journal-changed", invalidate);
      window.removeEventListener("semantic-topics-changed", invalidate);
      window.removeEventListener("focus", invalidate);
    };
  }, [load, reset]);
  async function search(query: TopicRecallQuery) {
    if (pending.current) return;
    pending.current = true;
    const token = ++epoch.current;
    setBusy(true);
    setError(null);
    setReport(null);
    try {
      const next = await api.recallTopic(query);
      if (mounted.current && token === epoch.current) {
        setReport(next);
        setChanged(false);
      }
    } catch (reason) {
      if (mounted.current && token === epoch.current) {
        setError(toCommandError(reason).message);
        void load();
      }
    } finally {
      pending.current = false;
      if (mounted.current) setBusy(false);
    }
  }
  return {
    choices,
    report,
    error,
    choiceError,
    changed,
    busy,
    reset,
    search,
    retry: load,
  };
}
