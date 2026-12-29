import { emit } from '@tauri-apps/api/event';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { newThoughtRecord, newActionPlan } from '../domain/cbt';
import { ACT_TEMPLATES, newGuidedExercise } from '../domain/guided';
import { newDraft } from '../domain/entry';
import { DEFAULT_PREFERENCES } from '../domain/preferences';
import type { JournalApi } from './client';
import { createTauriApi, ENTRY_NOT_SENT, FLUSH_REQUEST_EVENT } from './tauri';

afterEach(() => {
  clearMocks();
});

function recordCalls(result: (command: string) => unknown = () => null) {
  const calls: Array<[string, unknown]> = [];
  mockIPC((command, payload) => {
    calls.push([command, payload]);
    return result(command);
  });
  return calls;
}

describe('native journal commands', () => {
  it('sends every command with the contract’s argument names', async () => {
    const calls = recordCalls();
    const api = createTauriApi();
    const entry = newDraft('2026-11-22', 'morning', 'Europe/Paris');
    const session = newThoughtRecord('2026-11-22');
    const plan = newActionPlan('2026-11-22', 'activation', 'Europe/Paris');
    const guided = newGuidedExercise(ACT_TEMPLATES[0], '2026-11-22');
    const action = { guidedId: guided.id, revision: 1, operationId: crypto.randomUUID(), step: 'A synthetic chosen action.' };
    const practice = { id: entry.id, revision: 1, target: 'Synthetic practice target.', targetOrigin: 'person' as const, exercise: 'thoughtRecord' as const, notes: '', status: 'active' as const, reviewLocalTime: '', reviewTimeZone: 'UTC', reviewAt: null, createdAt: 1, updatedAt: 1, finishedAt: null, analysis: null };
    const memoryQuery = { text: 'synthetic', from: entry.date, to: entry.date, slot: null };
    const memorySource = { entryId: entry.id, entryRevision: 1, field: 'writing', startOffset: 0, endOffset: 9, fingerprint: 'a'.repeat(64) };
    const patternRequest = {grouping:{kind:"periods" as const,first:{from:"2026-10-01",to:"2026-10-14"},second:{from:"2026-11-01",to:"2026-11-14"}},keyword:null,goal:null};
    const invocations: Array<[keyof JournalApi, () => Promise<unknown>, string, unknown]> = [
      ['topicRecallOptions',()=>api.topicRecallOptions(),'topic_recall_options',{}],
      ['recallTopic',()=>api.recallTopic({keywordId:entry.id,from:entry.date,to:entry.date,slot:null}),'recall_topic',{query:{keywordId:entry.id,from:entry.date,to:entry.date,slot:null}}],
      ['patternOptions',()=>api.patternOptions(),'personal_pattern_options',{}],
      ['personalPatterns',()=>api.personalPatterns(patternRequest),'personal_patterns',{request:patternRequest}],
      ['journalQuestionStatus', () => api.journalQuestionStatus(), 'journal_question_status', {}],
      ['prepareJournalQuestion', () => api.prepareJournalQuestion('synthetic-model','A synthetic question?',memoryQuery,[memorySource]), 'prepare_journal_question', {model:'synthetic-model',question:'A synthetic question?',query:memoryQuery,chosen:[memorySource]}],
      ['sendJournalQuestion', () => api.sendJournalQuestion('synthetic-preview'), 'send_journal_question', {id:'synthetic-preview'}],
      ['saveQuestionAnswer', () => api.saveQuestionAnswer('synthetic-preview',entry.id,'A chosen title',[{index:0,review:'unreviewed'}]), 'save_question_answer', {id:'synthetic-preview',operationId:entry.id,title:'A chosen title',keep:[{index:0,review:'unreviewed'}]}],
      ['getQuestionAnswers', () => api.getQuestionAnswers(), 'get_question_answers', {}],
      ['reviewQuestionInterpretation', () => api.reviewQuestionInterpretation(entry.id,1,0,'hidden'), 'review_question_interpretation', {id:entry.id,revision:1,index:0,review:'hidden'}],
      ['deleteQuestionAnswer', () => api.deleteQuestionAnswer(entry.id,1), 'delete_question_answer', {id:entry.id,revision:1}],
      ['cancelJournalQuestion', () => api.cancelJournalQuestion(), 'cancel_openai_request', {}],
      ['lookingBack', () => api.lookingBack(memoryQuery), 'looking_back', { query: memoryQuery }],
      ['pinMemory', () => api.pinMemory(entry.id, 'A synthetic moment', memorySource), 'pin_memory', { id: entry.id, title: 'A synthetic moment', source: memorySource }],
      ['getMemoryCards', () => api.getMemoryCards(false), 'get_memory_cards', { includeHidden: false }],
      ['updateMemoryCard', () => api.updateMemoryCard(entry.id, 1, 'Chosen title', true), 'update_memory_card', { id: entry.id, revision: 1, title: 'Chosen title', hidden: true }],
      ['deleteMemoryCard', () => api.deleteMemoryCard(entry.id, 2), 'delete_memory_card', { id: entry.id, revision: 2 }],
      [
        "semanticTopicStatus",
        () => api.semanticTopicStatus(),
        "semantic_topic_status",
        {},
      ],
      [
        "semanticTopicSources",
        () => api.semanticTopicSources(entry.date, entry.date),
        "semantic_topic_sources",
        { from: entry.date, to: entry.date },
      ],
      [
        "prepareSemanticTopics",
        () =>
          api.prepareSemanticTopics("synthetic-model", {
            keywordId: entry.id,
            keywordRevision: 1,
            from: entry.date,
            to: entry.date,
            fields: [],
          }),
        "prepare_semantic_topics",
        {
          model: "synthetic-model",
          selection: {
            keywordId: entry.id,
            keywordRevision: 1,
            from: entry.date,
            to: entry.date,
            fields: [],
          },
        },
      ],
      [
        "sendSemanticTopics",
        () => api.sendSemanticTopics("synthetic-operation"),
        "send_semantic_topics",
        { id: "synthetic-operation" },
      ],
      [
        "saveSemanticTopics",
        () => api.saveSemanticTopics("synthetic-operation", entry.id),
        "save_semantic_topics",
        { id: "synthetic-operation", operationId: entry.id },
      ],
      [
        "getSemanticRuns",
        () => api.getSemanticRuns(entry.id),
        "get_semantic_runs",
        { keywordId: entry.id },
      ],
      [
        "reviewSemanticMatch",
        () => api.reviewSemanticMatch(entry.id, 1, "passage-1", "accepted"),
        "review_semantic_match",
        {
          id: entry.id,
          revision: 1,
          passageId: "passage-1",
          review: "accepted",
        },
      ],
      [
        "deleteSemanticRun",
        () => api.deleteSemanticRun(entry.id, 1),
        "delete_semantic_run",
        { id: entry.id, revision: 1 },
      ],
      ['getGoals', () => api.getGoals(), 'get_goals', {}],
      ['goalReports', () => api.goalReports('calendar', '2026-12-11'), 'goal_reports', {surface: 'calendar', date: '2026-12-11'}],
      ['goalReports', () => api.goalReports('export'), 'goal_reports', {surface: 'export', date: null}],
      ['changeGoal', () => api.changeGoal({action: 'dismissReminder', goalId: 'synthetic-id', revision: 1}), 'change_goal', {change: {action: 'dismissReminder', goalId: 'synthetic-id', revision: 1}}],
      ['deleteGoal', () => api.deleteGoal('synthetic-id', 1), 'delete_goal', {id: 'synthetic-id', revision: 1}],
      ['getKeywordLibrary', () => api.getKeywordLibrary(), 'get_keyword_library', {}],
      ['saveKeyword', () => api.saveKeyword({ id: entry.id, revision: 0, term: 'walk', forms: [], caseSensitive: false, hidden: false, tagId: null }, 0), 'save_keyword', { keyword: { id: entry.id, revision: 0, term: 'walk', forms: [], caseSensitive: false, hidden: false, tagId: null }, revision: 0 }],
      ['deleteKeyword', () => api.deleteKeyword(entry.id, 1), 'delete_keyword', { id: entry.id, revision: 1 }],
      ['analyseKeywords', () => api.analyseKeywords({ from: entry.date, to: entry.date, selection: { kind: 'text', term: 'walk', caseSensitive: false } }), 'analyse_keywords', { request: { from: entry.date, to: entry.date, selection: { kind: 'text', term: 'walk', caseSensitive: false } } }],
      ['approveKeywordTag', () => api.approveKeywordTag({ keywordId: entry.id, keywordRevision: 1, method: 'exact', tagId: entry.id, passage: { entryId: entry.id, entryRevision: 1, date: entry.date, slot: entry.slot, field: 'writing', label: 'Writing', startOffset: 0, endOffset: 4, quote: 'walk', excerpt: 'walk', excerptStartOffset: 0, term: 'walk' } }, 1), 'approve_keyword_tag', { suggestion: { keywordId: entry.id, keywordRevision: 1, method: 'exact', tagId: entry.id, passage: { entryId: entry.id, entryRevision: 1, date: entry.date, slot: entry.slot, field: 'writing', label: 'Writing', startOffset: 0, endOffset: 4, quote: 'walk', excerpt: 'walk', excerptStartOffset: 0, term: 'walk' } }, revision: 1 }],
      ['getTags', () => api.getTags(), 'get_tags', {}],
      ['changeTags', () => api.changeTags({ action: 'merge', fromId: 'old', intoId: 'new' }, 1), 'change_tags', { change: { action: 'merge', fromId: 'old', intoId: 'new' }, revision: 1 }],
      ['guidedExercises', () => api.guidedExercises(), 'guided_exercises', {}],
      ['guidedExercise', () => api.guidedExercise(guided.id), 'guided_exercise', { id: guided.id }],
      ['saveGuidedExercise', () => api.saveGuidedExercise(guided), 'save_guided_exercise', { exercise: guided }],
      ['guidedExerciseHistory', () => api.guidedExerciseHistory(guided.id), 'guided_exercise_history', { id: guided.id }],
      ['trashGuidedExercise', () => api.trashGuidedExercise(guided.id, 1), 'trash_guided_exercise', { id: guided.id, revision: 1 }],
      ['guidedTrash', () => api.guidedTrash(), 'guided_trash', {}],
      ['restoreGuidedExercise', () => api.restoreGuidedExercise(guided.id), 'restore_guided_exercise', { id: guided.id }],
      ['deleteGuidedExercise', () => api.deleteGuidedExercise(guided.id), 'delete_guided_exercise', { id: guided.id }],
      ['createActionFromGuided', () => api.createActionFromGuided(action), 'create_action_from_guided', { request: action }],
      ['startupStatus', () => api.startupStatus(), 'startup_status', {}],
      ['retryStartup', () => api.retryStartup(), 'retry_startup', {}],
      ['today', () => api.today(), 'today', {}],
      ['getPreferences', () => api.getPreferences(), 'get_preferences', {}],
      [
        'setPreferences',
        () => api.setPreferences(DEFAULT_PREFERENCES),
        'set_preferences',
        { preferences: DEFAULT_PREFERENCES },
      ],
      ['entriesOn', () => api.entriesOn('2026-11-22'), 'entries_on', { date: '2026-11-22' }],
      ['listEntries', () => api.listEntries(), 'list_entries', {}],
      ['saveEntry', () => api.saveEntry(entry), 'save_entry', { entry }],
      ['trashEntry', () => api.trashEntry(entry.id, 3), 'trash_entry', { id: entry.id, revision: 3 }],
      ['listTrash', () => api.listTrash(), 'list_trash', {}],
      ['restoreEntry', () => api.restoreEntry(entry.id), 'restore_entry', { id: entry.id }],
      [
        'deleteEntryPermanently',
        () => api.deleteEntryPermanently(entry.id),
        'delete_entry_permanently',
        { id: entry.id },
      ],
      ['purgeExpiredTrash', () => api.purgeExpiredTrash(), 'purge_expired_trash', {}],
      ['backupStatus', () => api.backupStatus(), 'backup_status', {}],
      ['chooseBackupFolder', () => api.chooseBackupFolder(), 'choose_backup_folder', {}],
      [
        'setBackupPassphrase',
        () => api.setBackupPassphrase('synthetic passphrase', true),
        'set_backup_passphrase',
        { passphrase: 'synthetic passphrase', remember: true },
      ],
      ['forgetBackupPassphrase', () => api.forgetBackupPassphrase(), 'forget_backup_passphrase', {}],
      ['backupNow', () => api.backupNow(), 'backup_now', {}],
      ['runDailyBackup', () => api.runDailyBackup(), 'run_daily_backup', {}],
      ['listBackups', () => api.listBackups(), 'list_backups', {}],
      ['chooseRestoreFile', () => api.chooseRestoreFile(), 'choose_restore_file', {}],
      [
        'restoreBackup',
        () => api.restoreBackup({ kind: 'registered', name: 'ttd-1-a.ttd.age' }, 'synthetic passphrase'),
        'restore_backup',
        {
          source: { kind: 'registered', name: 'ttd-1-a.ttd.age' },
          passphrase: 'synthetic passphrase',
          withoutSafetyBackup: false,
        },
      ],
      [
        'restoreBackup',
        () => api.restoreBackup({ kind: 'picked' }, 'synthetic passphrase', true),
        'restore_backup',
        { source: { kind: 'picked' }, passphrase: 'synthetic passphrase', withoutSafetyBackup: true },
      ],
      [
        'migrateJournal',
        () => api.migrateJournal('synthetic passphrase', false),
        'migrate_journal',
        { passphrase: 'synthetic passphrase', remember: false },
      ],
      [
        'migrateJournal',
        () => api.migrateJournal(null, true),
        'migrate_journal',
        { passphrase: null, remember: true },
      ],
      ['eraseAppData', () => api.eraseAppData('ERASE'), 'erase_app_data', { confirmation: 'ERASE' }],
      ['cbtEvidence', () => api.cbtEvidence('2026-11-16', '2026-11-22'), 'cbt_evidence', { from: '2026-11-16', to: '2026-11-22' }],
      ['cbtSessions', () => api.cbtSessions(), 'cbt_sessions', {}],
      ['cbtSession', () => api.cbtSession(entry.id), 'cbt_session', { id: entry.id }],
      ['saveCbtSession', () => api.saveCbtSession(session), 'save_cbt_session', { session }],
      ['cbtSessionHistory', () => api.cbtSessionHistory(entry.id), 'cbt_session_history', { id: entry.id }],
      ['trashCbtSession', () => api.trashCbtSession(entry.id, 2), 'trash_cbt_session', { id: entry.id, revision: 2 }],
      ['cbtTrash', () => api.cbtTrash(), 'cbt_trash', {}],
      ['restoreCbtSession', () => api.restoreCbtSession(entry.id), 'restore_cbt_session', { id: entry.id }],
      ['deleteCbtSessionPermanently', () => api.deleteCbtSessionPermanently(entry.id), 'delete_cbt_session_permanently', { id: entry.id }],
      ['cbtActionPlans', () => api.cbtActionPlans(), 'cbt_action_plans', {}],
      ['cbtActionPlan', () => api.cbtActionPlan(entry.id), 'cbt_action_plan', { id: entry.id }],
      ['saveCbtActionPlan', () => api.saveCbtActionPlan(plan), 'save_cbt_action_plan', { plan }],
      ['cbtActionPlanHistory', () => api.cbtActionPlanHistory(entry.id), 'cbt_action_plan_history', { id: entry.id }],
      ['trashCbtActionPlan', () => api.trashCbtActionPlan(entry.id, 2), 'trash_cbt_action_plan', { id: entry.id, revision: 2 }],
      ['cbtPlanTrash', () => api.cbtPlanTrash(), 'cbt_plan_trash', {}],
      ['restoreCbtActionPlan', () => api.restoreCbtActionPlan(entry.id), 'restore_cbt_action_plan', { id: entry.id }],
      ['deleteCbtActionPlanPermanently', () => api.deleteCbtActionPlanPermanently(entry.id), 'delete_cbt_action_plan_permanently', { id: entry.id }],
      ['cbtReviewReminders', () => api.cbtReviewReminders(), 'cbt_review_reminders', {}],
      ['dismissCbtReviewReminder', () => api.dismissCbtReviewReminder(entry.id, 2), 'dismiss_cbt_review_reminder', { id: entry.id, revision: 2 }],
      ['openrouterStatus', () => api.openrouterStatus(), 'openrouter_status', {}],
      ['saveOpenrouterKey', () => api.saveOpenrouterKey('synthetic-test-key'), 'save_openrouter_key', { key: 'synthetic-test-key' }],
      ['checkOpenrouterKey', () => api.checkOpenrouterKey(), 'check_openrouter_key', {}],
      ['removeOpenrouterKey', () => api.removeOpenrouterKey(), 'remove_openrouter_key', {}],
      ['selectOpenrouterModel', () => api.selectOpenrouterModel('synthetic-tested-model'), 'select_openrouter_model', { model: 'synthetic-tested-model' }],
      ['cancelOpenrouterRequest', () => api.cancelOpenrouterRequest(), 'cancel_openrouter_request', {}],
      ['requestOpenrouterCorrections', () => api.requestOpenrouterCorrections({ surface: 'weeklyNotes', model: 'proofreader', segments: ['Synthetic notes.'] }),
        'request_openrouter_corrections', { request: { surface: 'weeklyNotes', model: 'proofreader', segments: ['Synthetic notes.'] } }],
      ['finishOpenrouterCorrections', () => api.finishOpenrouterCorrections('synthetic-review', 1), 'finish_openrouter_corrections', { requestId: 'synthetic-review', accepted: 1 }],
      ['openaiStatus', () => api.openaiStatus(), 'openai_status', {}],
      ['saveOpenaiKey', () => api.saveOpenaiKey('synthetic-test-key'), 'save_openai_key', { key: 'synthetic-test-key' }],
      ['checkOpenaiKey', () => api.checkOpenaiKey(), 'check_openai_key', {}],
      ['removeOpenaiKey', () => api.removeOpenaiKey(), 'remove_openai_key', {}],
      ['selectOpenaiModel', () => api.selectOpenaiModel('synthetic-tested-model'), 'select_openai_model', { model: 'synthetic-tested-model' }],
      ['requestCbtSuggestions', () => api.requestCbtSuggestions({ model: 'synthetic-tested-model', step: 2, text: 'Synthetic thought.' }), 'request_cbt_suggestions', { request: { model: 'synthetic-tested-model', step: 2, text: 'Synthetic thought.' } }],
      ['cancelOpenaiRequest', () => api.cancelOpenaiRequest(), 'cancel_openai_request', {}],
      ['openaiCorrectionStatus', () => api.openaiCorrectionStatus(), 'openai_correction_status', {}],
      ['selectOpenaiCorrectionModel', () => api.selectOpenaiCorrectionModel('proofreader'), 'select_openai_correction_model', { model: 'proofreader' }],
      ['requestOpenaiCorrections', () => api.requestOpenaiCorrections({ surface: 'weeklyNotes', model: 'proofreader', segments: ['Synthetic notes.'] }),
        'request_openai_corrections', { request: { surface: 'weeklyNotes', model: 'proofreader', segments: ['Synthetic notes.'] } }],
      ['finishOpenaiCorrections', () => api.finishOpenaiCorrections('synthetic-review', 1), 'finish_openai_corrections', { requestId: 'synthetic-review', accepted: 1 }],
      ['createCbtPractice', () => api.createCbtPractice({ operationId: entry.id, target: 'Synthetic', date: entry.date, exercise: 'thoughtRecord' }), 'create_cbt_practice', { request: { operationId: entry.id, target: 'Synthetic', date: entry.date, exercise: 'thoughtRecord' } }],
      ['cbtJournalSources', () => api.cbtJournalSources(entry.date,entry.date), 'cbt_journal_sources', { from:entry.date,to:entry.date }],
      ['cbtSourceManifest', () => api.cbtSourceManifest([]), 'cbt_source_manifest', { selections:[] }],
      ['cbtPractices', () => api.cbtPractices(), 'cbt_practices', {}],
      ['cbtPractice', () => api.cbtPractice(entry.id), 'cbt_practice', { id:entry.id }],
      ['saveCbtPractice', () => api.saveCbtPractice(practice), 'save_cbt_practice', { practice }],
      ['clearCbtPracticeAnalysis', () => api.clearCbtPracticeAnalysis(practice.id, 1), 'clear_cbt_practice_analysis', { id: practice.id, revision: 1 }],
      ['cbtPracticeHistory', () => api.cbtPracticeHistory(entry.id), 'cbt_practice_history', { id:entry.id }],
      ['cbtPracticeAttempts', () => api.cbtPracticeAttempts(entry.id), 'cbt_practice_attempts', { id:entry.id }],
      ['createCbtPracticeAttempt', () => api.createCbtPracticeAttempt(entry.id,1,entry.date,'thoughtRecord',entry.id), 'create_cbt_practice_attempt', { id:entry.id,revision:1,date:entry.date,exercise:'thoughtRecord',operationId:entry.id }],
      ['trashCbtPractice', () => api.trashCbtPractice(entry.id,1), 'trash_cbt_practice', { id:entry.id,revision:1 }],
      ['cbtPracticeTrash', () => api.cbtPracticeTrash(), 'cbt_practice_trash', {}],
      ['restoreCbtPractice', () => api.restoreCbtPractice(entry.id), 'restore_cbt_practice', { id:entry.id }],
      ['deleteCbtPracticePermanently', () => api.deleteCbtPracticePermanently(entry.id), 'delete_cbt_practice_permanently', { id:entry.id }],
      ['cbtAnalysisStatus', () => api.cbtAnalysisStatus(), 'cbt_analysis_status', { approach: 'cbt' }],
      ['prepareCbtJournalAnalysis', () => api.prepareCbtJournalAnalysis('synthetic-model',[]), 'prepare_cbt_journal_analysis', { model:'synthetic-model',selections:[], approach: 'cbt' }],
      ['sendCbtJournalAnalysis', () => api.sendCbtJournalAnalysis(entry.id), 'send_cbt_journal_analysis', { id:entry.id }],
      ['acceptCbtJournalAnalysis', () => api.acceptCbtJournalAnalysis({id:entry.id,candidate:0,target:'Synthetic',date:entry.date,exercise:'thoughtRecord',operationId:entry.id}), 'accept_cbt_journal_analysis', { request:{id:entry.id,candidate:0,target:'Synthetic',date:entry.date,exercise:'thoughtRecord',operationId:entry.id} }],
      ['cancelCbtJournalAnalysis', () => api.cancelCbtJournalAnalysis(), 'cancel_cbt_journal_analysis', {}],
      ['aiStatus', () => api.aiStatus(), 'ai_status', {}],
      ['saveAiKey', () => api.saveAiKey('synthetic-test-key-0001'), 'save_ai_key', { key: 'synthetic-test-key-0001' }],
      ['checkAiKey', () => api.checkAiKey(), 'check_ai_key', {}],
      ['removeAiKey', () => api.removeAiKey(), 'remove_ai_key', {}],
      ['selectAiModel', () => api.selectAiModel('claude-opus-5-5'), 'select_ai_model', { model: 'claude-opus-5-5' }],
      ['cancelAiRequest', () => api.cancelAiRequest(), 'cancel_ai_request', {}],
      [
        'requestCorrections',
        () => api.requestCorrections({ surface: 'todayWriting', model: 'claude-opus-5-5', segments: ['Synthetic.'] }),
        'request_corrections',
        { request: { surface: 'todayWriting', model: 'claude-opus-5-5', segments: ['Synthetic.'] } },
      ],
      [
        'finishCorrections',
        () => api.finishCorrections('synthetic-request', 2),
        'finish_corrections',
        { requestId: 'synthetic-request', accepted: 2 },
      ],
      ['confirmExit', () => api.confirmExit(), 'confirm_exit', {}],
      ['cancelExit', () => api.cancelExit(), 'cancel_exit', {}],
      [
        'searchEntries',
        () => api.searchEntries({ text: 'synthetic' }),
        'search_entries',
        { request: { text: 'synthetic' } },
      ],
      [
        'readingReport',
        () => api.readingReport({ from: '2026-11-01', to: '2026-11-22' }),
        'reading_report',
        { request: { from: '2026-11-01', to: '2026-11-22' } },
      ],
      ['weeklyReview', () => api.weeklyReview('2026-11-22'), 'weekly_review', { date: '2026-11-22' }],
      [
        'saveWeeklyNotes',
        () => api.saveWeeklyNotes('2026-11-16', 'Synthetic notes.', 0),
        'save_weekly_notes',
        { date: '2026-11-16', notes: 'Synthetic notes.', revision: 0 },
      ],
      [
        'generateWeeklySummary',
        () => api.generateWeeklySummary('2026-11-16'),
        'generate_weekly_summary',
        { date: '2026-11-16' },
      ],
      ['clearReadingSummaries', () => api.clearReadingSummaries(), 'clear_reading_summaries', {}],
      ['listMilestones', () => api.listMilestones(), 'list_milestones', {}],
      [
        'saveMilestone',
        () =>
          api.saveMilestone({
            id: 'synthetic',
            date: '2026-11-22',
            title: 'Synthetic moment',
            notes: '',
            revision: 0,
          }),
        'save_milestone',
        {
          milestone: {
            id: 'synthetic',
            date: '2026-11-22',
            title: 'Synthetic moment',
            notes: '',
            revision: 0,
          },
        },
      ],
      [
        'deleteMilestone',
        () => api.deleteMilestone('synthetic', 1),
        'delete_milestone',
        { id: 'synthetic', revision: 1 },
      ],
    ];
    for (const [, invoke] of invocations) await invoke();
    expect(calls).toEqual(invocations.map(([, , command, args]) => [command, args]));
    const covered = new Set(invocations.map(([method]) => method));
    const methods = Object.keys(api).filter((method) => method !== 'onFlushRequest');
    expect(methods.filter((method) => !covered.has(method as keyof JournalApi))).toEqual([]);
  });

  it('passes native command errors through and hides other failures', async () => {
    mockIPC((command) => {
      if (command === 'save_entry') throw { code: 'conflict', message: 'This entry has changed.' };
      throw 'invalid args `id` for command `restore_entry`';
    });
    const api = createTauriApi();
    await expect(api.saveEntry(newDraft('2026-11-22', 'evening', 'Europe/Paris'))).rejects.toEqual({
      code: 'conflict',
      message: 'This entry has changed.',
    });
    await expect(api.restoreEntry('x')).rejects.toEqual({
      code: 'unknown',
      message: 'Something went wrong. Please try again.',
    });
  });

  it('explains a save the journal never received, such as an entry the webview could not send', async () => {
    // Tauri answers a body it cannot parse (too deeply nested, a lone surrogate) with plain text.
    mockIPC((command) => {
      if (command === 'save_entry') throw 'Synthetic: the request body could not be parsed';
      throw new Error('Synthetic invoke failure');
    });
    const api = createTauriApi();
    await expect(api.saveEntry(newDraft('2026-11-22', 'evening', 'Europe/Paris'))).rejects.toEqual({
      code: 'document',
      message: 'The entry could not be sent to the journal. Undo your last change and try again.',
    });
    expect(ENTRY_NOT_SENT.code).toBe('document');
    // Other commands keep the generic message.
    await expect(api.listEntries()).rejects.toEqual({
      code: 'unknown',
      message: 'Something went wrong. Please try again.',
    });
  });

  it('passes the new native error codes through with their English messages', async () => {
    const errors = [
      { code: 'damaged', message: 'Part of the journal file is damaged and could not be read.' },
      { code: 'safetyBackupFailed', message: 'A safety backup of your current journal could not be made.' },
      { code: 'backupRegistry', message: 'This folder’s list of backups is damaged.' },
      { code: 'backupFolder', message: 'The backup folder is not available.' },
      { code: 'backupUnavailable', message: 'The backup is not available.' },
    ];
    let next = 0;
    mockIPC(() => {
      throw errors[next++];
    });
    const api = createTauriApi();
    for (const error of errors) {
      await expect(api.restoreBackup({ kind: 'picked' }, 'synthetic passphrase')).rejects.toEqual(error);
    }
  });

  it('listens for native quit requests until unsubscribed', async () => {
    mockIPC(() => null, { shouldMockEvents: true });
    const api = createTauriApi();
    const onRequest = vi.fn();
    const unsubscribe = api.onFlushRequest(onRequest);
    await vi.waitFor(async () => {
      await emit(FLUSH_REQUEST_EVENT);
      expect(onRequest).toHaveBeenCalled();
    });
    const count = onRequest.mock.calls.length;
    unsubscribe();
    await emit(FLUSH_REQUEST_EVENT);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(onRequest).toHaveBeenCalledTimes(count);
  });
});
