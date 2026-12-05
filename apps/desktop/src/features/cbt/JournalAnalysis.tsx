import { useEffect, useRef } from 'react';
import { usePracticePort } from '../../api/client';
import type { CbtApproach, CbtExercise, CbtPracticeCreated } from '../../api/practice-types';
import { Button } from '../../components/Button';
import { TAB_STOP } from '../../components/keyboard';
import { Dialog } from '../../components/Dialog';
import { Notice } from '../../components/Notice';
import { TextArea, TextField } from '../../components/TextField';
import {
  ANALYSIS_STANCES,
  APPROACHES,
  EXERCISES,
  EXERCISE_REASONS,
  SOURCE_FIELDS,
} from '../../domain/practice';
import { usePreferences } from '../../state/preferences';
import { HypothesisEvidence } from './HypothesisEvidence';
import { CbtSupport } from './Support';
import { useJournalAnalysis } from './analysis/useJournalAnalysis';
import { sourceKey as key } from './analysis/session';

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
  const api = usePracticePort(),
    { visibility } = usePreferences();
  const { state, session, save, discard: discardSession } = useJournalAnalysis(api, date, entryId, onCreated);
  const {
    approach,
    from,
    to,
    sources,
    selected,
    status,
    preview,
    result,
    chosen,
    target,
    exercise,
    attemptDate,
    targetEdited,
    citation,
    selectionNotice,
    error,
    busy,
    loading,
    checking,
    sourcesHidden,
    fieldCount,
    characters,
    same,
  } = state;
  const heading = useRef<HTMLHeadingElement>(null),
    previewButton = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (preview || result || chosen !== null) heading.current?.focus();
  }, [preview, result, chosen]);
  function discard() {
    discardSession();
    previewButton.current?.focus();
  }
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
        Choose saved writing to explore, then decide whether a possible thinking cycle and an exercise fit
        your experience.
      </p>
      <label className="field">
        <span className="field__label">Requested approach</span>
        <select
          tabIndex={TAB_STOP}
          value={approach}
          disabled={loading || busy}
          onChange={(event) => void session.changeApproach(event.target.value as CbtApproach)}
        >
          <option value="cbt">CBT</option>
          <option value="act">ACT</option>
          <option value="both">Both CBT and ACT</option>
        </select>
      </label>
      <Button
        variant="quiet"
        disabled={busy}
        onClick={() => (approach === 'cbt' ? onManual() : onManual(approach))}
      >
        {approach === 'cbt'
          ? 'Start a manual thought record'
          : approach === 'act'
            ? 'Browse manual ACT exercises'
            : 'Browse manual exercises'}
      </Button>
      {error ? <Notice tone="error">{error}</Notice> : null}
      {selectionNotice ? <Notice>{selectionNotice}</Notice> : null}
      {checking ? <p role="status">Checking selected sources…</p> : null}
      <div hidden={sourcesHidden}>
        {!preview && !result ? (
          <>
            <div className="cbt-source-range">
              <TextField
                label="First source date"
                type="date"
                min="0001-01-01"
                max={to}
                value={from}
                onChange={(event) => void session.changeRange({ from: event.target.value })}
              />
              <TextField
                label="Last source date"
                type="date"
                min={from}
                max="9999-12-31"
                value={to}
                onChange={(event) => void session.changeRange({ to: event.target.value })}
              />
            </div>
            <p className="reading-meta">
              Choose up to 14 calendar dates and 28 entries. Selected fields are sent in full, up to 24,000
              UTF-8 bytes including their labels. At most 512 exact passages are available for citation.
              Reduce the selection if it is too large.
            </p>
            {loading ? (
              <p role="status">Opening eligible journal inputs…</p>
            ) : !sources.length ? (
              <p>
                No saved, nonempty inputs included in insights are available in this period. You can choose
                another period or a manual exercise.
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
                        onChange={(event) => session.select(source, event.target.checked)}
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
                {approach === 'cbt' ? 'Journal analysis' : `${APPROACHES[approach]} journal analysis`} is not
                available for this model yet. Connect an available model in Settings when offered; manual
                exercises remain available.
              </p>
            ) : null}
            {same ? (
              <p>
                These inputs have already been explored here. You can choose an exercise, add new information
                in your journal or pause.
              </p>
            ) : null}
            <Button
              ref={previewButton}
              variant="primary"
              busy={busy}
              disabled={loading || !fieldCount || !status?.ready || same}
              onClick={() => void session.prepare()}
            >
              Preview journal analysis
            </Button>
          </>
        ) : null}
        {preview && !result ? (
          <>
            <p>
              <strong>
                {APPROACHES[preview.approach ?? 'cbt']} · OpenAI · {preview.model}
              </strong>
            </p>
            <p>
              Approving sends the following exact selected texts, chosen dates, slots and field labels to
              OpenAI under your provider account. The request also identifies exact passages within these same
              texts for citation; no other journal content is included.
            </p>
            <p>
              {preview.manifest.characters} characters · {preview.manifest.bytes} UTF-8 bytes of source data
            </p>
            <ol className="cbt-consent-sources">
              {preview.manifest.sources.map((source, index) => (
                <li key={key(source)}>
                  <h3>
                    Source {index + 1} · {source.date} · {source.slot === 'morning' ? 'Morning' : 'Evening'} ·{' '}
                    {SOURCE_FIELDS[source.field]}
                  </h3>
                  <p className="cbt-preserve">{source.text}</p>
                </li>
              ))}
            </ol>
            <div className="settings-actions">
              <Button variant="primary" busy={busy || checking} onClick={() => void session.send()}>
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
                    {preview?.manifest.sources.length} text fields. This is not a measure of how often a
                    pattern occurs in your life.
                  </p>
                ) : null}
                {result.hypotheses.map((hypothesis, index) => (
                  <article key={index} className="cbt-hypothesis">
                    <h3>Possible connection {index + 1}</h3>
                    <HypothesisEvidence
                      hypothesis={hypothesis}
                      sources={preview?.manifest.sources ?? []}
                      onSource={(index) => session.cite(index)}
                    />
                    <h4>Exercises that might fit</h4>
                    {hypothesis.exercises.map((id) => (
                      <p key={id}>
                        <strong>
                          {id.startsWith('act') ? 'ACT' : 'CBT'} · {EXERCISES[id]}
                        </strong>{' '}
                        · {EXERCISE_REASONS[id]}
                      </p>
                    ))}
                    <Button
                      aria-pressed={chosen === index}
                      disabled={busy}
                      onClick={() => session.choose(index)}
                    >
                      Choose this hypothesis
                    </Button>
                  </article>
                ))}
              </>
            )}
          </>
        ) : null}
      </div>
      {chosen !== null || targetEdited ? (
        <section
          className="cbt-retain"
          aria-label={result ? 'Choose what to practise' : 'Edited reflection target'}
          hidden={sourcesHidden && !targetEdited}
        >
          <h3>Choose what to practise</h3>
          {!result ? (
            <p>
              The previous analysis is unavailable. Your own edited target remains here; saving it as a manual
              path retains no AI material.
            </p>
          ) : null}
          <TextArea
            label="My reflection target"
            value={target}
            onChange={(event) => session.editChoice({ target: event.target.value })}
          />
          {result ? (
            <p className="reading-meta">
              The starting point came from the selected AI hypothesis. Edit it to say what you want to
              explore; worksheet answers stay yours to write.
            </p>
          ) : null}
          <label className="field">
            <span className="field__label">Chosen exercise</span>
            <select
              value={exercise}
              onChange={(event) => session.editChoice({ exercise: event.target.value as CbtExercise })}
            >
              {Object.entries(EXERCISES)
                .filter(([id]) => approach === 'both' || (id.startsWith('act') ? 'act' : 'cbt') === approach)
                .map(([id, label]) => (
                  <option key={id} value={id}>
                    {label}
                  </option>
                ))}
            </select>
          </label>
          <p className="reading-meta">You can choose another manual exercise; its answers stay yours.</p>
          <TextField
            label="First attempt date"
            type="date"
            min="0001-01-01"
            max="9999-12-31"
            value={attemptDate}
            onChange={(event) => session.editChoice({ attemptDate: event.target.value })}
          />
          {result ? (
            <div hidden={sourcesHidden}>
              <p>
                Save only this displayed hypothesis and its quotes, your confirmed target, the selected source
                references and AI provenance. The first exercise will be dated {attemptDate}. Other hypotheses
                and the complete request are not saved.
              </p>
              <details>
                <summary>Source references and AI provenance to retain</summary>
                <p>
                  {APPROACHES[result.approach ?? 'cbt']} · OpenAI · {result.model} · {result.promptVersion} ·{' '}
                  {result.schemaVersion}
                </p>
                <ul>
                  {preview?.manifest.sources.map((source) => (
                    <li key={key(source)}>
                      {source.date} · {source.slot} · {SOURCE_FIELDS[source.field]}
                    </li>
                  ))}
                </ul>
              </details>
            </div>
          ) : null}
          <Button
            variant="primary"
            busy={busy || checking}
            disabled={!target.trim()}
            onClick={() => void save()}
          >
            {result ? 'Save practice path' : 'Save as a manual practice path'}
          </Button>
          {!result ? (
            <Button disabled={busy} variant="quiet" onClick={discard}>
              Discard edited target
            </Button>
          ) : null}
        </section>
      ) : null}
      {result ? (
        <Button variant="quiet" disabled={busy} onClick={discard}>
          Discard analysis
        </Button>
      ) : null}
      <Dialog
        open={citation !== null && !sourcesHidden && preview !== null}
        title="Selected journal input"
        onClose={() => session.cite(null)}
        footer={<Button onClick={() => session.cite(null)}>Back to analysis</Button>}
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
