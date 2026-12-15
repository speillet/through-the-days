import type {
  SemanticRelation,
  SemanticConfidence,
} from "@through-the-days/contracts";
export const SEMANTIC_RELATIONS: Readonly<Record<SemanticRelation, string>> = {
  mention: "Topic-related statement",
  qualified: "Qualified or reduced reference",
  deniedOrHypothetical: "Denied, hypothetical or indirect reference",
  uncertain: "Possible association · uncertain",
};
export const semanticConfidenceLabel = (value: SemanticConfidence) =>
  value === "supported"
    ? "Textual support for this relation"
    : "Tentative interpretation";
