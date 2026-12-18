import type { CorrectionTarget, PendingCorrection } from '../corrections/target';

/** Plain weekly notes keep their existing store; this adapter owns only local edit history. */
export class NotesCorrectionTarget implements CorrectionTarget {
  private versions: string[];
  private at = 0;

  constructor(
    private read: () => string,
    private write: (text: string) => void,
    private canCorrect: () => boolean,
  ) {
    this.versions = [read()];
  }

  textSegments = () => [this.read()];
  isCurrent = (item: PendingCorrection) =>
    this.canCorrect() &&
    item.segment === 0 &&
    item.expected === this.read() &&
    this.read().slice(item.start, item.end) === item.original;

  change(text: string) {
    const current = this.read();
    if (text === current) return;
    // Loading saved notes or another external replacement never restores an old undo stack.
    if (this.versions[this.at] !== current) {
      this.versions = [current];
      this.at = 0;
    }
    this.versions = [...this.versions.slice(0, this.at + 1), text].slice(-100);
    this.at = this.versions.length - 1;
    this.write(text);
  }

  get canUndo() {
    return this.versions[this.at] === this.read() && this.at > 0;
  }
  get canRedo() {
    return this.versions[this.at] === this.read() && this.at < this.versions.length - 1;
  }
  undo = () => {
    if (!this.canUndo) return;
    this.write(this.versions[--this.at]);
  };
  redo = () => {
    if (!this.canRedo) return;
    this.write(this.versions[++this.at]);
  };

  applyCorrections(items: readonly PendingCorrection[]): boolean[] {
    const applied = items.map(this.isCurrent);
    let text = this.read();
    items
      .filter((_, index) => applied[index])
      .sort((a, b) => b.start - a.start || b.end - a.end)
      .forEach((item) => {
        text = text.slice(0, item.start) + item.replacement + text.slice(item.end);
      });
    this.change(text);
    return applied;
  }
}
