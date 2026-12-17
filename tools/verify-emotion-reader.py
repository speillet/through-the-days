#!/usr/bin/env python3
"""Probe the real previous reader and backup rollback using disposable fictional journals.

Run from any directory with Python 3 and Cargo installed. Cargo uses cached, locked
dependencies offline. Sources, binaries, journals and ciphertext live in a temporary
directory and are removed after the check; no app or personal data folder is opened.
"""

import io
import os
import argparse
import re
from contextlib import closing
from pathlib import Path
import shutil
import sqlite3
import subprocess
import tarfile
import tempfile


ROOT = Path(__file__).resolve().parents[1]
PROFILES = {
    "emotion": {"previous": "ee357c58a677e7f1075e4173630fa3d37b0126fc", "schema": 5, "fixture": "schema-v5.sql"},
    "cbt-library": {"previous": "e0d7a46b764c25d1b38456cc9fa7e5dd5cf16776", "schema": 13, "fixture": "schema-v13.sql"},
    "act": {"previous": "7367505efb933b097f0082aaf1b4296cd091d2a0", "schema": 6, "fixture": "schema-v6.sql"},
}
# Public synthetic test passphrase, deliberately unrelated to any app credential.
PASSPHRASE = "Fictional reader probe passphrase"
DRIVER = r'''
use journal_core::{Entry, Error, Journal, Slot, list_backups, schema_version, verify_backup};
use std::{env, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let mode = &args[1];
    let path = Path::new(&args[2]);
    let folder = Path::new(&args[3]);
    let passphrase = &args[4];
    match mode.as_str() {
        "baseline" => {
            let journal = Journal::open(path)?;
            assert_eq!(schema_version(path)?, Some(__OLD_SCHEMA__));
            journal.list()?;
            journal.trash_items()?;
            journal.cbt_sessions()?;
            journal.cbt_action_plans()?;
            journal.cbt_practices()?;
        }
        "upgrade" => {
            assert_eq!(journal_core::emotion_vocabulary().version, 2);
            assert_eq!(Journal::open(path).err(), Some(Error::MigrationRequired));
            let journal = Journal::migrate_with_backup(path, folder, passphrase, 1_798_900_000)?;
            assert_eq!(schema_version(path)?, Some(__CURRENT_SCHEMA__));
            let backups = list_backups(folder)?;
            assert_eq!(backups.len(), 1);
            verify_backup(&folder.join(&backups[0].name), passphrase)?;
            __UPGRADED_RECORD__
        }
        "refuse" => {
            assert!(matches!(Journal::open(path), Err(Error::Unsupported)));
        }
        "restore-old" | "restore-new" => {
            let backup = folder.join(&list_backups(folder)?[0].name);
            verify_backup(&backup, passphrase)?;
            let mut journal = Journal::open(path)?;
            journal.restore_from(&backup, passphrase)?;
            let expected = if mode == "restore-old" { __OLD_SCHEMA__ } else { __CURRENT_SCHEMA__ };
            assert_eq!(schema_version(path)?, Some(expected));
            journal.list()?;
            journal.trash_items()?;
        }
        "recover-native" => {
            let mut journal = Journal::open(path)?;
            let original = journal.list()?;
            assert_eq!(original.len(), 1);
            assert_eq!(original[0].emotion, "overwhelmed");
            let backup = journal.backup_to(folder, passphrase, 1_798_900_001)?;
            let mut changed = original[0].clone();
            changed.emotion = "grounded".into();
            journal.save(changed)?;
            journal.restore_from(&backup.path, passphrase)?;
            assert_eq!(journal.list()?, original);
        }
        _ => return Err("Unknown probe mode".into()),
    }
    Ok(())
}
'''


EMOTION_RECORD = r'''let mut entry = Entry::draft("2026-12-02", Slot::Morning);
            entry.emotion = "overwhelmed".into();
            // Deliberate multilingual synthetic fixture.
            entry.another_emotion = "Fixture: dépassé 日本語".into();
            entry.mood = Some(0);
            entry.energy = Some(10);
            journal.save(entry)?;'''
ACT_RECORD = r'''let mut exercise = journal_core::GuidedExercise::new("2026-12-03", "act.values-action.v1", None)?;
            // Deliberate multilingual synthetic fixture, authored within this disposable record.
            exercise.answers.insert("value".into(), "Fixture: prendre soin des autres 日本語".into());
            let saved = journal.save_guided_exercise(exercise, 1_798_900_001)?;
            assert_eq!(journal.guided_exercise(&saved.id)?, saved);
            assert_eq!(journal.guided_exercise_history(&saved.id)?.len(), 1);'''


CBT_RECORD = ACT_RECORD.replace('act.values-action.v1', 'cbt.coping-estimate.v1').replace('\"value\"', '\"concern\"')

def driver_source(profile, current_schema, current):
    # The archived reader must compile using only its own public API. The new
    # guided-record fragment therefore exists exclusively in the current driver.
    record = (CBT_RECORD if profile == "cbt-library" else ACT_RECORD if profile == "act" else EMOTION_RECORD) if current else ""
    return DRIVER.replace("__OLD_SCHEMA__", str(PROFILES[profile]["schema"])).replace("__CURRENT_SCHEMA__", str(current_schema)).replace("__UPGRADED_RECORD__", record)


def run(args, **kwargs):
    return subprocess.run(args, check=True, **kwargs)


def build(workspace, cargo, environment, driver):
    example = workspace / "crates/journal-core/examples/emotion_reader_probe.rs"
    example.parent.mkdir(parents=True, exist_ok=True)
    example.write_text(driver)
    run(
        [cargo, "build", "--offline", "--locked", "-p", "journal-core", "--example", "emotion_reader_probe"],
        cwd=workspace,
        env=environment,
    )
    binary = workspace / "reader-probe"
    shutil.copy2(Path(environment["CARGO_TARGET_DIR"]) / "debug/examples/emotion_reader_probe", binary)
    return binary


def image(path):
    """All logical records, with named columns for an additive schema migration."""
    with closing(sqlite3.connect(path)) as db:
        tables = [row[0] for row in db.execute("SELECT name FROM sqlite_master WHERE type='table'")]
        result = {}
        for name in tables:
            query = db.execute('SELECT * FROM "' + name.replace('"', '""') + '"')
            result[name] = {"columns": tuple(item[0] for item in query.description), "rows": sorted(query.fetchall(), key=repr)}
        return result


def assert_current_recovery(original, restored):
    """Keep old values, null new columns, empty new authored tables and derived retry IDs."""
    for name, previous in original.items():
        assert name in restored, f"Restored journal lost table {name}"
        current = restored[name]
        assert set(previous["columns"]) <= set(current["columns"]), f"Restored journal lost columns in {name}"
        positions = [current["columns"].index(column) for column in previous["columns"]]
        projected = sorted([tuple(row[index] for index in positions) for row in current["rows"]], key=repr)
        assert projected == previous["rows"], f"New-build recovery changed pre-upgrade records in {name}"
        for index, column in enumerate(current["columns"]):
            if column not in previous["columns"]:
                assert all(row[index] is None for row in current["rows"]), f"Recovery invented {name}.{column}"
    for name in set(restored) - set(original):
        if name == "cbt_practice_creation_ids":
            # Schema 7 reserves each earlier surviving path's existing operation ID;
            # these are opaque retry identities, not invented authored ACT records.
            paths = original.get("cbt_practice_paths", {"columns": (), "rows": []})
            expected = []
            if "operation_id" in paths["columns"]:
                index = paths["columns"].index("operation_id")
                expected = sorted([(row[index],) for row in paths["rows"]], key=repr)
            assert restored[name]["columns"] == ("operation_id",)
            assert restored[name]["rows"] == expected, "Recovery changed pre-existing path creation identities"
        else:
            assert not restored[name]["rows"], f"Recovery fabricated records in new table {name}"


def files(folder):
    # Read bytes without opening SQLite, so a failed old-reader probe cannot hide a write.
    return {path.name: path.read_bytes() for path in folder.iterdir() if path.is_file()}


def main():
    arguments = argparse.ArgumentParser(description=__doc__)
    arguments.add_argument("--profile", choices=tuple(PROFILES), default="emotion", help="Previous reader and frozen fixture to verify (default: emotion/schema 5; act/schema 6)")
    arguments.add_argument("--native-smoke", action="store_true", help="Also launch the built debug app before/after encrypted recovery in an isolated folder")
    options = arguments.parse_args()
    if options.native_smoke and options.profile != "emotion":
        arguments.error("--native-smoke uses the emotion profile; the separate ACT native journey covers ACT UI recovery")
    profile = PROFILES[options.profile]
    current_schema = int(re.search(r"const SCHEMA_VERSION: u32 = (\d+);", (ROOT / "crates/journal-core/src/persistence/schema.rs").read_text()).group(1))
    assert current_schema > profile["schema"], "The current reader must be newer than the selected previous reader"
    cargo = shutil.which("cargo") or str(Path.home() / ".cargo/bin/cargo")
    with tempfile.TemporaryDirectory(prefix=f"ttd-{options.profile}-reader-") as temporary:
        temp = Path(temporary)
        old = temp / f"schema{profile['schema']}"
        old.mkdir()
        source = subprocess.check_output(
            ["git", "archive", profile["previous"], "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "crates", "apps"],
            cwd=ROOT,
        )
        with tarfile.open(fileobj=io.BytesIO(source)) as archive:
            # Support macOS's Python 3.9 as well as newer tarfile versions. Only
            # ordinary repository files/directories from this fixed tree are needed.
            assert all(
                (member.isfile() or member.isdir())
                and not Path(member.name).is_absolute()
                and ".." not in Path(member.name).parts
                for member in archive.getmembers()
            ), "Unexpected archive member"
            archive.extractall(old)
        environment = dict(os.environ, CARGO_TARGET_DIR=str(temp / "target-old"), CARGO_BUILD_JOBS=os.environ.get("CARGO_BUILD_JOBS", "2"))
        old_binary = build(old, cargo, environment, driver_source(options.profile, current_schema, current=False))
        current = temp / f"schema{current_schema}"
        shutil.copytree(old, current, ignore=shutil.ignore_patterns("reader-probe"))
        # Current core now depends on extracted workspace crates. Copy the complete
        # locked Rust workspace so both readers compile against their own sources.
        for name in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]:
            shutil.copy2(ROOT / name, current / name)
        for name in ["crates", "apps/desktop/src-tauri", "apps/terminal"]:
            destination = current / name
            if destination.exists():
                shutil.rmtree(destination)
            shutil.copytree(ROOT / name, destination)
        # Separate targets also prevent same-name example artefacts from being reused
        # when copying the two otherwise identical package/workspace manifests.
        environment["CARGO_TARGET_DIR"] = str(temp / "target-current")
        new_binary = build(current, cargo, environment, driver_source(options.profile, current_schema, current=True))

        live = temp / "upgraded-journal"
        live.mkdir()
        path = live / "journal.sqlite"
        with closing(sqlite3.connect(path)) as db:
            db.executescript((ROOT / "crates/journal-core/tests/common" / profile["fixture"]).read_text())
            db.commit()
        backup_folder = temp / "backups"
        backup_folder.mkdir()

        def probe(binary, mode, database=path):
            run([str(binary), mode, str(database), str(backup_folder), PASSPHRASE])

        probe(old_binary, "baseline")
        original = image(path)
        probe(new_binary, "upgrade")
        before = files(live)
        probe(old_binary, "refuse")
        after = files(live)
        assert after["journal.sqlite"] == before["journal.sqlite"], "Old-reader refusal changed database bytes"
        assert after.get("journal.sqlite-wal", b"") == before.get("journal.sqlite-wal", b""), "Old-reader refusal changed WAL content"
        assert set(after) <= {"journal.sqlite", "journal.sqlite-wal", "journal.sqlite-shm"}
        print(f"PASS [{options.profile}]: actual schema-{profile['schema']} reader refuses schema {current_schema}; database bytes and WAL content remain identical. SQLite may create an empty WAL/shared-memory index during read-only inspection.", flush=True)

        # Also prove literal file equality for a closed, checkpointed non-WAL copy.
        checkpointed = temp / f"checkpointed-schema{current_schema}"
        checkpointed.mkdir()
        checkpointed_path = checkpointed / "journal.sqlite"
        shutil.copy2(path, checkpointed_path)
        with closing(sqlite3.connect(checkpointed_path)) as db:
            db.execute("PRAGMA journal_mode=DELETE").fetchall()
        checkpointed_before = files(checkpointed)
        probe(old_binary, "refuse", checkpointed_path)
        assert files(checkpointed) == checkpointed_before
        print(f"PASS [{options.profile}]: checkpointed schema-{current_schema} copy is refused with every file byte-identical.", flush=True)

        # Preserve the complete newer journal aside before explicit old-compatible recovery.
        preserved = temp / f"preserved-schema{current_schema}"
        shutil.copytree(live, preserved)
        old_recovery = temp / "old-compatible-recovery"
        old_recovery.mkdir()
        restored_old = old_recovery / "journal.sqlite"
        probe(old_binary, "restore-old", restored_old)
        assert image(restored_old) == original, "Old-build recovery changed pre-upgrade records"
        assert files(preserved) == after, "Recovery touched the preserved newer journal"
        print(f"PASS [{options.profile}]: previous build restores encrypted pre-upgrade backup as schema {profile['schema']}, all tables preserved; newer journal kept aside.", flush=True)

        new_recovery = temp / "new-compatible-recovery"
        new_recovery.mkdir()
        restored_new = new_recovery / "journal.sqlite"
        probe(new_binary, "restore-new", restored_new)
        assert_current_recovery(original, image(restored_new))
        print(f"PASS [{options.profile}]: new-build recovery preserves all original records and retains schema {current_schema}; new columns are empty and new tables contain no fabricated authored records. It is not a downgrade.", flush=True)

        if options.native_smoke:
            app = ROOT / "target/debug/bundle/macos/Through the Days.app/Contents/MacOS/through-the-days"
            assert app.is_file(), "Build the debug macOS app before --native-smoke"
            native_data = temp / "native-data"
            native_data.mkdir()
            native_backups = temp / "native-backups"
            native_backups.mkdir()
            for scenario in ["write", "recover"]:
                if scenario == "recover":
                    native_path = native_data / "journal.sqlite"
                    before_recovery = image(native_path)
                    run([str(new_binary), "recover-native", str(native_path), str(native_backups), PASSPHRASE])
                    assert image(native_path) == before_recovery
                native_env = dict(os.environ, TTD_DATA_DIR=str(native_data), TTD_SMOKE_SCRIPT=str(ROOT / f"apps/desktop/native-smoke/{scenario}.js"))
                result = run([str(app)], env=native_env, capture_output=True, text=True, timeout=90)
                for line in result.stdout.splitlines():
                    if line.startswith("TTD_SMOKE_REPORT "):
                        print(line, flush=True)
            print("PASS: native new-word save, encrypted core recovery, native restart; no personal folder or Keychain used.", flush=True)


if __name__ == "__main__":
    main()
