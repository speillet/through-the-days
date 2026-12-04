import { useEffect, useRef, useState } from 'react';
import { toCommandError, useApi } from '../../api/client';
import type {
  CbtAnalysisPreview,
  CbtAnalysisResult,
  CbtAnalysisStatus,
  CbtApproach,
  CbtPracticeApi,
  CbtExercise,
  CbtJournalSource,
  CbtPracticeCreated,
  CbtSourceSelection,
} from '../../api/practice-types';
import { Button } from '../../components/Button';
import { TAB_STOP } from '../../components/keyboard';
import { Dialog } from '../../components/Dialog';
import { Notice } from '../../components/Notice';
import { TextArea, TextField } from '../../components/TextField';
import { addDays } from '../../domain/dates';
import {
  ANALYSIS_STANCES,
  APPROACHES,
  EXERCISES,
  EXERCISE_REASONS,
  SOURCE_FIELDS,
} from '../../domain/practice';
import { useCreationGuard } from './creationGuard';
import { usePreferences } from '../../state/preferences';
import { HypothesisEvidence } from './HypothesisEvidence';
import { CbtSupport } from './Support';

const statusFor = (api: CbtPracticeApi, approach: CbtApproach) =>
  approach === 'cbt' ? api.cbtAnalysisStatus() : api.cbtAnalysisStatus(approach);

const key = (source: CbtSourceSelection) => `${source.entryId}:${source.field}`;
export function JournalAnalysis({
  date,
  entryId,
  onCreated,
  onManual,
}: {
  date: string;
  entryId?: string;
  onCreated(created: CbtPracticeCreated): void;
  onManual(approach?: CbtApproach): void;
}) {
  const api = useApi(),
    { visibility } = usePreferences();
  const [approach, setApproach] = useState<CbtApproach>('cbt');
  const latestApproach = useRef(approach);
  latestApproach.current = approach;
  const [from, setFrom] = useState(() =>
      addDays(date, -6) < '0001-01-01' ? '0001-01-01' : addDays(date, -6),
    ),
    [to, setTo] = useState(date);
  const [sources, setSources] = useState<CbtJournalSource[]>([]),
    [selected, setSelected] = useState<CbtSourceSelection[]>([]),
    [status, setStatus] = useState<CbtAnalysisStatus | null>(null);
  const [preview, setPreview] = useState<CbtAnalysisPreview | null>(null),
    [result, setResult] = useState<CbtAnalysisResult | null>(null),
    [chosen, setChosen] = useState<number | null>(null);
  const [target, setTarget] = useState(''),
    [exercise, setExercise] = useState<CbtExercise>('thoughtRecord');
  const [attemptDate, setAttemptDate] = useState(date);
  const [targetEdited, setTargetEdited] = useState(false),
    [citation, setCitation] = useState<number | null>(null),
    [selectionNotice, setSelectionNotice] = useState<string | null>(null);
  const latestSelected = useRef(selected);
  latestSelected.current = selected;
  const range = useRef({ from, to });
  range.current = { from, to };
  const [checking, setChecking] = useState(false);
  const activePreview = useRef<CbtAnalysisPreview | null>(null),
    sourceCheck = useRef(0);
  activePreview.current = preview;
  const [error, setError] = useState<string | null>(null),
    [busy, setBusy] = useState(false),
    [loading, setLoading] = useState(true),
    [refresh, setRefresh] = useState(0);
  const first = useRef(true),
    serial = useRef(0),
    accepting = useRef(false),
    operation = useRef(crypto.randomUUID()),
    completed = useRef(new Set<string>());
  const creation = useCreationGuard(targetEdited, () =>
    setError(
      'Save this practice path or discard the analysis before leaving. Your edited target is still here.',
    ),
  );
  const heading = useRef<HTMLHeadingElement>(null),
    previewButton = useRef<HTMLButtonElement>(null);
  const selectedKey = JSON.stringify(
    [approach, selected.map((source) => `${key(source)}:${source.revision}`).sort()],
  );
  useEffect(() => {
    const token = ++serial.current;
    setLoading(true);
    setChecking(false);
    setSources([]);
    setPreview(null);
    setResult(null);
    setChosen(null);
    setSelected([]);
    setError(null);
    setCitation(null);
    void Promise.all([api.cbtJournalSources(from, to), statusFor(api, latestApproach.current)])
      .then(([records, current]) => {
        if (token !== serial.current) return;
        setSources(records);
        setStatus(current);
        if (first.current && entryId) {
          const writing = records.find(
            (source) => source.entryId === entryId && source.field === 'writing',
          );
          if (writing)
            setSelected([
              {
                entryId: writing.entryId,
                revision: writing.revision,
                field: writing.field,
              },
            ]);
        }
        first.current = false;
      })
      .catch((caught) => {
        if (token === serial.current) setError(toCommandError(caught).message);
      })
      .finally(() => {
        if (token === serial.current) setLoading(false);
      });
    return () => {
      serial.current++;
      void api.cancelCbtJournalAnalysis().catch(() => {});
    };
  }, [api, from, to, refresh, entryId]);
  useEffect(() => {
    const invalidate = () => {
      serial.current++;
      setChecking(false);
      setPreview(null);
      setResult(null);
      setChosen(null);
      setCitation(null);
      setSources([]);
      setSelected([]);
      setBusy(false);
      setRefresh((value) => value + 1);
      void api.cancelCbtJournalAnalysis().catch(() => {});
    };
    const recheck = () => {
      if (accepting.current) return;
      const current = activePreview.current;
      if (!current) {
        const token = ++sourceCheck.current,
          epoch = serial.current;
        void Promise.all([
          api.cbtJournalSources(range.current.from, range.current.to),
          statusFor(api, latestApproach.current),
        ])
          .then(([records, currentStatus]) => {
            if (token !== sourceCheck.current || epoch !== serial.current) return;
            setSources(records);
            setStatus(currentStatus);
            const previous = latestSelected.current;
            const valid = previous.filter((selection) =>
              records.some(
                (source) =>
                  key(source) === key(selection) && source.revision === selection.revision,
              ),
            );
            setSelected(valid);
            if (valid.length !== previous.length)
              setSelectionNotice(
                'Some selected inputs changed or are no longer available. Review the remaining selection before previewing.',
              );
          })
          .catch((caught) => {
            if (token === sourceCheck.current && epoch === serial.current) {
              setSelected([]);
              setError(toCommandError(caught).message);
            }
          });
        return;
      }
      const token = ++sourceCheck.current,
        epoch = serial.current;
      setChecking(true);
      void Promise.all([
        api.cbtSourceManifest(
          current.manifest.sources.map((source) => ({
            entryId: source.entryId,
            revision: source.revision,
            field: source.field,
          })),
        ),
        statusFor(api, latestApproach.current),
      ])
        .then(([manifest, status]) => {
          if (token !== sourceCheck.current || epoch !== serial.current) return;
          if (
            manifest.fingerprint !== current.manifest.fingerprint ||
            !status.ready ||
            status.model !== current.model ||
            (status.approach ?? 'cbt') !== (current.approach ?? 'cbt')
          )
            invalidate();
          else setChecking(false);
        })
        .catch(() => {
          if (token === sourceCheck.current && epoch === serial.current) invalidate();
        });
    };
    window.addEventListener('journal-changed', recheck);
    window.addEventListener('focus', recheck);
    return () => {
      serial.current++;
      sourceCheck.current++;
      window.removeEventListener('journal-changed', recheck);
      window.removeEventListener('focus', recheck);
    };
  }, [api]);
  useEffect(() => {
    if (preview || result || chosen !== null) heading.current?.focus();
  }, [preview, result, chosen]);
  function changeApproach(next: CbtApproach) {
    if (next === approach) return;
    const token = ++serial.current;
    sourceCheck.current++;
    latestApproach.current = next;
    setApproach(next);
    setChecking(false);
    setPreview(null);
    setResult(null);
    setChosen(null);
    setCitation(null);
    setError(null);
    setStatus(null);
    setExercise(next === 'act' ? 'actDefusion' : 'thoughtRecord');
    operation.current = crypto.randomUUID();
    void api.cancelCbtJournalAnalysis().catch(() => {});
    void statusFor(api, next).then((value) => {
      if (token === serial.current) setStatus(value);
    }).catch((caught) => {
      if (token === serial.current) setError(toCommandError(caught).message);
    });
  }
  function changeSelection(source: CbtJournalSource, checked: boolean) {
    serial.current++;
    setChecking(false);
    setPreview(null);
    setResult(null);
    setChosen(null);
    setError(null);
    setSelected((current) =>
      checked
        ? [
            ...current,
            {
              entryId: source.entryId,
              revision: source.revision,
              field: source.field,
            },
          ]
        : current.filter((item) => key(item) !== key(source)),
    );
    void api.cancelCbtJournalAnalysis().catch(() => {});
  }
  async function prepare() {
    if (!status?.model || busy) return;
    const token = ++serial.current;
    setBusy(true);
    setError(null);
    try {
      const next = approach === 'cbt'
        ? await api.prepareCbtJournalAnalysis(status.model, selected)
        : await api.prepareCbtJournalAnalysis(status.model, selected, approach);
      if ((next.approach ?? 'cbt') !== latestApproach.current)
        throw { code: 'aiInvalidOutput', message: 'The requested approach changed. Review the selection and preview again.' };
      if (token === serial.current) setPreview(next);
      else void api.cancelCbtJournalAnalysis().catch(() => {});
    } catch (caught) {
      if (token === serial.current) {
        const error = toCommandError(caught);
        if (error.code === 'aiRepeated') completed.current.add(selectedKey);
        else setError(error.message);
      }
    } finally {
      if (token === serial.current) setBusy(false);
    }
  }
  async function send() {
    if (!preview || busy) return;
    const token = ++serial.current;
    setBusy(true);
    setError(null);
    try {
      const response = await api.sendCbtJournalAnalysis(preview.id);
      if ((response.approach ?? 'cbt') !== approach || response.hypotheses.some((hypothesis) =>
        hypothesis.exercises.length > 2 || hypothesis.exercises.some((id) =>
          !Object.hasOwn(EXERCISES, id) || (approach !== 'both' && (id.startsWith('act') ? 'act' : 'cbt') !== approach),
        ),
      )) throw { code: 'aiInvalidOutput', message: 'The analysis did not match the requested approach. Your journal has not changed.' };
      if (token === serial.current) {
        setResult(response);
        completed.current.add(selectedKey);
      }
    } catch (caught) {
      if (token === serial.current) {
        const error = toCommandError(caught);
        if (error.code === 'aiRepeated') completed.current.add(selectedKey);
        else setError(error.message);
        setPreview(null);
      }
    } finally {
      if (token === serial.current) setBusy(false);
    }
  }
  async function save() {
    if (!result || chosen === null || busy) return;
    const token = serial.current;
    setBusy(true);
    setError(null);
    accepting.current = true;
    try {
      const created = await api.acceptCbtJournalAnalysis({
        id: result.id,
        candidate: chosen,
        target,
        date: attemptDate,
        exercise,
        operationId: operation.current,
      });
      if (token === serial.current) {
        creation.release();
        setTargetEdited(false);
        onCreated(created);
      }
    } catch (caught) {
      if (token === serial.current) setError(toCommandError(caught).message);
    } finally {
      accepting.current = false;
      if (token === serial.current) setBusy(false);
    }
  }
  async function saveManualTarget() {
    if (busy || !target.trim()) return;
    setBusy(true);
    setError(null);
    try {
      const created = await api.createCbtPractice({
        operationId: operation.current,
        target,
        date: attemptDate,
        exercise,
      });
      creation.release();
      setTargetEdited(false);
      onCreated(created);
    } catch (caught) {
      setError(toCommandError(caught).message);
    } finally {
      setBusy(false);
    }
  }
  function discard() {
    serial.current++;
    creation.release();
    setTargetEdited(false);
    setCitation(null);
    setChecking(false);
    setPreview(null);
    setResult(null);
    setChosen(null);
    setBusy(false);
    setError(null);
    void api.cancelCbtJournalAnalysis().catch(() => {});
    previewButton.current?.focus();
  }
  const fieldCount = selected.length,
    characters = sources
      .filter((source) => selected.some((item) => key(item) === key(source)))
      .reduce((sum, source) => sum + Array.from(source.text).length, 0);
  const same = completed.current.has(selectedKey);
  const openSource = (index: number) => {
    const source = preview?.manifest.sources[index];
    if (source) setCitation(index);
  };
  return (
    <section className="cbt-analysis" aria-label={`Journal-led ${APPROACHES[approach]} analysis`}>
      <h2 tabIndex={-1} ref={heading}>
        {result
          ? 'Explore possible connections'
          : preview
            ? 'Review before sending'
            : 'Start from your journal'}
      </h2>
      <p>
        Choose saved writing to explore, then decide whether a possible thinking cycle and an
        exercise fit your experience.
      </p>
      <label className="field">
        <span className="field__label">Requested approach</span>
        <select tabIndex={TAB_STOP} value={approach} disabled={loading || busy}
          onChange={(event) => changeApproach(event.target.value as CbtApproach)}>
          <option value="cbt">CBT</option>
          <option value="act">ACT</option>
          <option value="both">Both CBT and ACT</option>
        </select>
      </label>
      <Button variant="quiet" disabled={busy} onClick={() => approach === 'cbt' ? onManual() : onManual(approach)}>
        {approach === 'cbt' ? 'Start a manual thought record' : approach === 'act' ? 'Browse manual ACT exercises' : 'Browse manual exercises'}
      </Button>
      {error ? <Notice tone="error">{error}</Notice> : null}
      {selectionNotice ? <Notice>{selectionNotice}</Notice> : null}
      {targetEdited && !result ? (
        <section aria-label="Edited reflection target">
          <p>
            The previous analysis is unavailable. Your own edited target remains here; saving it as
            a manual path retains no AI material.
          </p>
          <TextArea
            label="My reflection target"
            value={target}
            onChange={(event) => {
              setTarget(event.target.value);
              operation.current = crypto.randomUUID();
            }}
          />
          <Button busy={busy} disabled={!target.trim()} onClick={() => void saveManualTarget()}>
            Save as a manual practice path
          </Button>
          <Button disabled={busy} variant="quiet" onClick={discard}>
            Discard edited target
          </Button>
        </section>
      ) : null}
      {checking ? <p role="status">Checking selected sources…</p> : null}
      <div hidden={checking}>
        {!preview && !result ? (
          <>
            <div className="cbt-source-range">
              <TextField
                label="First source date"
                type="date"
                min="0001-01-01"
                max={to}
                value={from}
                onChange={(event) => setFrom(event.target.value)}
              />
              <TextField
                label="Last source date"
                type="date"
                min={from}
                max="9999-12-31"
                value={to}
                onChange={(event) => setTo(event.target.value)}
              />
            </div>
            <p className="reading-meta">
              Choose up to 14 calendar dates and 28 entries. Selected fields are sent in full, up to
              24,000 UTF-8 bytes including their labels. At most 512 exact passages are available
              for citation. Reduce the selection if it is too large.
            </p>
            {loading ? (
              <p role="status">Opening eligible journal inputs…</p>
            ) : !sources.length ? (
              <p>
                No saved, nonempty inputs included in insights are available in this period. You can
                choose another period or a manual exercise.
              </p>
            ) : (
              <fieldset disabled={busy}>
                <legend>Choose individual inputs</legend>
                {sources.map((source) => (
                  <div key={key(source)} className="cbt-source-choice">
                    <label>
                      <input
                        type="checkbox"
                        checked={selected.some((item) => key(item) === key(source))}
                        onChange={(event) => changeSelection(source, event.target.checked)}
                      />
                      <span>
                        {source.date} · {source.slot === 'morning' ? 'Morning' : 'Evening'} ·{' '}
                        {SOURCE_FIELDS[source.field]}
                      </span>
                    </label>
                    <details>
                      <summary>Read this input</summary>
                      <p className="cbt-preserve">{source.text}</p>
                    </details>
                  </div>
                ))}
              </fieldset>
            )}
            {visibility.scores ? (
              <p className="reading-meta">
                {fieldCount} selected fields · {characters} characters
              </p>
            ) : null}
            {!status?.ready ? (
              <p role="status">
                {approach === 'cbt' ? 'Journal analysis' : `${APPROACHES[approach]} journal analysis`} is not available for this model yet.
                Connect an available model in Settings when offered; manual exercises remain available.
              </p>
            ) : null}
            {same ? (
              <p>
                These inputs have already been explored here. You can choose an exercise, add new
                information in your journal or pause.
              </p>
            ) : null}
            <Button
              ref={previewButton}
              variant="primary"
              busy={busy}
              disabled={loading || !fieldCount || !status?.ready || same}
              onClick={() => void prepare()}
            >
              Preview journal analysis
            </Button>
          </>
        ) : null}
        {preview && !result ? (
          <>
            <p>
              <strong>{APPROACHES[preview.approach ?? 'cbt']} · OpenAI · {preview.model}</strong>
            </p>
            <p>
              Approving sends the following exact selected texts, chosen dates, slots and field
              labels to OpenAI under your provider account. The request also identifies exact
              passages within these same texts for citation; no other journal content is included.
            </p>
            <p>
              {preview.manifest.characters} characters · {preview.manifest.bytes} UTF-8 bytes of
              source data
            </p>
            <ol className="cbt-consent-sources">
              {preview.manifest.sources.map((source, index) => (
                <li key={key(source)}>
                  <h3>
                    Source {index + 1} · {source.date} ·{' '}
                    {source.slot === 'morning' ? 'Morning' : 'Evening'} ·{' '}
                    {SOURCE_FIELDS[source.field]}
                  </h3>
                  <p className="cbt-preserve">{source.text}</p>
                </li>
              ))}
            </ol>
            <div className="settings-actions">
              <Button variant="primary" busy={busy} onClick={() => void send()}>
                Send selected journal text
              </Button>
              <Button onClick={discard}>{busy ? 'Cancel analysis' : 'Cancel send preview'}</Button>
            </div>
          </>
        ) : null}
        {result ? (
          <>
            {result.acuteSupport ? (
              <CbtSupport urgent />
            ) : (
              <>
                <p className="reading-meta">Requested approach: {APPROACHES[result.approach ?? 'cbt']}</p>
                <p role="status">{ANALYSIS_STANCES[result.stance]}</p>
                {visibility.scores ? (
                  <p className="reading-meta">
                    Selected coverage: {preview?.manifest.days} journal dates ·{' '}
                    {preview?.manifest.sources.length} text fields. This is not a measure of how
                    often a pattern occurs in your life.
                  </p>
                ) : null}
                {result.hypotheses.map((hypothesis, index) => (
                  <article key={index} className="cbt-hypothesis">
                    <h3>Possible connection {index + 1}</h3>
                    <HypothesisEvidence
                      hypothesis={hypothesis}
                      sources={preview?.manifest.sources ?? []}
                      onSource={openSource}
                    />
                    <h4>Exercises that might fit</h4>
                    {hypothesis.exercises.map((id) => (
                      <p key={id}>
                        <strong>{id.startsWith('act') ? 'ACT' : 'CBT'} · {EXERCISES[id]}</strong> · {EXERCISE_REASONS[id]}
                      </p>
                    ))}
                    <Button
                      aria-pressed={chosen === index}
                      disabled={busy}
                      onClick={() => {
                        if (targetEdited) {
                          setError(
                            'Save this practice path or discard the analysis before choosing another target. Your edited target is still here.',
                          );
                          return;
                        }
                        setChosen(index);
                        setTarget(
                          hypothesis.cycle.thought?.quote ?? hypothesis.evidence[0]?.quote ?? '',
                        );
                        setExercise(hypothesis.exercises[0]);
                        operation.current = crypto.randomUUID();
                      }}
                    >
                      Choose this hypothesis
                    </Button>
                  </article>
                ))}
                {chosen !== null ? (
                  <div className="cbt-retain">
                    <h3>Choose what to practise</h3>
                    <TextArea
                      label="My reflection target"
                      value={target}
                      onChange={(event) => {
                        setTarget(event.target.value);
                        setTargetEdited(true);
                        operation.current = crypto.randomUUID();
                      }}
                    />
                    <p className="reading-meta">
                      The starting point came from the selected AI hypothesis. Edit it to say what
                      you want to explore; worksheet answers stay yours to write.
                    </p>
                    <label className="field">
                      <span className="field__label">Chosen exercise</span>
                      <select
                        value={exercise}
                        onChange={(event) => {
                          setExercise(event.target.value as CbtExercise);
                          operation.current = crypto.randomUUID();
                        }}
                      >
                        {Object.entries(EXERCISES).filter(([id]) => approach === 'both' || (id.startsWith('act') ? 'act' : 'cbt') === approach).map(([id, label]) => (
                          <option key={id} value={id}>
                            {label}
                          </option>
                        ))}
                      </select>
                    </label>
                    <p className="reading-meta">The suggestions above are starting points. You can choose another manual exercise; its answers stay yours.</p>
                    <TextField
                      label="First attempt date"
                      type="date"
                      min="0001-01-01"
                      max="9999-12-31"
                      value={attemptDate}
                      onChange={(event) => {
                        setAttemptDate(event.target.value);
                        operation.current = crypto.randomUUID();
                      }}
                    />
                    <p>
                      Save only this displayed hypothesis and its quotes, your confirmed target, the
                      selected source references and AI provenance. The first exercise will be dated{' '}
                      {attemptDate}. Other hypotheses and the complete request are not saved.
                    </p>
                    <details>
                      <summary>Source references and AI provenance to retain</summary>
                      <p>
                        {APPROACHES[result.approach ?? 'cbt']} · OpenAI · {result.model} · {result.promptVersion} · {result.schemaVersion}
                      </p>
                      <ul>
                        {preview?.manifest.sources.map((source) => (
                          <li key={key(source)}>
                            {source.date} · {source.slot} · {SOURCE_FIELDS[source.field]}
                          </li>
                        ))}
                      </ul>
                    </details>
                    <Button
                      variant="primary"
                      busy={busy}
                      disabled={!target.trim()}
                      onClick={() => void save()}
                    >
                      Save practice path
                    </Button>
                  </div>
                ) : null}
              </>
            )}
            <Button variant="quiet" disabled={busy} onClick={discard}>
              Discard analysis
            </Button>
          </>
        ) : null}
      </div>
      <Dialog
        open={citation !== null && !checking && preview !== null}
        title="Selected journal input"
        onClose={() => setCitation(null)}
        footer={<Button onClick={() => setCitation(null)}>Back to analysis</Button>}
      >
        {citation !== null && preview?.manifest.sources[citation] ? (
          <>
            <p>
              {preview.manifest.sources[citation].date} ·{' '}
              {preview.manifest.sources[citation].slot === 'morning' ? 'Morning' : 'Evening'} ·{' '}
              {SOURCE_FIELDS[preview.manifest.sources[citation].field]}
            </p>
            <p className="cbt-preserve">{preview.manifest.sources[citation].text}</p>
          </>
        ) : null}
      </Dialog>
    </section>
  );
}
