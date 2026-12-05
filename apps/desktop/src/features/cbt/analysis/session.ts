// Analysis lifecycle independent of React, browser events, navigation and native transport.
import type {
  CbtAnalysisPreview,
  CbtAnalysisResult,
  CbtAnalysisStatus,
  CbtApproach,
  CbtExercise,
  CbtJournalSource,
  CbtPracticeApi,
  CbtPracticeCreated,
  CbtSourceSelection,
} from '../../../api/practice-types';
import { toCommandError } from '../../../api/errors';
import { addDays } from '../../../domain/dates';
import { EXERCISES } from '../../../domain/practice';

export type JournalAnalysisApi = Pick<
  CbtPracticeApi,
  | 'cbtJournalSources'
  | 'cbtSourceManifest'
  | 'cbtAnalysisStatus'
  | 'prepareCbtJournalAnalysis'
  | 'sendCbtJournalAnalysis'
  | 'acceptCbtJournalAnalysis'
  | 'cancelCbtJournalAnalysis'
  | 'createCbtPractice'
>;

type Choice = { target: string; exercise: CbtExercise; attemptDate: string };
interface AnalysisState extends Choice {
  approach: CbtApproach;
  from: string;
  to: string;
  sources: CbtJournalSource[];
  selected: CbtSourceSelection[];
  status: CbtAnalysisStatus | null;
  preview: CbtAnalysisPreview | null;
  result: CbtAnalysisResult | null;
  chosen: number | null;
  targetEdited: boolean;
  citation: number | null;
  selectionNotice: string | null;
  error: string | null;
  busy: boolean;
  loading: boolean;
  checking: boolean;
  sourcesHidden: boolean;
}
export type AnalysisSnapshot = Readonly<
  AnalysisState & {
    fieldCount: number;
    characters: number;
    same: boolean;
  }
>;

export const sourceKey = (source: CbtSourceSelection) => `${source.entryId}:${source.field}`;

export class JournalAnalysisSession {
  private state: AnalysisState;
  private snapshot: AnalysisSnapshot;
  private readonly listeners = new Set<() => void>();
  private readonly completed = new Set<string>();
  private active = false;
  private first = true;
  private serial = 0;
  private sourceCheck = 0;
  private accepting = false;
  private operation = crypto.randomUUID();

  constructor(
    private readonly api: JournalAnalysisApi,
    date: string,
    private entryId?: string,
  ) {
    this.state = {
      approach: 'cbt',
      from: addDays(date, -6) < '0001-01-01' ? '0001-01-01' : addDays(date, -6),
      to: date,
      sources: [],
      selected: [],
      status: null,
      preview: null,
      result: null,
      chosen: null,
      target: '',
      exercise: 'thoughtRecord',
      attemptDate: date,
      targetEdited: false,
      citation: null,
      selectionNotice: null,
      error: null,
      busy: false,
      loading: true,
      checking: false,
      sourcesHidden: false,
    };
    this.snapshot = this.derive();
  }

  readonly current = (): AnalysisSnapshot => this.snapshot;
  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  async start(context?: { entryId?: string }): Promise<void> {
    if (context) this.entryId = context.entryId;
    this.active = true;
    await this.load();
  }

  dispose(): void {
    this.active = false;
    this.serial++;
    this.sourceCheck++;
    this.cancel();
  }

  private currentRequest(token: number): boolean {
    return this.active && token === this.serial;
  }

  private selectionKey(): string {
    return JSON.stringify([
      this.state.approach,
      this.state.selected.map((source) => `${sourceKey(source)}:${source.revision}`).sort(),
    ]);
  }

  private derive(): AnalysisSnapshot {
    const { sources, selected } = this.state;
    return {
      ...this.state,
      fieldCount: selected.length,
      characters: sources
        .filter((source) => selected.some((item) => sourceKey(item) === sourceKey(source)))
        .reduce((sum, source) => sum + Array.from(source.text).length, 0),
      same: this.completed.has(this.selectionKey()),
    };
  }

  private publish(change: Partial<AnalysisState>): void {
    this.state = { ...this.state, ...change };
    this.snapshot = this.derive();
    this.listeners.forEach((listener) => listener());
  }

  private cancel(): void {
    void this.api.cancelCbtJournalAnalysis().catch(() => {});
  }

  private status(approach: CbtApproach): Promise<CbtAnalysisStatus> {
    return approach === 'cbt' ? this.api.cbtAnalysisStatus() : this.api.cbtAnalysisStatus(approach);
  }

  private async load(): Promise<void> {
    const token = ++this.serial;
    const { from, to, approach } = this.state;
    this.publish({
      loading: true,
      busy: false,
      checking: false,
      sourcesHidden: false,
      sources: [],
      preview: null,
      result: null,
      chosen: null,
      selected: [],
      error: null,
      citation: null,
    });
    try {
      const [sources, status] = await Promise.all([
        this.api.cbtJournalSources(from, to),
        this.status(approach),
      ]);
      if (!this.currentRequest(token)) return;
      const writing =
        this.first && this.entryId
          ? sources.find((source) => source.entryId === this.entryId && source.field === 'writing')
          : undefined;
      this.first = false;
      this.publish({
        sources,
        status,
        selected: writing
          ? [{ entryId: writing.entryId, revision: writing.revision, field: writing.field }]
          : [],
      });
    } catch (caught) {
      if (this.currentRequest(token)) this.publish({ error: toCommandError(caught).message });
    } finally {
      if (this.currentRequest(token)) this.publish({ loading: false });
    }
  }

  async changeRange(change: Partial<Pick<AnalysisState, 'from' | 'to'>>): Promise<void> {
    this.publish(change);
    this.cancel();
    await this.load();
  }

  async refresh(reason: 'focus' | 'journalChanged'): Promise<void> {
    if (!this.active || this.accepting) return;
    const check = ++this.sourceCheck,
      epoch = this.serial;
    const current = this.state.preview;
    const valid = () => check === this.sourceCheck && this.currentRequest(epoch);
    if (!current) {
      const { from, to, approach } = this.state;
      try {
        const [sources, status] = await Promise.all([
          this.api.cbtJournalSources(from, to),
          this.status(approach),
        ]);
        if (!valid()) return;
        const selected = this.state.selected.filter((selection) =>
          sources.some(
            (source) => sourceKey(source) === sourceKey(selection) && source.revision === selection.revision,
          ),
        );
        this.publish({
          sources,
          status,
          selected,
          ...(selected.length !== this.state.selected.length
            ? {
                selectionNotice:
                  'Some selected inputs changed or are no longer available. Review the remaining selection before previewing.',
              }
            : {}),
        });
      } catch (caught) {
        if (valid()) this.publish({ selected: [], error: toCommandError(caught).message });
      }
      return;
    }
    this.publish({ checking: true, ...(reason === 'journalChanged' ? { sourcesHidden: true } : {}) });
    try {
      const [manifest, status] = await Promise.all([
        this.api.cbtSourceManifest(
          current.manifest.sources.map(({ entryId, revision, field }) => ({ entryId, revision, field })),
        ),
        this.status(this.state.approach),
      ]);
      if (!valid()) return;
      if (
        manifest.fingerprint !== current.manifest.fingerprint ||
        !status.ready ||
        status.model !== current.model ||
        (status.approach ?? 'cbt') !== (current.approach ?? 'cbt')
      ) {
        this.cancel();
        await this.load();
      } else this.publish({ checking: false, sourcesHidden: false });
    } catch {
      if (valid()) {
        this.cancel();
        await this.load();
      }
    }
  }

  async changeApproach(approach: CbtApproach): Promise<void> {
    if (approach === this.state.approach) return;
    if (this.state.targetEdited) {
      this.publish({
        error:
          'Save this practice path or discard the analysis before changing the requested approach. Your edited target and choices are still here.',
      });
      return;
    }
    const token = ++this.serial;
    this.sourceCheck++;
    this.operation = crypto.randomUUID();
    this.publish({
      approach,
      checking: false,
      sourcesHidden: false,
      preview: null,
      result: null,
      chosen: null,
      citation: null,
      error: null,
      status: null,
      exercise: approach === 'act' ? 'actDefusion' : 'thoughtRecord',
    });
    this.cancel();
    try {
      const status = await this.status(approach);
      if (this.currentRequest(token)) this.publish({ status });
    } catch (caught) {
      if (this.currentRequest(token)) this.publish({ error: toCommandError(caught).message });
    }
  }

  select(source: CbtSourceSelection, checked: boolean): void {
    this.serial++;
    const selected = checked
      ? [...this.state.selected, { entryId: source.entryId, revision: source.revision, field: source.field }]
      : this.state.selected.filter((item) => sourceKey(item) !== sourceKey(source));
    this.publish({
      checking: false,
      sourcesHidden: false,
      preview: null,
      result: null,
      chosen: null,
      error: null,
      selected,
    });
    this.cancel();
  }

  async prepare(): Promise<void> {
    const { status, approach, selected, busy, loading } = this.state;
    if (
      !this.active ||
      !status?.ready ||
      !status.model ||
      busy ||
      loading ||
      !selected.length ||
      this.snapshot.same
    )
      return;
    const token = ++this.serial,
      selectedKey = this.selectionKey();
    this.publish({ busy: true, error: null });
    try {
      const preview =
        approach === 'cbt'
          ? await this.api.prepareCbtJournalAnalysis(status.model, selected)
          : await this.api.prepareCbtJournalAnalysis(status.model, selected, approach);
      if ((preview.approach ?? 'cbt') !== this.state.approach)
        throw {
          code: 'aiInvalidOutput',
          message: 'The requested approach changed. Review the selection and preview again.',
        };
      if (this.currentRequest(token)) this.publish({ preview });
      else this.cancel();
    } catch (caught) {
      if (this.currentRequest(token)) {
        const error = toCommandError(caught);
        if (error.code === 'aiRepeated') this.completed.add(selectedKey);
        else this.publish({ error: error.message });
      }
    } finally {
      if (this.currentRequest(token)) this.publish({ busy: false });
    }
  }

  async send(): Promise<void> {
    const { preview, approach, busy, checking } = this.state;
    if (!this.active || !preview || busy || checking) return;
    const token = ++this.serial,
      selectedKey = this.selectionKey();
    this.publish({ busy: true, error: null });
    try {
      const result = await this.api.sendCbtJournalAnalysis(preview.id);
      if (
        (result.approach ?? 'cbt') !== approach ||
        result.hypotheses.some(
          (hypothesis) =>
            hypothesis.exercises.length > 2 ||
            hypothesis.exercises.some(
              (id) =>
                !Object.hasOwn(EXERCISES, id) ||
                (approach !== 'both' && (id.startsWith('act') ? 'act' : 'cbt') !== approach),
            ),
        )
      )
        throw {
          code: 'aiInvalidOutput',
          message: 'The analysis did not match the requested approach. Your journal has not changed.',
        };
      if (this.currentRequest(token)) {
        this.completed.add(selectedKey);
        this.publish({ result });
      }
    } catch (caught) {
      if (this.currentRequest(token)) {
        const error = toCommandError(caught);
        if (error.code === 'aiRepeated') this.completed.add(selectedKey);
        this.publish({ preview: null, ...(error.code !== 'aiRepeated' ? { error: error.message } : {}) });
      }
    } finally {
      if (this.currentRequest(token)) this.publish({ busy: false });
    }
  }

  choose(index: number): void {
    const hypothesis = this.state.result?.hypotheses[index];
    if (!hypothesis) return;
    if (this.state.targetEdited) {
      this.publish({
        error:
          'Save this practice path or discard the analysis before choosing another target. Your edited target is still here.',
      });
      return;
    }
    this.operation = crypto.randomUUID();
    this.publish({
      chosen: index,
      target: hypothesis.cycle.thought?.quote ?? hypothesis.evidence[0]?.quote ?? '',
      exercise: hypothesis.exercises[0],
    });
  }

  editChoice(change: Partial<Choice>): void {
    this.operation = crypto.randomUUID();
    this.publish({ ...change, ...('target' in change ? { targetEdited: true } : {}) });
  }

  async save(): Promise<CbtPracticeCreated | null> {
    const { busy, checking, target, result, chosen, attemptDate, exercise } = this.state;
    if (
      !this.active ||
      busy ||
      checking ||
      !target.trim() ||
      (result ? chosen === null : !this.state.targetEdited)
    )
      return null;
    const token = this.serial;
    this.accepting = result !== null;
    this.publish({ busy: true, error: null });
    try {
      const created = result
        ? await this.api.acceptCbtJournalAnalysis({
            id: result.id,
            candidate: chosen!,
            target,
            date: attemptDate,
            exercise,
            operationId: this.operation,
          })
        : await this.api.createCbtPractice({
            target,
            date: attemptDate,
            exercise,
            operationId: this.operation,
          });
      if (!this.currentRequest(token)) return null;
      this.publish({ targetEdited: false });
      return created;
    } catch (caught) {
      if (this.currentRequest(token)) this.publish({ error: toCommandError(caught).message });
      return null;
    } finally {
      this.accepting = false;
      if (this.currentRequest(token)) this.publish({ busy: false });
    }
  }

  discard(): void {
    this.serial++;
    this.publish({
      targetEdited: false,
      citation: null,
      checking: false,
      sourcesHidden: false,
      preview: null,
      result: null,
      chosen: null,
      busy: false,
      error: null,
    });
    this.cancel();
  }

  cite(index: number | null): void {
    if (index === null || this.state.preview?.manifest.sources[index]) this.publish({ citation: index });
  }

  readonly explainLeaving = (): void => {
    this.publish({
      error:
        'Save this practice path or discard the analysis before leaving. Your edited target is still here.',
    });
  };
}
