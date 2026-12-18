// Native CBT creation/recovery over the same throwaway journal as the journal smoke checks.
(() => {
  // Multilingual fixture: this is a synthetic worksheet answer.
  const ANSWER = 'A fictional native CBT situation. 日本語';
  const STEP = 'A fictional five-minute outline.';
  const state = (window.__ttdSmoke = { done: false, scenario: 'cbt' });
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const text = (element) => (element?.textContent ?? '').replace(/\s+/g, ' ').trim();
  const button = (name) => [...document.querySelectorAll('button')].find((element) => text(element) === name || element.getAttribute('aria-label') === name);
  const field = (name) => [...document.querySelectorAll('input,textarea')].find((element) => [...(element.labels ?? [])].some((label) => text(label) === name));
  async function waitFor(probe, label) {
    for (let attempt = 0; attempt < 200; attempt++) { const result = probe(); if (result) return result; await sleep(100); }
    throw new Error(`Timed out waiting for ${label}`);
  }
  function fill(element, value) {
    Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set.call(element, value);
    element.dispatchEvent(new Event('input', { bubbles: true }));
  }
  (async () => {
    try {
      (await waitFor(() => button('CBT & ACT Exercises'), 'CBT navigation')).click();
      await waitFor(() => text(document.querySelector('h1')) === 'CBT & ACT Exercises', 'CBT heading');
      await waitFor(() => !text(document.body).includes('Opening your exercises…'), 'loaded exercises');
      const recovery = !!button('Resume thought record');
      (await waitFor(() => button(recovery ? 'Resume thought record' : 'New thought record'), 'thought record')).click();
      if (recovery) {
        await waitFor(() => field('Your answer')?.value === 'A fictional native feeling.', 'resumed stage');
        await waitFor(() => button('Undo answer edit')?.disabled, 'fresh answer history after restart');
        (await waitFor(() => button('Previous'), 'previous stage')).click();
        await waitFor(() => field('Your answer')?.value === ANSWER, 'exact recovered answer');
      } else {
        const answerField = await waitFor(() => field('Your answer'), 'answer');
        fill(answerField, ANSWER);
        await waitFor(() => button('Undo answer edit') && !button('Undo answer edit').disabled, 'answer undo');
        button('Undo answer edit').click();
        await waitFor(() => answerField.value === '', 'one-step answer undo');
        button('Redo answer edit').click();
        await waitFor(() => answerField.value === ANSWER, 'answer redo');
        if (button('Check spelling and grammar')) throw new Error('An unevaluated correction action appeared.');
        await sleep(100); button('Next').click();
        await waitFor(() => [...document.querySelectorAll('h2')].some((h) => text(h).startsWith('What emotions')), 'next stage');
        await waitFor(() => button('Undo answer edit')?.disabled, 'separate stage history');
        fill(field('Your answer'), 'A fictional native feeling.'); await sleep(100);
      }
      button('Pause').click(); await waitFor(() => button('Resume thought record'), 'saved paused record');
      if (!recovery) {
        button('New small action').click();
        fill(await waitFor(() => field('What small step would you like to try?'), 'plan step'), STEP);
        await sleep(100); button('Save and return to exercises').click();
        await waitFor(() => button('Review small action'), 'saved plan');
        await waitFor(() => text(document.body).includes('Not reviewed'), 'no invented outcome');
      } else {
        button('Small actions').click(); (await waitFor(() => button('Review small action'), 'recovered action in list')).click();
        await waitFor(() => field('What small step would you like to try?')?.value === STEP, 'recovered plan');
        const select = [...document.querySelectorAll('select')].find((element) => [...element.options].some((option) => option.value === 'notYet'));
        Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set.call(select, 'notYet');
        select.dispatchEvent(new Event('change', { bubbles: true })); await sleep(100);
        button('Save and return to exercises').click(); await waitFor(() => text(document.body).includes('Not yet'), 'explicit neutral review');
      }
      Object.assign(state, { done: true, ok: true, recovery, worksheet: true, actionPlan: true, answerHistory: true, correctionsGate: true });
    } catch (error) { Object.assign(state, { done: true, ok: false, error: String(error), visibleText: text(document.body).slice(0, 700) }); }
  })();
})();
