export type GoalMode = "avoid" | "reduce" | "build";
export type GoalUnit = "completed24Hours" | "localCalendarDays";
export type GoalColour = "iris" | "sage" | "amber" | "rose" | "slate";
export type GoalSurface = "goals" | "today" | "calendar" | "book" | "export";
export interface GoalVisibility {
  goals: boolean;
  today: boolean;
  calendar: boolean;
  book: boolean;
  exports: boolean;
}
export interface GoalDefinition {
  id: string;
  title: string;
  mode: GoalMode;
  startedLocalTime: string;
  timeZone: string;
  unit: GoalUnit;
  targetAmount: number;
  targetDays: number;
  reason: string;
  colour: GoalColour;
  visibility: GoalVisibility;
  milestones: number[];
  celebrations: boolean;
  reminderLocalTime: string;
}
export type GoalEventKind =
  "lapse" | "occurrence" | "activity" | "urge" | "commitment";
export interface GoalEventInput {
  id: string;
  kind: GoalEventKind;
  localTime: string;
  amount: number;
  notes: string;
}
export interface GoalEvent {
  input: GoalEventInput;
  occurredAt: number;
  createdAt: number;
  updatedAt: number;
  voidedAt: number | null;
  requestFingerprint: string;
}
export interface GoalAudit {
  at: number;
  action: string;
  eventId: string | null;
  previousAt: number | null;
  previousAmount: number | null;
  previousVoided: boolean | null;
}
export interface Goal {
  definition: GoalDefinition;
  revision: number;
  createdAt: number;
  updatedAt: number;
  creationFingerprint: string;
  reminderDismissedAt: number | null;
  events: GoalEvent[];
  audit: GoalAudit[];
}
export type GoalChange =
  | { action: "save"; definition: GoalDefinition; revision: number }
  | {
      action: "record";
      goalId: string;
      revision: number;
      event: GoalEventInput;
      confirmedLapse: boolean;
    }
  | {
      action: "correct";
      goalId: string;
      revision: number;
      event: GoalEventInput;
      voided: boolean;
      confirmedLapse: boolean;
    }
  | { action: "dismissReminder"; goalId: string; revision: number };
export interface GoalPeriod {
  startedAt: number;
  endedAt: number | null;
  days: number;
  milestones: number[];
}
export interface GoalReport {
  id: string;
  revision: number;
  title: string;
  mode: GoalMode;
  unit: GoalUnit;
  colour: GoalColour;
  timeZone: string;
  asOf: number;
  started: boolean;
  periods: GoalPeriod[];
  currentDays: number;
  windowFrom: string;
  windowTo: string;
  reported: number;
  targetAmount: number;
  targetDays: number;
  urges: number;
  commitments: number;
  celebrations: boolean;
  reminderDue: boolean;
}
