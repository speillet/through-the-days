import { Editor, type JSONContent } from '@tiptap/core';
import { undo } from '@tiptap/pm/history';
import { afterEach, describe, expect, it } from 'vitest';
import { afterAccepting, correctionsTransaction, isCurrent, textSegments, type PendingCorrection } from './corrections';
import { journalExtensions } from './extensions';

const editors: Editor[] = [];

afterEach(() => {
  for (const editor of editors.splice(0)) editor.destroy();
});

function editorWith(content: JSONContent) {
  const editor = new Editor({ extensions: journalExtensions('Write'), content });
  editors.push(editor);
  return editor;
}

const text = (value: string, marks?: JSONContent['marks']): JSONContent => ({ type: 'text', text: value, ...(marks ? { marks } : {}) });
const paragraph = (...content: JSONContent[]): JSONContent => ({ type: 'paragraph', content });
const doc = (...content: JSONContent[]): JSONContent => ({ type: 'doc', content });
const bold = [{ type: 'bold' }];

function segments(editor: Editor): string[] {
  return textSegments(editor.state.doc).map((segment) => segment.text);
}

/** The correction of `original` in segment `segment`, as the shell returns it. */
function correction(editor: Editor, segment: number, original: string, replacement: string): PendingCorrection {
  const expected = segments(editor)[segment];
  const start = expected.indexOf(original);
  return { segment, start, end: start + original.length, original, replacement, expected };
}

function accept(editor: Editor, pending: PendingCorrection): boolean {
  const edit = correctionsTransaction(editor.state, [pending]);
  if (!edit) return false;
  editor.view.dispatch(edit.transaction);
  return edit.applied[0];
}

describe('writing as correction segments', () => {
  it('sends one segment per paragraph, heading, list item and quote line, with hard breaks as line breaks', () => {
    const editor = editorWith(
      doc(
        { type: 'heading', attrs: { level: 2 }, content: [text('Things I did today')] },
        { type: 'bulletList', content: [{ type: 'listItem', content: [paragraph(text('Walked the dog'))] }] },
        { type: 'blockquote', content: [paragraph(text('Small steps'), { type: 'hardBreak' }, text('still count.'))] },
        paragraph(text('Part '), text('bold', bold), text(' text.')),
      ),
    );
    expect(segments(editor)).toEqual([
      'Things I did today',
      'Walked the dog',
      'Small steps\nstill count.',
      'Part bold text.',
    ]);
  });
});

describe('accepting a correction', () => {
  it('changes only that passage, as an edit that undo reverts', () => {
    const editor = editorWith(doc(paragraph(text('I recieved teh parcel.')), paragraph(text('Second paragraph.'))));
    expect(accept(editor, correction(editor, 0, 'teh', 'the'))).toBe(true);
    expect(segments(editor)).toEqual(['I recieved the parcel.', 'Second paragraph.']);
    undo(editor.state, editor.view.dispatch);
    expect(segments(editor)).toEqual(['I recieved teh parcel.', 'Second paragraph.']);
  });

  it('keeps bold and other marks of the replaced passage, and adds none', () => {
    const editor = editorWith(doc(paragraph(text('A '), text('recieved', bold), text(' letter.'))));
    accept(editor, correction(editor, 0, 'recieved', 'received'));
    expect(editor.getJSON()).toEqual(doc(paragraph(text('A '), text('received', bold), text(' letter.'))));
  });

  it('inserts and deletes punctuation in place', () => {
    const editor = editorWith(doc(paragraph(text('However I stayed home'))));
    accept(editor, correction(editor, 0, 'However I', 'However, I'));
    accept(editor, { ...correction(editor, 0, 'home', 'home.') });
    expect(segments(editor)).toEqual(['However, I stayed home.']);
    accept(editor, correction(editor, 0, 'home.', 'home'));
    expect(segments(editor)).toEqual(['However, I stayed home']);
  });

  it('keeps non-Latin text and characters beyond the basic plane intact', () => {
    // multilingual fixture: Japanese and Thai, with an emoji before the passage.
    const editor = editorWith(doc(paragraph(text('\u{1F600} 今日は面白かたです')), paragraph(text('ไปกับเพือน'))));
    accept(editor, correction(editor, 0, '面白かた', '面白かった'));
    accept(editor, correction(editor, 1, 'เพือน', 'เพื่อน'));
    expect(segments(editor)).toEqual(['\u{1F600} 今日は面白かったです', 'ไปกับเพื่อน']);
  });

  it('refuses a correction whose passage changed since the request', () => {
    const editor = editorWith(doc(paragraph(text('I recieved teh parcel.'))));
    const pending = correction(editor, 0, 'teh', 'the');
    editor.commands.insertContentAt(1, 'Yesterday ');
    expect(isCurrent(editor.state.doc, pending)).toBe(false);
    expect(accept(editor, pending)).toBe(false);
    expect(segments(editor)).toEqual(['Yesterday I recieved teh parcel.']);
  });

  it('finds an unchanged passage again after a paragraph is added above it', () => {
    const editor = editorWith(doc(paragraph(text('I recieved teh parcel.'))));
    const pending = correction(editor, 0, 'teh', 'the');
    editor.commands.insertContentAt(0, paragraph(text('A new first paragraph.')));
    expect(isCurrent(editor.state.doc, pending)).toBe(true);
    expect(accept(editor, pending)).toBe(true);
    expect(segments(editor)).toEqual(['A new first paragraph.', 'I recieved the parcel.']);
  });

  it('keeps the other corrections of a segment current after one is accepted', () => {
    const editor = editorWith(doc(paragraph(text('I recieved teh parcel and teh card.'))));
    const expected = segments(editor)[0];
    const first: PendingCorrection = { segment: 0, start: 2, end: 10, original: 'recieved', replacement: 'received', expected };
    const second: PendingCorrection = { segment: 0, start: 11, end: 14, original: 'teh', replacement: 'the', expected };
    const third: PendingCorrection = { segment: 0, start: 26, end: 29, original: 'teh', replacement: 'the', expected };
    expect(accept(editor, third)).toBe(true);
    const [movedFirst, movedSecond] = afterAccepting(third, [first, second]);
    expect(isCurrent(editor.state.doc, movedFirst)).toBe(true);
    expect(accept(editor, movedSecond)).toBe(true);
    const [lastFirst] = afterAccepting(movedSecond, [movedFirst]);
    expect(accept(editor, lastFirst)).toBe(true);
    expect(segments(editor)).toEqual(['I received the parcel and the card.']);
  });

  it('accepts several corrections in one edit that one undo reverts, skipping changed ones', () => {
    const editor = editorWith(doc(paragraph(text('I recieved teh parcel.')), paragraph(text('A wich one.'))));
    const pending = [
      correction(editor, 0, 'recieved', 'received'),
      correction(editor, 0, 'teh', 'the'),
      correction(editor, 1, 'wich', 'which'),
      { ...correction(editor, 1, 'A', 'An'), expected: 'A changed passage.' },
    ];
    const edit = correctionsTransaction(editor.state, pending);
    expect(edit?.applied).toEqual([true, true, true, false]);
    if (edit) editor.view.dispatch(edit.transaction);
    expect(segments(editor)).toEqual(['I received the parcel.', 'A which one.']);
    undo(editor.state, editor.view.dispatch);
    expect(segments(editor)).toEqual(['I recieved teh parcel.', 'A wich one.']);
  });

  it('keeps touching corrections intact when one inserts at the next passage boundary', () => {
    const editor = editorWith(doc(paragraph(text('I bought two apple; then left.'))));
    const pending = [correction(editor, 0, 'apple', 'apples'), correction(editor, 0, ';', ',')];
    const edit = correctionsTransaction(editor.state, pending);
    expect(edit?.applied).toEqual([true, true]);
    if (edit) editor.view.dispatch(edit.transaction);
    expect(segments(editor)).toEqual(['I bought two apples, then left.']);
    undo(editor.state, editor.view.dispatch);
    expect(segments(editor)).toEqual(['I bought two apple; then left.']);
  });
});
