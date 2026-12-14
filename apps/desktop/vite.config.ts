import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';
import { fileURLToPath } from 'node:url';

// Tauri loads the development server from a fixed local port (tauri.conf.json devUrl).
export default defineConfig(({ mode }) => ({
  input:
    mode === 'e2e'
      ? {
          main: fileURLToPath(new URL('./index.html', import.meta.url)),
          practice: fileURLToPath(new URL('./e2e/practice-harness.html', import.meta.url)),
          questions: fileURLToPath(new URL('./e2e/question-harness.html', import.meta.url)),
        }
      : undefined,
  plugins: [react()],
  server: {
    host: '127.0.0.1',
    port: 1420,
    strictPort: true,
    // Native sources rebuild through Cargo; reloading the interface for them only loses state.
    watch: { ignored: ['**/src-tauri/**'] },
  },
  clearScreen: false,
  build: { target: 'safari16' },
}));
