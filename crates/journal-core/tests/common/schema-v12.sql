-- Frozen schema from main 9e3f95c, before journal question records.

    CREATE TABLE journal_entries (
        id TEXT PRIMARY KEY,
        entry_date TEXT NOT NULL,
        slot TEXT NOT NULL CHECK(slot IN ('morning','evening')),
        revision INTEGER NOT NULL CHECK(revision > 0),
        payload TEXT NOT NULL CHECK(json_valid(payload)),
        trashed_at INTEGER NULL
    );
    CREATE UNIQUE INDEX active_slot ON journal_entries(entry_date, slot) WHERE trashed_at IS NULL;
    CREATE TABLE preferences (key TEXT PRIMARY KEY, value TEXT NOT NULL);
    CREATE TABLE weekly_reviews (week_start TEXT PRIMARY KEY, payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE timeline_milestones (id TEXT PRIMARY KEY, payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE cbt_sessions (id TEXT PRIMARY KEY, payload TEXT NOT NULL CHECK(json_valid(payload)), trashed_at INTEGER NULL);
    CREATE TABLE cbt_session_history (session_id TEXT NOT NULL REFERENCES cbt_sessions(id) ON DELETE CASCADE, revision INTEGER NOT NULL CHECK(revision>0), payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(session_id,revision));
    CREATE TABLE cbt_action_plans (id TEXT PRIMARY KEY, payload TEXT NOT NULL CHECK(json_valid(payload)), trashed_at INTEGER NULL);
    CREATE TABLE cbt_plan_history (plan_id TEXT NOT NULL REFERENCES cbt_action_plans(id) ON DELETE CASCADE, revision INTEGER NOT NULL CHECK(revision>0), payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(plan_id,revision));

    CREATE TABLE cbt_practice_creation_ids (operation_id TEXT PRIMARY KEY);
    CREATE TABLE guided_exercise_ids (id TEXT PRIMARY KEY);
    CREATE TABLE guided_exercises (id TEXT PRIMARY KEY REFERENCES guided_exercise_ids(id), payload TEXT NOT NULL CHECK(json_valid(payload)), trashed_at INTEGER NULL);
    CREATE TABLE guided_exercise_history (exercise_id TEXT NOT NULL REFERENCES guided_exercises(id) ON DELETE CASCADE, revision INTEGER NOT NULL CHECK(revision>0), payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(exercise_id,revision));
    CREATE TABLE guided_plan_operations (operation_id TEXT PRIMARY KEY, guided_id TEXT NOT NULL REFERENCES guided_exercises(id) ON DELETE CASCADE, plan_id TEXT NOT NULL UNIQUE, guided_revision INTEGER NOT NULL CHECK(guided_revision>0), request_fingerprint TEXT NOT NULL);

    CREATE TABLE cbt_practice_paths (id TEXT PRIMARY KEY, operation_id TEXT NOT NULL UNIQUE, payload TEXT NOT NULL CHECK(json_valid(payload)), trashed_at INTEGER NULL);
    CREATE TABLE cbt_practice_history (practice_id TEXT NOT NULL REFERENCES cbt_practice_paths(id) ON DELETE CASCADE, revision INTEGER NOT NULL CHECK(revision>0), payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(practice_id,revision));
    CREATE TABLE cbt_practice_operations (operation_id TEXT PRIMARY KEY, practice_id TEXT NOT NULL REFERENCES cbt_practice_paths(id) ON DELETE CASCADE, record_id TEXT NOT NULL, exercise TEXT NOT NULL CHECK(exercise IN ('thoughtRecord','smallAction','problemSolving','actDefusion','actPresentMoment','actAcceptance','actValuesAction')), attempt_date TEXT NOT NULL);
    CREATE TABLE cbt_practice_links (operation_id TEXT PRIMARY KEY, practice_id TEXT NOT NULL REFERENCES cbt_practice_paths(id) ON DELETE CASCADE, session_id TEXT UNIQUE REFERENCES cbt_sessions(id) ON DELETE CASCADE, plan_id TEXT UNIQUE REFERENCES cbt_action_plans(id) ON DELETE CASCADE, guided_id TEXT UNIQUE REFERENCES guided_exercises(id) ON DELETE CASCADE, CHECK((session_id IS NOT NULL)+(plan_id IS NOT NULL)+(guided_id IS NOT NULL)=1));
    CREATE TABLE tag_library (id INTEGER PRIMARY KEY CHECK(id=1), payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE keyword_library (id INTEGER PRIMARY KEY CHECK(id=1), payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE goal_ids (id TEXT PRIMARY KEY);
    CREATE TABLE goals (id TEXT PRIMARY KEY REFERENCES goal_ids(id), payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE semantic_ids (id TEXT PRIMARY KEY);
    CREATE TABLE semantic_runs (id TEXT PRIMARY KEY REFERENCES semantic_ids(id), keyword_id TEXT NOT NULL, payload TEXT NOT NULL CHECK(json_valid(payload)));
    CREATE TABLE memory_ids (id TEXT PRIMARY KEY, creation_hash TEXT NOT NULL);
    CREATE TABLE memory_cards (id TEXT PRIMARY KEY REFERENCES memory_ids(id), payload TEXT NOT NULL CHECK(json_valid(payload)));
    PRAGMA user_version=12;
