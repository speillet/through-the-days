import { act, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ApiProvider, isCommandError, isTauri, toCommandError, UNKNOWN_ERROR_MESSAGE, useApi } from './client';
import { createTestApi } from '../test/render';

afterEach(() => {
  delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
});

describe('command errors', () => {
  it('keeps a native command error’s code and English message', () => {
    const error = { code: 'occupied', message: 'This date and slot already contain an entry. Choose a free slot.' };
    expect(toCommandError(error)).toEqual(error);
    expect(isCommandError(error)).toBe(true);
  });

  it('replaces anything else with a generic English message that leaks no details', () => {
    expect(toCommandError('invalid args `entry` for command `save_entry`')).toEqual({
      code: 'unknown',
      message: UNKNOWN_ERROR_MESSAGE,
    });
    expect(toCommandError(new Error('Synthetic stack trace'))).toEqual({ code: 'unknown', message: UNKNOWN_ERROR_MESSAGE });
    expect(toCommandError({ code: 'madeUp', message: 'Nope' }).code).toBe('unknown');
    expect(toCommandError({ code: 'storage', message: '' }).code).toBe('unknown');
    expect(toCommandError(null).code).toBe('unknown');
  });
});

describe('environment detection', () => {
  it('detects the Tauri webview by its internals object', () => {
    expect(isTauri()).toBe(false);
    (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {};
    expect(isTauri()).toBe(true);
  });
});

describe('ApiProvider', () => {
  it('notifies local semantic readers only after a saved analysis deletion succeeds', async () => {
    const api=createTestApi(),user=userEvent.setup();
    let finish!:()=>void;
    const deletion=vi.spyOn(api,'deleteSemanticRun').mockImplementationOnce(()=>new Promise<void>(resolve=>{finish=resolve;})).mockRejectedValueOnce({code:'storage',message:'Synthetic failed deletion.'});
    const changed=vi.fn();window.addEventListener('semantic-topics-changed',changed);
    function DeleteProbe(){const port=useApi();return <><button onClick={()=>void port.deleteSemanticRun('synthetic-id',1).catch(()=>{})}>Delete saved analysis</button><button onClick={()=>void port.topicRecallOptions()}>Read saved topics</button></>;}
    try {
      render(<ApiProvider api={api}><DeleteProbe/></ApiProvider>);
      await user.click(screen.getByRole('button',{name:'Read saved topics'}));
      expect(changed).not.toHaveBeenCalled();
      await user.click(screen.getByRole('button',{name:'Delete saved analysis'}));
      expect(changed).not.toHaveBeenCalled();
      await act(async()=>{finish();});
      expect(changed).toHaveBeenCalledTimes(1);
      await user.click(screen.getByRole('button',{name:'Delete saved analysis'}));
      expect(deletion).toHaveBeenCalledTimes(2);expect(changed).toHaveBeenCalledTimes(1);
    } finally {window.removeEventListener('semantic-topics-changed',changed);}
  });
  function Probe() {
    const api = useApi();
    return <p>{typeof api.saveEntry === 'function' ? 'Journal available' : 'Missing'}</p>;
  }

  it('provides the journal API to descendants', () => {
    render(
      <ApiProvider api={createTestApi()}>
        <Probe />
      </ApiProvider>,
    );
    expect(screen.getByText('Journal available')).toBeInTheDocument();
  });

  it('fails loudly when used outside the provider', () => {
    expect(() => render(<Probe />)).toThrow('useApi must be used inside <ApiProvider>.');
  });
});
