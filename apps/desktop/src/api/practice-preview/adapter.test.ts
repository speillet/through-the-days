import { describe, expect, it, vi } from "vitest";
import {
  createMemoryApi,
  createMemoryStorage,
  MEMORY_STORAGE_KEY,
} from "../memory";
import type { CbtAnalysisOutput } from "../practice-types";
import { newDraft } from "../../domain/entry";

const NOW = new Date("2026-12-03T10:00:00Z");
const PASSPHRASE = "Synthetic retry recovery passphrase.";
const request = () => ({
  operationId: crypto.randomUUID(),
  target: "A fictional private reflection target.",
  date: "2026-12-03",
  exercise: "actValuesAction" as const,
});
function setup() {
  const storage = createMemoryStorage();
  let now = NOW;
  const api = createMemoryApi({ storage, now: () => now });
  return {
    api,
    storage,
    setNow: (value: Date) => {
      now = value;
    },
    reopen: () => createMemoryApi({ storage, now: () => now }),
  };
}

describe("practice creation identity and non-content retry ledgers", () => {
  it("recovers a lost creation acknowledgement without creating another path or first exercise", async () => {
    const { api } = setup();
    const start = request(),
      create = api.createCbtPractice;
    let loseReply = true;
    vi.spyOn(api, "createCbtPractice").mockImplementation(async (input) => {
      const created = await create(input);
      if (loseReply) {
        loseReply = false;
        throw {
          code: "storage",
          message: "Synthetic lost path acknowledgement.",
        };
      }
      return created;
    });
    await expect(api.createCbtPractice(start)).rejects.toMatchObject({
      code: "storage",
    });
    const [persisted] = await api.cbtPractices(),
      [exercise] = await api.guidedExercises();
    const replay = await api.createCbtPractice(start);
    expect(replay.practice).toEqual(persisted);
    expect(replay.attempt.guided).toEqual(exercise);
    expect(await api.cbtPractices()).toHaveLength(1);
    expect(await api.guidedExercises()).toHaveLength(1);
    expect(await api.cbtPracticeHistory(persisted.id)).toHaveLength(1);
  });
  it("rejects changed creation payloads but replays an unchanged request using current edited records", async () => {
    const { api, reopen } = setup();
    const start = request();
    const created = await api.createCbtPractice(start);
    for (const changed of [
      { ...start, target: "A changed fictional target." },
      { ...start, date: "2026-12-04" },
      { ...start, exercise: "actDefusion" as const },
    ])
      await expect(api.createCbtPractice(changed)).rejects.toMatchObject({
        code: "conflict",
      });
    const path = await api.saveCbtPractice({
      ...created.practice,
      target: "The person edited the target later.",
      notes: "A fictional later review.",
      exercise: "actAcceptance",
    });
    const guided = await api.saveGuidedExercise({
      ...created.attempt.guided!,
      answers: {
        ...created.attempt.guided!.answers,
        value: "A fictional personally chosen direction.",
      },
    });
    const replay = await reopen().createCbtPractice(start);
    expect(replay.practice).toEqual(path);
    expect(replay.attempt.guided).toEqual(guided);
    expect(await api.cbtPractices()).toHaveLength(1);
    expect(await api.guidedExercises()).toEqual([guided]);
  });

  it("rejects a creation retry whose retained analysis differs from the original acknowledgement", async () => {
    const storage = createMemoryStorage();
    const response: CbtAnalysisOutput = {
      acuteSupport: false,
      stance: "explore",
      hypotheses: [
        {
          kind: "actExperience",
          recurring: false,
          evidence: [
            {
              source: "source-1",
              quote: "A fictional account of an unfinished task.",
            },
          ],
          qualifying: [],
          cycle: {
            situation: null,
            thought: null,
            feeling: null,
            response: null,
            shortTerm: null,
            longerTerm: null,
          },
          exercises: ["actValuesAction"],
        },
      ],
    };
    const api = createMemoryApi({
      storage,
      now: () => NOW,
      journalAnalysis: {
        model: "synthetic-act-model",
        respond: async () => response,
      },
    });
    const source = await api.saveEntry({
      ...newDraft("2026-12-03", "morning", "Europe/Paris"),
      document: {
        type: "doc",
        content: [
          {
            type: "paragraph",
            content: [
              {
                type: "text",
                text: "A fictional account of an unfinished task.",
              },
            ],
          },
        ],
      },
    });
    const start = request();
    const manual = await api.createCbtPractice(start);
    const preview = await api.prepareCbtJournalAnalysis(
      "synthetic-act-model",
      [{ entryId: source.id, revision: source.revision, field: "writing" }],
      "act",
    );
    const result = await api.sendCbtJournalAnalysis(preview.id);
    await expect(
      api.acceptCbtJournalAnalysis({ ...start, id: result.id, candidate: 0 }),
    ).rejects.toMatchObject({ code: "conflict" });
    expect(await api.cbtPractice(manual.practice.id)).toEqual(manual.practice);
    expect(await api.guidedExercises()).toEqual([manual.attempt.guided]);
  });

  it.each(["permanent deletion", "expired trash"] as const)(
    "keeps only opaque creation IDs after %s and refuses resurrection after backup recovery",
    async (mode) => {
      const { api, storage, setNow, reopen } = setup();
      const start = request();
      const created = await api.createCbtPractice(start);
      await api.trashCbtPractice(
        created.practice.id,
        created.practice.revision,
      );
      if (mode === "permanent deletion")
        await api.deleteCbtPracticePermanently(created.practice.id);
      else {
        setNow(new Date(NOW.getTime() + 30 * 86_400_000));
        await api.purgeExpiredTrash();
      }
      expect(await api.guidedExercises()).toEqual([created.attempt.guided]);
      const before = await api.guidedExercises();
      await expect(reopen().createCbtPractice(start)).rejects.toMatchObject({
        code: "notFound",
      });
      await expect(
        api.createCbtPractice({
          ...start,
          target: "A changed target.",
          date: "2026-12-04",
          exercise: "actDefusion",
        }),
      ).rejects.toMatchObject({ code: "notFound" });
      expect(await api.guidedExercises()).toEqual(before);
      await api.trashGuidedExercise(
        created.attempt.guided!.id,
        created.attempt.guided!.revision,
      );
      await api.deleteGuidedExercise(created.attempt.guided!.id);
      const raw = JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!);
      expect(raw.journal.cbtPracticeCreationIds).toEqual([start.operationId]);
      expect(raw.journal.cbtPractices).toEqual([]);
      expect(raw.journal.cbtPracticeHistory).toEqual({});
      expect(raw.journal.cbtPracticeOperations).toEqual([]);
      expect(JSON.stringify(raw.journal)).not.toContain(start.target);
      await api.chooseBackupFolder();
      await api.setBackupPassphrase(PASSPHRASE, false);
      await api.backupNow();
      const backup = (await api.listBackups())[0];
      await api.createCbtPractice({
        ...request(),
        target: "Another fictional path after the backup.",
      });
      await api.restoreBackup(
        { kind: "registered", name: backup.name },
        PASSPHRASE,
      );
      await expect(reopen().createCbtPractice(start)).rejects.toMatchObject({
        code: "notFound",
      });
      expect(await api.cbtPractices()).toEqual([]);
      expect(await api.guidedExercises()).toEqual([]);
      await api.eraseAppData("ERASE");
      const fresh = await api.createCbtPractice(start);
      expect(fresh.practice.id).not.toBe(created.practice.id);
    },
  );

  it("normalizes an older preview snapshot from its original history rather than a mutable current target", async () => {
    const { api, storage, reopen } = setup();
    const start = request();
    const created = await api.createCbtPractice(start);
    const edited = await api.saveCbtPractice({
      ...created.practice,
      target: "A later changed fictional target.",
      exercise: "actDefusion",
    });
    const stored = JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!);
    delete stored.journal.cbtPracticeCreationIds;
    delete stored.journal.cbtPracticeOperations;
    stored.journal.cbtPractices[0].start = {
      target: "An obsolete duplicate that should not be retained.",
      date: start.date,
      exercise: start.exercise,
    };
    storage.setItem(MEMORY_STORAGE_KEY, JSON.stringify(stored));
    const replay = await reopen().createCbtPractice(start);
    expect(replay.practice).toEqual(edited);
    expect(replay.attempt.guided).toEqual(created.attempt.guided);
    const normalized = JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!);
    expect(normalized.journal.cbtPracticeCreationIds).toEqual([
      start.operationId,
    ]);
    expect(normalized.journal.cbtPractices[0]).not.toHaveProperty("start");
    await expect(
      api.createCbtPractice({ ...start, target: edited.target }),
    ).rejects.toMatchObject({ code: "conflict" });
  });

  it("refuses malformed restored creation IDs before replacing the current journal", async () => {
    const { api, storage } = setup();
    const created = await api.createCbtPractice(request());
    await api.chooseBackupFolder();
    await api.setBackupPassphrase(PASSPHRASE, false);
    await api.backupNow();
    const backup = (await api.listBackups())[0];
    const stored = JSON.parse(storage.getItem(MEMORY_STORAGE_KEY)!);
    stored.folder.find(
      (item: { name: string }) => item.name === backup.name,
    ).snapshot.cbtPracticeCreationIds = ["not-an-operation-uuid"];
    storage.setItem(MEMORY_STORAGE_KEY, JSON.stringify(stored));
    await expect(
      api.restoreBackup({ kind: "registered", name: backup.name }, PASSPHRASE),
    ).rejects.toMatchObject({ code: "restore" });
    expect(await api.cbtPractice(created.practice.id)).toEqual(
      created.practice,
    );
  });
});
