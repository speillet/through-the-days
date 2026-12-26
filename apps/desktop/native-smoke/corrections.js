// The debug fixture uses an in-memory key and accepts only this synthetic input.
(() => {
  const state = (window.__ttdSmoke = { done: false, scenario: 'openai-corrections' });
  const invoke = (command, args = {}) => window.__TAURI_INTERNALS__.invoke(command, args);
  (async () => {
    try {
      const worksheet = await invoke('save_openai_key', { key: 'sk-' + 'synthetic-smoke-corrections' });
      const status = await invoke('openai_correction_status');
      const model = 'synthetic-proofreader';
      if (status.ready || status.models.length !== 1 || status.models[0].id !== model) {
        throw new Error('Correction model choices included an untested model');
      }
      await invoke('select_openai_correction_model', { model });
      if ((await invoke('openai_status')).selectedModel !== worksheet.selectedModel) {
        throw new Error('Correction choice changed the worksheet model');
      }
      for (const surface of ['todayWriting', 'weeklyNotes', 'cbtAnswer']) {
        const request = { model, surface, segments: ['Synthetic smoke 🌿 teh parcel.'] };
        const result = await invoke('request_openai_corrections', { request });
        const fix = result.corrections[0];
        if (
          result.corrections.length !== 1 ||
          request.segments[0].slice(fix.start, fix.end) !== 'teh' ||
          fix.replacement !== 'the'
        )
          throw new Error('Invalid synthetic correction');
        await invoke('finish_openai_corrections', { requestId: result.requestId, accepted: 1 });
      }
      await invoke('remove_openai_key');
      if ((await invoke('openai_correction_status')).ready)
        throw new Error('Key removal left corrections enabled');
      Object.assign(state, { ok: true, surfaces: 3, independentChoice: true, keyRemoved: true });
    } catch (error) {
      Object.assign(state, { ok: false, error: error?.code ?? String(error) });
    } finally {
      state.done = true;
    }
  })();
})();
