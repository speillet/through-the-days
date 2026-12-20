// Actual native IPC/SQLite, disposable data and guarded synthetic provider only.
(() => {
  const state = (window.__ttdSmoke = {
    done: false,
    scenario: "local-reviewed-topic-recall",
  });
  const invoke = (command, args = {}) =>
    window.__TAURI_INTERNALS__.invoke(command, args);
  const WRITING =
    "Synthetic semantic smoke: I replayed a fictional meeting much less today 🌱.";
  const text = (el) => (el?.textContent ?? "").replace(/\s+/g, " ").trim();
  async function waitFor(probe, label) {
    for (let i = 0; i < 200; i++) {
      const value = probe();
      if (value) return value;
      await new Promise((r) => setTimeout(r, 100));
    }
    throw new Error("Timed out waiting for " + label);
  }
  let credential = false;
  (async () => {
    try {
      state.phase = "prepare explicitly reviewed synthetic history";
      await invoke("save_openai_key", {
        key: "sk-" + "synthetic-smoke-recall-00000000000000",
      });
      credential = true;
      const current = await invoke("openai_status"),
        model = current.selectedModel ?? current.models[0]?.id;
      await invoke("select_openai_model", { model });
      const keyword = (
        await invoke("save_keyword", {
          revision: 0,
          keyword: {
            id: crypto.randomUUID(),
            revision: 0,
            term: "rumination",
            forms: [],
            caseSensitive: false,
            hidden: false,
            tagId: null,
          },
        })
      ).keywords[0];
      const source = await invoke("save_entry", {
        entry: {
          id: crypto.randomUUID(),
          date: new Date().toISOString().slice(0, 10),
          slot: "morning",
          revision: 0,
          title: "",
          mood: null,
          energy: null,
          pride: null,
          progress: null,
          createdTimeZone: "Europe/Paris",
          includeInInsights: true,
          document: {
            type: "doc",
            content: [
              { type: "paragraph", content: [{ type: "text", text: WRITING }] },
            ],
          },
        },
      });
      const query = {
        keywordId: keyword.id,
        from: source.date,
        to: source.date,
        slot: null,
      };
      const preview = await invoke("prepare_semantic_topics", {
        model,
        selection: {
          keywordId: keyword.id,
          keywordRevision: keyword.revision,
          from: source.date,
          to: source.date,
          fields: [
            { entryId: source.id, revision: source.revision, field: "writing" },
          ],
        },
      });
      const result = await invoke("send_semantic_topics", { id: preview.id });
      const saved = await invoke("save_semantic_topics", {
        id: preview.id,
        operationId: crypto.randomUUID(),
      });
      if ((await invoke("recall_topic", { query })).excerpts.length)
        throw new Error("Unreviewed result became accepted evidence");
      await invoke("review_semantic_match", {
        id: saved.run.id,
        revision: saved.run.revision,
        passageId: result.output.matches[0].passageId,
        review: "accepted",
      });
      await invoke("remove_openai_key");
      credential = false;
      const original = await invoke("list_entries"),
        library = await invoke("get_keyword_library"),
        runs = await invoke("get_semantic_runs", { keywordId: keyword.id });
      state.phase = "recall accepted evidence without a provider or write";
      if ((await invoke("semantic_topic_status")).ready)
        throw new Error("Synthetic provider still connected");
      const report = await invoke("recall_topic", { query });
      if (
        report.excerpts.length !== 1 ||
        report.excerpts[0].quote !== WRITING ||
        report.excerpts[0].analyses[0].review !== "accepted" ||
        report.coverage.selectedFields !== 1
      )
        throw new Error("Reviewed evidence or coverage changed");
      if (
        JSON.stringify(await invoke("list_entries")) !==
          JSON.stringify(original) ||
        JSON.stringify(await invoke("get_keyword_library")) !==
          JSON.stringify(library) ||
        JSON.stringify(
          await invoke("get_semantic_runs", { keywordId: keyword.id }),
        ) !== JSON.stringify(runs)
      )
        throw new Error("Local recall changed its authorities");
      state.phase = "open actual local retrieval interface";
      (
        await waitFor(
          () =>
            [
              ...document.querySelectorAll('nav[aria-label="Main"] button'),
            ].find((el) => text(el) === "Looking Back"),
          "Looking Back navigation",
        )
      ).click();
      (
        await waitFor(
          () =>
            [...document.querySelectorAll("summary")].find(
              (el) => text(el) === "Find by reviewed topic",
            ),
          "local topic disclosure",
        )
      ).click();
      const select = await waitFor(() => {
        const el = document.querySelector(
          '[aria-label="Saved reviewed topic"]',
        );
        return el && [...el.options].some((o) => o.value === keyword.id)
          ? el
          : null;
      }, "saved topic option");
      select.value = keyword.id;
      select.dispatchEvent(new Event("change", { bubbles: true }));
      (
        await waitFor(
          () =>
            [...document.querySelectorAll("button")].find(
              (el) => text(el) === "Find reviewed passages" && !el.disabled,
            ),
          "enabled local recall",
        )
      ).click();
      await waitFor(
        () =>
          text(
            document.querySelector(
              '[aria-label="Reviewed topic passages"] blockquote',
            ),
          ) === WRITING,
        "native original quotation",
      );
      state.phase = "revoke original source";
      await invoke("save_entry", {
        entry: { ...source, includeInInsights: false },
      });
      const revoked = await invoke("recall_topic", { query });
      if (revoked.excerpts.length || revoked.coverage.unavailableAnalyses !== 1)
        throw new Error("Revoked source still available");
      Object.assign(state, {
        ok: true,
        acceptedOnly: true,
        noProviderDuringRecall: true,
        originalUnchanged: true,
        runHistoryUnchanged: true,
        sourceRevocation: true,
        nativeInterface: true,
        syntheticSetupRequests: 1,
      });
    } catch (error) {
      Object.assign(state, { ok: false, error: error?.code ?? String(error) });
    } finally {
      if (credential) {
        try {
          await invoke("remove_openai_key");
        } catch {
          state.ok = false;
        }
      }
      state.done = true;
    }
  })();
})();
