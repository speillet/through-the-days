// Second launch of the optional synthetic live check, after its credential is removed.
(() => {
  const state = (window.__ttdSmoke = { done: false, scenario: 'journal-practice-keyless-reopen' });
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  const pause = ms => new Promise(resolve => setTimeout(resolve, ms));
  const text = el => (el?.textContent ?? '').replace(/\s+/g, ' ').trim();
  const button = name => [...document.querySelectorAll('button')].find(el => text(el) === name);
  async function waitFor(probe) {
    for (let i=0;i<200;i++) { const result=probe();if(result)return result;await pause(100); }
    throw new Error('Native practice view did not reopen');
  }
  (async () => {
    try {
      await waitFor(() => button('CBT & ACT Exercises'));
      if ((await invoke('cbt_analysis_status')).ready) throw new Error('Test provider was not removed');
      const path = (await invoke('cbt_practices')).find(p => p.target === 'My independently chosen fictional reflection target.');
      if (!path || path.notes !== 'My fictional review note survives offline.' || path.analysis !== null) throw new Error('Authored continuity changed');
      const attempts = await invoke('cbt_practice_attempts', { id: path.id });
      if (attempts.length!==2 || !attempts.some(a => a.session?.answers[0].text === 'An independently entered fictional native situation.') || !attempts.some(a => a.plan?.outcome==='notYet')) throw new Error('Separate attempts did not recover');
      button('CBT & ACT Exercises').click();
      (await waitFor(() => button('Practice paths'))).click();
      (await waitFor(() => button('Open practice path'))).click();
      await waitFor(() => [...document.querySelectorAll('textarea')].some(el => el.value === path.notes));
      Object.assign(state,{done:true,ok:true,withoutProvider:true,authoredNotes:true,separateAttempts:true});
    } catch (error) { Object.assign(state,{done:true,ok:false,error:String(error)}); }
  })();
})();
