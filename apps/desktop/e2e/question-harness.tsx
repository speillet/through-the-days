// E2E-only injected provider. No credential, HTTP request or production activation.
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "../src/App";
import { createMemoryApi } from "../src/api/memory";
import { restoreCachedAppearance } from "../src/state/appearance";
import "../src/styles/index.css";
if (import.meta.env.MODE !== "e2e")
  throw new Error("Synthetic question verification requires e2e mode.");
document.documentElement.dataset.questionFixtureCalls = "0";
restoreCachedAppearance();
const api = createMemoryApi({
  journalQuestions: {
    respond: (manifest) => {
      document.documentElement.dataset.questionFixtureCalls = String(
        Number(document.documentElement.dataset.questionFixtureCalls) + 1,
      );
      if (
        !manifest.question.startsWith("Synthetic question harness:") ||
        manifest.passages.some((p) => !p.excerpt.quote.startsWith("Synthetic"))
      )
        return { mode: "insufficientEvidence", interpretations: [] };
      return {
        mode: "answer",
        interpretations: [
          { kind: "recollection", passageIds: [manifest.passages[0].id] },
        ],
      };
    },
  },
});
createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App api={api} initialView="questions" />
  </StrictMode>,
);
