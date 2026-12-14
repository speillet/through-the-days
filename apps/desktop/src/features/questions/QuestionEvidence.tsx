import type {
  MemoryExcerpt,
  QuestionInterpretation,
  QuestionKind,
  QuestionPassage,
  QuestionReview,
} from "@through-the-days/contracts";
import { Button } from "../../components/Button";
import { SLOT_LABELS } from "../../domain/copy";
export const QUESTION_FRAMINGS: Record<QuestionKind, string> = {
  recollection:
    "These passages contain recorded details relevant to your question. They describe what you wrote, rather than independently verified events.",
  qualifyClaim:
    "These passages contain context that qualifies the claim in your question. Recorded counterexamples can limit an absolute conclusion without proving overall improvement.",
  uncertainConclusion:
    "The writing records an experience, but it does not establish the conclusion in the question. These passages leave room for other explanations.",
  supportedView:
    "Your view has support in these selected passages. This remains an appraisal of the writing, without independent verification of events or other people's motives.",
  respectPreference:
    "Your preference is yours to choose. The selected writing does not make that preference an error to correct.",
  correctEarlierView:
    "I would revise the earlier interpretation in light of this context. It should not be treated as settled when the selected evidence qualifies it.",
};
export function QuestionEvidence({
  passages,
  onOpen,
}: {
  passages: QuestionPassage[];
  onOpen(excerpt: MemoryExcerpt): void;
}) {
  return (
    <div className="memory-passages">
      {passages.map((p) => (
        <article key={p.id} aria-label="Answer evidence">
          <p className="reading-meta">
            {p.excerpt.date} · {SLOT_LABELS[p.excerpt.slot]} · {p.excerpt.label}
          </p>
          <p className="memory-attribution">You wrote</p>
          <blockquote>{p.excerpt.quote}</blockquote>
          <Button size="small" onClick={() => onOpen(p.excerpt)}>
            Read original source
          </Button>
        </article>
      ))}
    </div>
  );
}
export function QuestionInterpretations({
  items,
  disabled,
  onReview,
  passages,
  onOpen,
}: {
  items: { interpretation: QuestionInterpretation; review: QuestionReview }[];
  disabled: boolean;
  onReview(index: number, review: QuestionReview): void;
  passages: QuestionPassage[];
  onOpen(excerpt: MemoryExcerpt): void;
}) {
  return (
    <div className="question-interpretations">
      {items.map((item, index) =>
        item.review === "unreviewed" ? (
          <article key={index} aria-label="AI interpretation">
            <p>{QUESTION_FRAMINGS[item.interpretation.kind]}</p>
            <p className="reading-meta">
              Exploratory interpretation · selected evidence only
            </p>
            <div className="reading-actions">
              {item.interpretation.passageIds.map((id) => {
                const source = passages.find((p) => p.id === id);
                return source ? (
                  <Button
                    key={id}
                    size="small"
                    onClick={() => onOpen(source.excerpt)}
                  >
                    Evidence from {source.excerpt.date} ·{" "}
                    {SLOT_LABELS[source.excerpt.slot]} · {source.excerpt.label}
                  </Button>
                ) : null;
              })}
            </div>
            <div className="reading-actions">
              <Button
                size="small"
                disabled={disabled}
                onClick={() => onReview(index, "rejected")}
              >
                That's not how I see it
              </Button>
              <Button
                size="small"
                disabled={disabled}
                onClick={() => onReview(index, "hidden")}
              >
                Hide this interpretation
              </Button>
            </div>
          </article>
        ) : (
          <p key={index} className="reading-meta">
            {item.review === "rejected"
              ? "Interpretation rejected. It is not treated as your belief."
              : "Interpretation hidden."}
          </p>
        ),
      )}
    </div>
  );
}
