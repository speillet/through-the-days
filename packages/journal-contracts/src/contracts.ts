import type { PatternsPort } from "./pattern-types";
import type { TopicRecallPort } from "./topic-recall-types";
import type { SemanticTopicPort } from "./semantic-types";
import type { MemoryPort } from "./memory-types";
import type { QuestionPort } from "./question-types";
import type { GoalPort } from "./ports/goals";
import type { KeywordPort } from "./ports/keywords";
import type { ExplorationPort } from "./ports/exploration";
// Composed compatibility facade. Features should depend on the narrowest port.
import type { AiAssistancePort } from "./ports/ai";
import type { DesktopLifecyclePort } from "./ports/desktop";
import type { JournalPort } from "./ports/journal";
import type { PreservationPort } from "./ports/preservation";
import type { ReadingPort } from "./ports/reading";
import type { PracticePort } from "./ports/practice";

export interface JournalApi
  extends
    JournalPort,
    ExplorationPort,
    KeywordPort,
    SemanticTopicPort,
    MemoryPort,
    QuestionPort,
    PatternsPort,
    TopicRecallPort,
    GoalPort,
    ReadingPort,
    PreservationPort,
    AiAssistancePort,
    DesktopLifecyclePort,
    PracticePort {}

export type { AiAssistancePort } from "./ports/ai";
export type { DesktopLifecyclePort } from "./ports/desktop";
export type { JournalPort } from "./ports/journal";
export type { PreservationPort } from "./ports/preservation";
export type { ReadingPort } from "./ports/reading";
export type { PracticePort } from "./ports/practice";

export type { ExplorationPort } from "./ports/exploration";

export type { KeywordPort } from "./ports/keywords";

export type { GoalPort } from "./ports/goals";
