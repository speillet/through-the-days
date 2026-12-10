import { useCallback, useEffect, useRef, useState } from "react";
import type { TagChange, TagLibrary } from "@through-the-days/contracts";
import { toCommandError, useExplorationPort } from "../../api/client";

/** Each read belongs to its request; late reads cannot replace a newer mutation or restore. */
export function useTags() {
  const api = useExplorationPort();
  const [library, setLibrary] = useState<TagLibrary | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const generation = useRef(0);
  const mounted = useRef(false);
  const pending = useRef(false);
  const reload = useCallback(async () => {
    const request = ++generation.current;
    try {
      const next = await api.getTags();
      if (mounted.current && request === generation.current) {
        setLibrary(next);
        setError(null);
      }
    } catch (reason) {
      if (mounted.current && request === generation.current) {
        setLibrary(null);
        setError(toCommandError(reason).message);
      }
    }
  }, [api]);
  useEffect(() => {
    mounted.current = true;
    void reload();
    const refresh = () => {
      void reload();
    };
    window.addEventListener("journal-changed", refresh);
    window.addEventListener("focus", refresh);
    return () => {
      mounted.current = false;
      generation.current += 1;
      window.removeEventListener("journal-changed", refresh);
      window.removeEventListener("focus", refresh);
    };
  }, [reload]);
  const change = async (mutation: TagChange): Promise<boolean> => {
    if (!library || pending.current) return false;
    pending.current = true;
    setBusy(true);
    setError(null);
    generation.current += 1;
    try {
      const next = await api.changeTags(mutation, library.revision);
      if (mounted.current) {
        generation.current += 1;
        setLibrary(next);
      }
      return true;
    } catch (reason) {
      const failure = toCommandError(reason);
      if (mounted.current)
        setError(
          failure.code === "conflict"
            ? "Tags changed elsewhere. Reload tags and review your changes before saving again."
            : failure.message,
        );
      return false;
    } finally {
      pending.current = false;
      if (mounted.current) setBusy(false);
    }
  };
  return { library, error, busy, change, reload };
}
