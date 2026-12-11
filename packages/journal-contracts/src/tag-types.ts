import type { KeywordTagProvenance } from "./keyword-types";
/** Intentional, manual journal annotations; independent of text matches and inferred events. */
export type TagKind = "topic" | "activity" | "context" | "strategy" | "project";
export interface Tag {
  id: string;
  name: string;
  kind: TagKind | null;
  aliases: string[];
  favourite: boolean;
  mergedInto: string | null;
}
export type TagTarget =
  { kind: "entry"; id: string } | { kind: "date"; date: string };
export interface TagAnnotation {
  tagId: string;
  target: TagTarget;
  origin: "manual" | "lexicalRule";
  provenance?: KeywordTagProvenance;
}
export interface TagLibrary {
  revision: number;
  tags: Tag[];
  annotations: TagAnnotation[];
}
export type TagChange =
  | { action: "save"; tag: Tag }
  | { action: "createAndAssign"; tag: Tag; target: TagTarget }
  | { action: "merge"; fromId: string; intoId: string }
  | { action: "assign"; tagId: string; target: TagTarget; assigned: boolean };
