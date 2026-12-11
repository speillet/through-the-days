import { isValidKeywordTerm } from "../../domain/keywords";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { Button } from "../../components/Button";
import { useNavigation } from "../../state/navigation";
export function AnalyseSelection({ children }: { children: ReactNode }) {
  const root = useRef<HTMLDivElement>(null);
  const [term, setTerm] = useState("");
  const { navigate } = useNavigation();
  useEffect(() => {
    const selected = () => {
      const selection = window.getSelection();
      if (!selection || !selection.rangeCount || !root.current?.contains(selection.getRangeAt(0).commonAncestorContainer)) return;
      const text = selection.toString().trim();
      if (isValidKeywordTerm(text)) setTerm(text);
    };
    document.addEventListener("selectionchange", selected);
    root.current?.addEventListener("mouseup", selected);
    const element = root.current;
    return () => {
      document.removeEventListener("selectionchange", selected);
      element?.removeEventListener("mouseup", selected);
    };
  }, []);
  return (
    <>
      <div ref={root}>{children}</div>
      {term ? (
        <div className="reading-row">
          <Button
            size="small"
            onClick={() => navigate("keywords", { keywordText: term })}
          >
            Analyse selected text: “{term}”
          </Button>
        </div>
      ) : null}
    </>
  );
}
