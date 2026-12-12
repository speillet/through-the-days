import type {
  SemanticCounts,
  SemanticModelMatch,
  SemanticMode,
  SemanticPassage,
  SemanticReview,
  SemanticSourceChoice,
} from "@through-the-days/contracts";
import { Button } from "../../components/Button";
import { TAB_STOP } from "../../components/keyboard";
import { CbtSupport } from "../cbt/Support";
const RELATIONS = {
  mention: "Topic-related statement",
  qualified: "Qualified or reduced reference",
  deniedOrHypothetical: "Denied, hypothetical or indirect reference",
  uncertain: "Possible association · uncertain",
};
export function SemanticResults({
  mode,
  matches,
  passages,
  sources,
  counts,
  onOpen,
  onReview,
}: {
  mode: SemanticMode;
  matches: (SemanticModelMatch & { review?: SemanticReview })[];
  passages: SemanticPassage[];
  sources: SemanticSourceChoice[];
  counts?: SemanticCounts | null;
  onOpen(p: SemanticPassage, s: SemanticSourceChoice): void;
  onReview?(id: string, review: SemanticReview): void;
}) {
  return (
    <>
      {mode === "insufficientEvidence" ? (
        <p>
          The selected text does not provide enough evidence for this topic.
          This does not establish that the topic is absent from your life.
        </p>
      ) : null}
      {mode === "pause" ? (
        <p>Analysis paused. You can leave this view without saving.</p>
      ) : null}
      {mode === "urgentHumanSupport" ? <CbtSupport urgent /> : null}
      {counts ? (
        <p className="reading-meta">
          {counts.proposedPassages} proposed passages ·{" "}
          {counts.acceptedAssociations} accepted associations ·{" "}
          {counts.rejectedAssociations} rejected associations ·{" "}
          {counts.matchingEntries} matching entries · {counts.matchingDates}{" "}
          matching dates. Selected context: {counts.selectedWords} words on{" "}
          {counts.recordedDates} of {counts.calendarDays} dates.{" "}
          {counts.proposedPerThousandWords === null
            ? "No word denominator."
            : `${counts.proposedPerThousandWords.toFixed(1)} proposed passages per 1,000 selected words.`}
        </p>
      ) : null}
      <div className="semantic-passages">
        {matches.map((m) => {
          const p = passages.find((p) => p.id === m.passageId);
          const s = p ? sources[Number(p.sourceId.slice(7)) - 1] : null;
          if (!p || !s) return null;
          return (
            <article key={m.passageId} aria-label="Proposed topic association">
              <p>
                <strong>{RELATIONS[m.relation]}</strong> ·{" "}
                {m.confidence === "supported"
                  ? "Textual support for this relation"
                  : "Tentative interpretation"}
              </p>
              <blockquote>{p.quote}</blockquote>
              <p className="reading-meta">
                {s.date} · {s.slot} · {s.label}
              </p>
              <div className="reading-row">
                <Button size="small" onClick={() => onOpen(p, s)}>
                  Read original source
                </Button>
                {onReview ? (
                  <label>
                    Review association
                    <select
                      tabIndex={TAB_STOP}
                      value={m.review ?? "unreviewed"}
                      onChange={(e) =>
                        onReview(m.passageId, e.target.value as SemanticReview)
                      }
                    >
                      <option value="unreviewed">Unreviewed</option>
                      <option value="accepted">Accept association</option>
                      <option value="rejected">Reject association</option>
                    </select>
                  </label>
                ) : null}
              </div>
            </article>
          );
        })}
      </div>
    </>
  );
}
