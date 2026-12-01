// Compiled only by the e2e multi-entry build. This transport never reaches a model or a key.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from '../src/App';
import { createMemoryApi } from '../src/api/memory';
import { restoreCachedAppearance } from '../src/state/appearance';
import '../src/styles/index.css';

document.documentElement.dataset.journalFixtureCalls = '0';
restoreCachedAppearance();
const api = createMemoryApi({
  journalAnalysis: {
    model: 'synthetic-journal-model',
    respond: async (manifest) => {
      document.documentElement.dataset.journalFixtureCalls = String(
        Number(document.documentElement.dataset.journalFixtureCalls) + 1,
      );
      const evidence = manifest.sources
        .filter((source) => source.field === 'writing')
        .map((source) => ({
          source: `source-${manifest.sources.indexOf(source) + 1}`,
          quote: source.text,
        }));
      return {
        acuteSupport: false,
        stance: 'explore',
        hypotheses: [
          {
            kind: 'avoidance',
            recurring: false,
            evidence,
            qualifying: [],
            cycle: {
              situation: null,
              thought: null,
              feeling: null,
              response: evidence[0],
              shortTerm: null,
              longerTerm: null,
            },
            exercises: ['smallAction', 'thoughtRecord'],
          },
        ],
      };
    },
  },
});
const root = document.getElementById('root');
if (!root) throw new Error('The synthetic test page has no root.');
createRoot(root).render(
  <StrictMode>
    <App api={api} />
  </StrictMode>,
);
