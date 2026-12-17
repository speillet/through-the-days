import type {
  CbtAnalysisStance,
  CbtApproach,
  CbtExercise,
  CbtHypothesisKind,
  CbtSourceField,
} from '../api/practice-types';
import { GUIDED_TEMPLATES } from './guided';
export const APPROACHES: Record<CbtApproach, string> = { cbt: 'CBT', act: 'ACT', both: 'CBT and ACT' };

export const SOURCE_FIELDS: Record<CbtSourceField, string> = {
  writing: 'Writing',
  intention: 'Intention',
  proudOf: 'Proud of',
  difficulty: 'Difficulty',
  nextStep: 'Next step',
  helped: 'What helped',
  learned: 'What I learned',
};
export const EXERCISES: Record<CbtExercise, string> = {
  thoughtRecord: 'Thought record',
  smallAction: 'One small action',
  problemSolving: 'Problem solving',
  ...Object.fromEntries(GUIDED_TEMPLATES.map((template) => [template.exercise, template.title])),
} as Record<CbtExercise, string>;
export const EXERCISE_REASONS: Record<CbtExercise, string> = {
  thoughtRecord:
    'Examine one specific thought, including supporting facts and exceptions, without forcing a positive alternative.',
  smallAction:
    'Choose one manageable action and later record what you observed, without assuming it will change how you feel.',
  problemSolving:
    'Separate what you can influence from what you cannot, consider options and choose a feasible step.',
  ...Object.fromEntries(GUIDED_TEMPLATES.map((template) => [template.exercise, template.purpose])),
} as Record<CbtExercise, string>;
export const HYPOTHESES: Record<CbtHypothesisKind, string> = {
  broadConclusion: 'A specific setback may be becoming a broader conclusion about yourself.',
  prediction: 'A feared possibility may be treated as a settled prediction.',
  othersView:
    "An interpretation of another person's view may go beyond the observations recorded here.",
  demandingStandard: 'A demanding standard may leave little room for ordinary limits or mistakes.',
  avoidance: 'A difficult thought and putting something off may be connected in these records.',
  actExperience:
    'A reported thought, feeling or response may be worth exploring without assuming a thinking error.',
  rumination:
    'Returning to the same uncertainty may be keeping reflection going without new information.',
};
export const ANALYSIS_STANCES: Record<CbtAnalysisStance, string> = {
  explore:
    'These are possible connections in your selected writing. You can correct them, decline them or choose an exercise.',
  insufficientEvidence:
    'These selected records do not establish a thinking cycle. You can clarify the situation or continue with a manual exercise.',
  supported:
    'Your selected account gives reasons for your view. There is no need to invent a thinking error or an objection.',
  preference:
    'A personal preference does not need to be disputed. You can choose what matters to you.',
  selfCorrection:
    'The context you supplied changes the earlier interpretation. That earlier judgment needs to be revised.',
  pause: 'You can pause here or choose a manageable action. More analysis is not required.',
};
