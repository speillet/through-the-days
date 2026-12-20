// Requested spelling, grammar and punctuation corrections of one field (D-019).
//
// Nothing is sent until the person asks and then consents in a preview that names the
// provider and the model and shows exactly the text that will leave the Mac, with its length.
// Consent covers that one request only. Corrections come back for review: each can be
// accepted or rejected, or all accepted at once, and the text changes only for accepted ones,
// as an ordinary edit (autosave, revisions and undo). A correction whose passage changed since
// the request is out of date and can no longer be applied. A failure leaves the text as it was.

import { SpellCheck } from 'lucide-react';
import { useEffect, useId, useLayoutEffect, useRef, useState, type RefObject } from 'react';
import { toCommandError, useAiPort } from '../../api/client';
import type { AiModel, CorrectionSurface } from '../../api/types';
import { Button } from '../../components/Button';
import { Dialog } from '../../components/Dialog';
import { TAB_STOP } from '../../components/keyboard';
import { Notice, type NoticeTone } from '../../components/Notice';
import { pluralise } from '../../domain/copy';
import { afterAccepting, type CorrectionTarget, type PendingCorrection } from './target';
import { HumanSupport } from '../../components/HumanSupport';
import { useAi } from '../../state/ai';
import './corrections.css';

/** Characters of context shown on each side of a corrected passage. */
const CONTEXT = 40;

type ItemStatus = 'pending' | 'accepted' | 'rejected';

interface Item extends PendingCorrection {
  id: number;
  status: ItemStatus;
}

type State =
  | { phase: 'idle'; notice?: { tone: NoticeTone; text: string } }
  | { phase: 'preview'; segments: string[]; model: AiModel }
  | { phase: 'sending'; model: AiModel }
  | { phase: 'review'; requestId: string; versions: Item[][]; rejected: number[] };

/** The exact text the preview shows: the segments as sent, one blank line between them. */
export function previewOf(segments: readonly string[]): string {
  return segments.join('\n\n');
}

/** Length in characters, as a person counts them. */
function characterCount(segments: readonly string[]): number {
  return segments.reduce((total, segment) => total + Array.from(segment).length, 0);
}

interface WritingCorrectionsProps {
  editor: RefObject<CorrectionTarget | null>;
  /**
   * The current document. Each edit passes a new one, which re-renders the review so
   * corrections whose passage changed show as out of date.
   */
  document: unknown;
  readOnly: boolean;
  surface: CorrectionSurface;
  /** The worksheet host already provides its own local support disclosure. */
  showSupport?: boolean;
}

export function WritingCorrections({ editor, readOnly, surface, showSupport = true }: WritingCorrectionsProps) {
  const field = {
    todayWriting: { subject: 'this writing', scope: "Only this entry's writing is sent" },
    weeklyNotes: { subject: 'these weekly notes', scope: 'Only these weekly notes are sent' },
    cbtAnswer: { subject: 'this worksheet answer', scope: "Only this answer's text is sent" },
  }[surface];
  const api = useAiPort();
  const ai = useAi();
  const [state, setState] = useState<State>({ phase: 'idle' });
  const titleId = useId();
  const triggerRef = useRef<HTMLButtonElement>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  const reviewRef = useRef<HTMLElement>(null);
  const closeRef = useRef<HTMLButtonElement>(null);
  const headingRef = useRef<HTMLHeadingElement>(null);
  const finish = useRef<(() => void) | null>(null);
  const pendingRequest = useRef<object | null>(null);
  const acceptedCount = useRef(0);
  const actionFocus = useRef<'next' | 'heading' | null>(null);

  const status = ai.status;
  const model = status?.models.find((candidate) => candidate.id === status.selectedModel) ?? null;
  const available = !readOnly && Boolean(status?.ready) && model !== null;

  // Pending work belongs to this view; completed reviews still record accepted corrections once.
  useEffect(() => () => {
    if (pendingRequest.current) {
      pendingRequest.current = null;
      void api.cancelAiRequest().catch(() => {});
    }
    finish.current?.();
  }, [api]);

  useEffect(() => {
    if (state.phase !== 'review') return;
    const active = window.document.activeElement;
    if (active === window.document.body || (active && panelRef.current?.contains(active))) headingRef.current?.focus();
  }, [state.phase]);

  useLayoutEffect(() => {
    if (!actionFocus.current) return;
    const target =
      actionFocus.current === 'heading'
        ? headingRef.current
        : reviewRef.current?.querySelector<HTMLButtonElement>('[data-correction-accept]') ?? closeRef.current;
    actionFocus.current = null;
    target?.focus();
  });

  // Keep the original and each accepted segment version. Undo/redo chooses the
  // version actually in the editor, rather than permanently rewriting expectations.
  const matches = (item: Item) =>
    editor.current?.isCurrent(
      item.status === 'accepted'
        ? { ...item, original: item.replacement, end: item.start + item.replacement.length }
        : item,
    ) ?? false;
  const items =
    state.phase === 'review'
      ? state.versions[0].map((original, index) => {
          const variant = [...state.versions].reverse().find((version) => matches(version[index]))?.[index];
          const item = variant ?? { ...original, status: 'pending' as const };
          return state.rejected.includes(item.id) ? { ...item, status: 'rejected' as const } : item;
        })
      : [];
  acceptedCount.current = items.filter((item) => item.status === 'accepted' && matches(item)).length;

  function openPreview() {
    if (!model) return;
    const segments = editor.current?.textSegments() ?? [];
    if (segments.every((segment) => segment.trim() === '')) {
      setState({ phase: 'idle', notice: { tone: 'info', text: 'There is no writing to check yet.' } });
      return;
    }
    setState({ phase: 'preview', segments, model });
  }

  async function send(segments: string[], chosen: AiModel) {
    const request = {};
    pendingRequest.current = request;
    setState({ phase: 'sending', model: chosen });
    try {
      const result = await api.requestCorrections({ surface, model: chosen.id, segments });
      if (pendingRequest.current !== request) return;
      pendingRequest.current = null;
      const items: Item[] = result.corrections.map((correction, id) => ({
        ...correction,
        id,
        expected: segments[correction.segment] ?? '',
        status: 'pending',
      }));
      const requestId = result.requestId;
      finish.current = () => {
        finish.current = null;
        void api.finishCorrections(requestId, acceptedCount.current).catch(() => {});
      };
      setState({ phase: 'review', requestId, versions: [items], rejected: [] });
    } catch (caught) {
      if (pendingRequest.current !== request) return;
      pendingRequest.current = null;
      const error = toCommandError(caught);
      if (['aiKeyRejected', 'aiModelUnavailable', 'aiNotReady', 'aiNoKey'].includes(error.code)) void ai.refresh();
      setState({
        phase: 'idle',
        notice: { tone: error.code === 'aiCancelled' ? 'info' : 'error', text: error.message },
      });
    }
  }

  function updateItems(items: Item[], focus: 'next' | 'heading' = 'next') {
    if (state.phase !== 'review') return;
    actionFocus.current = focus;
    setState({
      ...state,
      versions: [...state.versions, items],
      rejected: items.filter((item) => item.status === 'rejected').map((item) => item.id),
    });
  }

  /**
   * Accepts `targets` in one edit, those whose passage is unchanged; returns the updated list,
   * where the other corrections of their segments expect the corrected text.
   */
  function accept(items: Item[], targets: Item[]): Item[] {
    const applied = editor.current?.applyCorrections(targets) ?? targets.map(() => false);
    const accepted = targets
      .filter((_, index) => applied[index])
      .sort((a, b) => a.segment - b.segment || b.start - a.start);
    let next = items;
    for (const target of accepted) {
      const latest = next.find((item) => item.id === target.id) ?? target;
      next = afterAccepting(latest, next).map((item) => (item.id === target.id ? { ...item, status: 'accepted' } : item));
    }
    return next;
  }

  function closeReview() {
    finish.current?.();
    setState({ phase: 'idle' });
    triggerRef.current?.focus();
  }

  const isCurrent = (item: Item) => editor.current?.isCurrent(item) ?? false;

  return (
    <div className="writing-corrections" ref={panelRef}>
      {available ? (
        <div className="writing-corrections__actions">
          <Button
            ref={triggerRef}
            variant="quiet"
            size="small"
            icon={<SpellCheck size={15} />}
            disabled={state.phase === 'sending' || state.phase === 'review'}
            onClick={openPreview}
          >
            Check spelling and grammar
          </Button>
        </div>
      ) : null}

      {state.phase === 'idle' && state.notice ? (
        <Notice
          tone={state.notice.tone}
          actions={
            <Button variant="quiet" size="small" onClick={() => setState({ phase: 'idle' })}>
              Dismiss
            </Button>
          }
        >
          {state.notice.text}
        </Notice>
      ) : null}

      {state.phase === 'sending' ? (
        <div className="writing-corrections__waiting" role="status">
          <span>Waiting for {state.model.name}. You can keep writing; corrections to changed passages will be marked out of date.</span>
          <Button variant="quiet" size="small" onClick={() => void api.cancelAiRequest()}>
            Cancel request
          </Button>
        </div>
      ) : null}

      {state.phase === 'review' ? (
        <section className="writing-corrections__review" aria-labelledby={titleId} ref={reviewRef}>
          <h3 id={titleId} ref={headingRef} tabIndex={-1} className="writing-corrections__title">
            Suggested corrections
          </h3>
          <p role="status" className="visually-hidden">Corrections are ready to review.</p>
          {items.length === 0 ? (
            <p role="status">Claude found nothing to correct.</p>
          ) : (
            <>
              <p className="writing-corrections__hint">
                Nothing changes until you accept a correction. Accepted corrections are saved like typing and can be
                undone.
              </p>
              <ul className="writing-corrections__list">
                {items.map((item) => (
                  <CorrectionItem
                    key={item.id}
                    item={item}
                    current={isCurrent(item)}
                    onAccept={() => updateItems(accept(items, [item]))}
                    onReject={() =>
                      updateItems(
                        items.map((other) => (other.id === item.id ? { ...other, status: 'rejected' } : other)),
                      )
                    }
                  />
                ))}
              </ul>
            </>
          )}
          <div className="settings-actions">
            {items.some((item) => item.status === 'pending' && isCurrent(item)) ? (
              <Button
                variant="secondary"
                onClick={() =>
                  updateItems(
                    accept(
                      items,
                      items.filter((item) => item.status === 'pending' && isCurrent(item)),
                    ),
                    'heading',
                  )
                }
              >
                Accept all
              </Button>
            ) : null}
            <Button variant="quiet" onClick={closeReview} ref={closeRef}>
              Close review
            </Button>
          </div>
        </section>
      ) : null}

      {state.phase === 'preview' ? (
        <Dialog
          open
          title={`Send ${field.subject} to ${state.model.name}?`}
          description={`${field.scope}, for spelling, grammar and punctuation corrections. Nothing changes until you accept a correction.`}
          onClose={() => setState({ phase: 'idle' })}
          className="corrections-dialog"
          footer={
            <>
              <Button variant="secondary" onClick={() => setState({ phase: 'idle' })}>
                Cancel
              </Button>
              <Button variant="primary" onClick={() => void send(state.segments, state.model)}>
                Send
              </Button>
            </>
          }
        >
          <dl className="corrections-dialog__facts">
            <dt>Provider</dt>
            <dd>Claude, by Anthropic</dd>
            <dt>Model</dt>
            <dd>{state.model.name}</dd>
            <dt>Length</dt>
            <dd>{pluralise(characterCount(state.segments), 'character')}</dd>
          </dl>
          <p className="corrections-dialog__label">Text that will be sent:</p>
          <pre className="corrections-dialog__text" tabIndex={TAB_STOP} aria-label="Text that will be sent">
            {previewOf(state.segments)}
          </pre>
          <p className="corrections-dialog__note">
            It is sent as numbered paragraphs, with the app’s instructions to correct only spelling, grammar and
            punctuation. The request is billed to your Anthropic account. This consent covers this request only.
          </p>
        </Dialog>
      ) : null}
      {showSupport ? <HumanSupport /> : null}
    </div>
  );
}

function CorrectionItem({
  item,
  current,
  onAccept,
  onReject,
}: {
  item: Item;
  current: boolean;
  onAccept(): void;
  onReject(): void;
}) {
  const before = item.expected.slice(Math.max(0, item.start - CONTEXT), item.start);
  const after = item.expected.slice(item.end, item.end + CONTEXT);
  const label = `“${item.original}” to “${item.replacement}”`;
  return (
    <li className="correction">
      <p className="correction__context">
        {item.start > CONTEXT ? '…' : ''}
        {before}
        <mark>{item.original}</mark>
        {after}
        {item.end + CONTEXT < item.expected.length ? '…' : ''}
      </p>
      <p className="correction__change">
        <span className="correction__before">{item.original}</span>
        <span aria-hidden="true"> → </span>
        <span className="visually-hidden"> becomes </span>
        <span className="correction__after">{item.replacement}</span>
      </p>
      {item.status === 'accepted' ? (
        <p className="correction__status">Accepted</p>
      ) : item.status === 'rejected' ? (
        <p className="correction__status">Rejected</p>
      ) : !current ? (
        <p className="correction__status">Out of date: this passage changed since the request.</p>
      ) : (
        <div className="settings-actions">
          <Button size="small" variant="primary" aria-label={`Accept ${label}`} onClick={onAccept} data-correction-accept>
            Accept
          </Button>
          <Button size="small" variant="quiet" aria-label={`Reject ${label}`} onClick={onReject}>
            Reject
          </Button>
        </div>
      )}
    </li>
  );
}
