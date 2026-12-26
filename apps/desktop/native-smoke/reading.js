// Native reading journey over the throwaway SQLite journal created by write.js.
(() => {
  const WRITING = 'Synthetic native smoke entry. Multilingual fixture: une journée paisible 🌿';
  const NOTES = 'Synthetic native weekly reflection to restore.';
  const MILESTONE = 'Synthetic native milestone';
  const state = (window.__ttdSmoke = { done: false, scenario: 'reading' });
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const text = (element) => (element?.textContent ?? '').replace(/\s+/g, ' ').trim();
  async function waitFor(probe, label) {
    for (let attempt = 0; attempt < 200; attempt++) {
      const result = probe();
      if (result) return result;
      await sleep(100);
    }
    throw new Error(`Timed out waiting for ${label}`);
  }
  const button = (name) => [...document.querySelectorAll('button')].find((element) => text(element) === name || element.getAttribute('aria-label') === name);
  const field = (name) => [...document.querySelectorAll('input,textarea')].find((element) => [...(element.labels ?? [])].some((label) => text(label) === name));
  function fill(element, value) {
    const prototype = element instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(prototype, 'value').set.call(element, value);
    element.dispatchEvent(new Event('input', { bubbles: true }));
  }
  async function open(name) {
    (await waitFor(() => button(name), name)).click();
    await waitFor(() => name === 'Today' ? text(document.querySelector('h1')).endsWith('Today') : text(document.querySelector('h1')) === name, `${name} heading`);
  }
  (async () => {
    try {
      await waitFor(() => document.querySelector('nav[aria-label="Main"]'), 'navigation');
      await open('Calendar');
      (await waitFor(() => button('Read Morning in Book View'), 'Morning source')).click();
      await waitFor(() => text(document.querySelector('.book-page article')).includes(WRITING), 'complete saved writing');
      await waitFor(() => text(document.querySelector('.book-page article')).includes('Energy 3/10'), 'saved Book check-in');
      (await waitFor(() => document.querySelector('.entry-tags > summary'), 'tag disclosure')).click();
      fill(await waitFor(() => field('Find or create a tag'), 'tag input'), 'Synthetic reading topic');
      (await waitFor(() => {
        const create = button('Create and add tag');
        return create && !create.disabled ? create : null;
      }, 'enabled tag creation')).click();
      await waitFor(() => button('Remove Synthetic reading topic from this entry'), 'acknowledged native tag');
      await open('Keywords & Tags');
      fill(await waitFor(() => field('Word or phrase'), 'keyword input'), 'synthetic');
      (await waitFor(() => { const save = button('Save to keyword list'); return save && !save.disabled ? save : null; }, 'keyword definition')).click();
      fill(await waitFor(() => field('Approved related forms, one per line'), 'approved family'), 'native');
      await sleep(100);
      (await waitFor(() => button('Save approved terms'), 'save approved terms')).click();
      const method = await waitFor(() => [...document.querySelectorAll('select')].find((element) => [...(element.labels ?? [])].some((label) => text(label).startsWith('Counting method'))), 'method choice');
      method.value = 'lexicalFamily'; method.dispatchEvent(new Event('change', { bubbles: true }));
      await sleep(100);
      (await waitFor(() => button('Analyse locally'), 'local analysis')).click();
      await waitFor(() => document.querySelectorAll('[aria-label="Keyword results"] mark').length === 2, 'separate native family counts');
      await open('Goals & Counters');
      (await waitFor(() => button('New goal'), 'goal creation')).click();
      fill(await waitFor(() => field('Goal title'), 'goal title'), 'Synthetic native goal');
      (await waitFor(() => field('Today'), 'pin goal to Today')).click();
      (await waitFor(() => { const save=button('Save goal'); return save && !save.disabled ? save : null; }, 'goal save')).click();
      await waitFor(() => [...document.querySelectorAll('.goal-card')].some(card => text(card).includes('Synthetic native goal')), 'native goal');
      (await waitFor(() => button('Log an urge'), 'explicit urge')).click();
      (await waitFor(() => button('Save event'), 'urge save')).click();
      await waitFor(() => !document.querySelector('[role="dialog"]'), 'saved urge');
      await open('Today');
      await waitFor(() => text(document.querySelector('[aria-label="Pinned goals"]')).includes('Synthetic native goal'), 'pinned native goal');
      await open('Settings');
      const gentle = await waitFor(() => [...document.querySelectorAll('input[role="switch"]')].find(input => [...input.labels].some(label => text(label)==='Gentle view')), 'Gentle view switch');
      gentle.click(); await waitFor(() => gentle.checked, 'saved Gentle preference');
      await open('Today');
      await waitFor(() => text(document.body).includes('Gentle view is on') && !document.querySelector('[aria-label="Pinned goals"]'), 'hidden native goal summary');
      await open('Goals & Counters');
      await waitFor(() => text(document.body).includes('Gentle view keeps goal progress') && !document.querySelector('.goal-progress') && !button('Record a lapse'), 'hidden goal progress and prompts');
      await open('Settings');
      const restoreGentle = await waitFor(() => [...document.querySelectorAll('input[role="switch"]')].find(input => [...input.labels].some(label => text(label)==='Gentle view')), 'restore Gentle switch');
      restoreGentle.click(); await waitFor(() => !restoreGentle.checked, 'restored display preference');
      await open('Trends');
      await waitFor(() => text(document.body).includes('Mean 2/10, n=1') && text(document.body).includes('Mean 3/10, n=1'), 'native descriptive report');
      (await waitFor(() => field('Logged activities'), 'optional activity series')).click();
      await waitFor(() => text(document.querySelector('.day-timeline')).includes('Activities —'), 'no reported action stays a gap');
      button('See what moved forward').click();
      await waitFor(() => text(document.querySelector('.day-timeline')).includes('Pride —') && !text(document.querySelector('.day-timeline')).includes('Mood 2/10'), 'temporary activity focus');
      button('See what moved forward').click();
      await waitFor(() => text(document.querySelector('.day-timeline')).includes('Mood 2/10'), 'restore saved measures');
      await open('Weekly Review');
      const weeklyNotes = await waitFor(() => field('Your notes'), 'weekly notes');
      fill(weeklyNotes, NOTES);
      await waitFor(() => { const undo = button('Undo notes edit'); return undo && !undo.disabled; }, 'notes undo');
      button('Undo notes edit').click();
      await waitFor(() => weeklyNotes.value === '', 'one-step notes undo');
      button('Redo notes edit').click();
      await waitFor(() => weeklyNotes.value === NOTES, 'notes redo');
      const support = await waitFor(() => [...document.querySelectorAll('summary')].find(element => text(element) === 'Human support · France'), 'local weekly support');
      if (support.parentElement.open || button('Check spelling and grammar')) throw new Error('Support opened automatically or an unevaluated correction action appeared.');
      support.click();
      await waitFor(() => support.parentElement.open, 'explicitly opened local support');
      (await waitFor(() => button('Save notes'), 'Save notes')).click();
      await waitFor(() => [...document.querySelectorAll('[role="status"]')].some((element) => text(element) === 'Saved'), 'acknowledged notes');
      (await waitFor(() => button('Recalculate local summary'), 'local summary')).click();
      await waitFor(() => text(document.querySelector('[aria-label="Optional local summary"]')).includes('1 recorded day out of 7'), 'local summary');
      await open('The Path So Far');
      await waitFor(() => text(document.body).includes(WRITING), 'timeline source');
      (await waitFor(() => button('Add milestone'), 'Add milestone')).click();
      fill(await waitFor(() => field('Title'), 'milestone title'), MILESTONE);
      await sleep(100);
      (await waitFor(() => button('Save milestone'), 'Save milestone')).click();
      await waitFor(() => [...document.querySelectorAll('h3')].some((element) => text(element) === MILESTONE), 'saved milestone');
      Object.assign(state, { done: true, ok: true, bookValues: true, manualTag: true, keywordFamily: true, gentleGoals: true, report: true, weeklyNotes: true, weeklyNotesUndoRedo: true, weeklySupportOnRequest: true, correctionsGate: true, milestone: true });
    } catch (error) {
      Object.assign(state, { done: true, ok: false, error: String(error), visibleText: text(document.body).slice(0, 600) });
    }
  })();
})();
