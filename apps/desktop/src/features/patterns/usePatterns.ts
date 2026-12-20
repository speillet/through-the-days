import { useCallback, useEffect, useRef, useState } from "react";
import type {
  PatternOptions,
  PatternReport,
  PatternRequest,
} from "@through-the-days/contracts";
import { toCommandError, usePatternsPort } from "../../api/client";

export function usePatterns() {
  const api = usePatternsPort();
  const [options, setOptions] = useState<PatternOptions | null>(null);
  const [report, setReport] = useState<PatternReport | null>(null);
  const [error, setError] = useState<string | null>(null),
    [optionsError, setOptionsError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false),
    [changed, setChanged] = useState(false);
  const epoch = useRef(0),
    reads = useRef(0),
    mounted = useRef(false),
    pending = useRef(false);
  const loadOptions = useCallback(async () => {
    const version = ++reads.current;
    try {
      const value = await api.patternOptions();
      if (mounted.current && version === reads.current) {
        setOptions(value);
        setOptionsError(null);
      }
    } catch (reason) {
      if (mounted.current && version === reads.current) {
        setOptions(null);
        setOptionsError(toCommandError(reason).message);
      }
    }
  }, [api]);
  const reset = useCallback(() => {
    epoch.current++;
    if (mounted.current) {
      setReport(null);
      setError(null);
    }
  }, []);
  useEffect(() => {
    mounted.current = true;
    void loadOptions();
    const invalidate = () => {
      reset();
      setOptions(null);
      setChanged(true);
      void loadOptions();
    };
    window.addEventListener("journal-changed", invalidate);
    window.addEventListener("focus", invalidate);
    return () => {
      mounted.current = false;
      epoch.current++;
      reads.current++;
      window.removeEventListener("journal-changed", invalidate);
      window.removeEventListener("focus", invalidate);
    };
  }, [loadOptions, reset]);
  async function compare(request: PatternRequest) {
    if (pending.current) return;
    pending.current = true;
    const version = ++epoch.current;
    setBusy(true);
    setError(null);
    setReport(null);
    try {
      const value = await api.personalPatterns(request);
      if (mounted.current && version === epoch.current) {
        setReport(value);
        setChanged(false);
      }
    } catch (reason) {
      if (mounted.current && version === epoch.current) {
        setError(toCommandError(reason).message);
        if (["conflict", "notFound"].includes(toCommandError(reason).code))
          void loadOptions();
      }
    } finally {
      pending.current = false;
      if (mounted.current) setBusy(false);
    }
  }
  return {
    options,
    report,
    error,
    optionsError,
    busy,
    changed,
    reset,
    compare,
    retryOptions: loadOptions,
  };
}
