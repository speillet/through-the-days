#!/usr/bin/env python3
"""Probe the real previous reader and backup rollback using disposable fictional journals.

Run from any directory with Python 3 and Cargo installed. Cargo uses cached, locked
dependencies offline. Sources, binaries, journals and ciphertext live in a temporary
directory and are removed after the check; no app or personal data folder is opened.
"""

import io
import os
import argparse
from contextlib import closing
from pathlib import Path
import shutil
import sqlite3
import subprocess
import tarfile
import tempfile


ROOT = Path(__file__).resolve().parents[1]
PREVIOUS = "ee357c58a677e7f1075e4173630fa3d37b0126fc"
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
            assert_eq!(schema_version(path)?, Some(5));
            assert_eq!(journal.list()?.len(), 1);
            assert_eq!(journal.trash_items()?.len(), 1);
        }
        "upgrade" => {
            assert_eq!(journal_core::emotion_vocabulary().version, 2);
            assert_eq!(Journal::open(path).err(), Some(Error::MigrationRequired));
            let journal = Journal::migrate_with_backup(path, folder, passphrase, 1_798_900_000)?;
            assert_eq!(schema_version(path)?, Some(6));
            let backups = list_backups(folder)?;
            assert_eq!(backups.len(), 1);
            verify_backup(&folder.join(&backups[0].name), passphrase)?;
            let mut entry = Entry::draft("2026-12-02", Slot::Morning);
            entry.emotion = "overwhelmed".into();
            entry.another_emotion = "Fixture: dépassé 日本語".into();
            entry.mood = Some(0);
            entry.energy = Some(10);
            journal.save(entry)?;
        }
        "refuse" => {
            assert!(matches!(Journal::open(path), Err(Error::Unsupported)));
        }
        "restore-old" | "restore-new" => {
            let backup = folder.join(&list_backups(folder)?[0].name);
            verify_backup(&backup, passphrase)?;
            let mut journal = Journal::open(path)?;
            journal.restore_from(&backup, passphrase)?;
            let expected = if mode == "restore-old" { 5 } else { 6 };
            assert_eq!(schema_version(path)?, Some(expected));
            assert_eq!(journal.list()?.len(), 1);
            assert_eq!(journal.trash_items()?.len(), 1);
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


def run(args, **kwargs):
    return subprocess.run(args, check=True, **kwargs)


def build(workspace, cargo, environment):
    example = workspace / "crates/journal-core/examples/emotion_reader_probe.rs"
    example.parent.mkdir(parents=True, exist_ok=True)
    example.write_text(DRIVER)
    run(
        [cargo, "build", "--offline", "--locked", "-p", "journal-core", "--example", "emotion_reader_probe"],
        cwd=workspace,
        env=environment,
    )
    binary = workspace / "reader-probe"
    shutil.copy2(Path(environment["CARGO_TARGET_DIR"]) / "debug/examples/emotion_reader_probe", binary)
    return binary


def image(path):
    """All logical records, including history, trash times and opaque preferences."""
    with closing(sqlite3.connect(path)) as db:
        tables = [row[0] for row in db.execute("SELECT name FROM sqlite_master WHERE type='table'")]
        return {name: sorted(db.execute('SELECT * FROM "' + name.replace('"', '""') + '"').fetchall(), key=repr) for name in tables}


def files(folder):
    # Read bytes without opening SQLite, so a failed old-reader probe cannot hide a write.
    return {path.name: path.read_bytes() for path in folder.iterdir() if path.is_file()}


def main():
    arguments = argparse.ArgumentParser(description=__doc__)
    arguments.add_argument("--native-smoke", action="store_true", help="Also launch the built debug app before/after encrypted recovery in an isolated folder")
    options = arguments.parse_args()
    cargo = shutil.which("cargo") or str(Path.home() / ".cargo/bin/cargo")
    with tempfile.TemporaryDirectory(prefix="ttd-emotion-reader-") as temporary:
        temp = Path(temporary)
        old = temp / "schema5"
        old.mkdir()
        source = subprocess.check_output(
            ["git", "archive", PREVIOUS, "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "crates/journal-core", "apps/desktop/src-tauri"],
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
        environment = dict(os.environ, CARGO_TARGET_DIR=str(temp / "target"))
        old_binary = build(old, cargo, environment)
        current = temp / "schema6"
        shutil.copytree(old, current, ignore=shutil.ignore_patterns("reader-probe"))
        shutil.rmtree(current / "crates/journal-core")
        shutil.copytree(ROOT / "crates/journal-core", current / "crates/journal-core")
        # Separate targets also prevent same-name example artefacts from being reused
        # when copying the two otherwise identical package/workspace manifests.
        environment["CARGO_TARGET_DIR"] = str(temp / "target-schema6")
        new_binary = build(current, cargo, environment)

        live = temp / "upgraded-journal"
        live.mkdir()
        path = live / "journal.sqlite"
        with closing(sqlite3.connect(path)) as db:
            db.executescript((ROOT / "crates/journal-core/tests/common/schema-v5.sql").read_text())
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
        print("PASS: actual schema-5 reader refuses schema 6; database bytes and WAL content remain identical. SQLite may create an empty WAL/shared-memory index during read-only inspection.", flush=True)

        # Also prove literal file equality for a closed, checkpointed non-WAL copy.
        checkpointed = temp / "checkpointed-schema6"
        checkpointed.mkdir()
        checkpointed_path = checkpointed / "journal.sqlite"
        shutil.copy2(path, checkpointed_path)
        with closing(sqlite3.connect(checkpointed_path)) as db:
            db.execute("PRAGMA journal_mode=DELETE").fetchall()
        checkpointed_before = files(checkpointed)
        probe(old_binary, "refuse", checkpointed_path)
        assert files(checkpointed) == checkpointed_before
        print("PASS: checkpointed schema-6 copy is refused with every file byte-identical.", flush=True)

        # Preserve the complete newer journal aside before explicit old-compatible recovery.
        preserved = temp / "preserved-schema6"
        shutil.copytree(live, preserved)
        old_recovery = temp / "old-compatible-recovery"
        old_recovery.mkdir()
        restored_old = old_recovery / "journal.sqlite"
        probe(old_binary, "restore-old", restored_old)
        assert image(restored_old) == original, "Old-build recovery changed pre-upgrade records"
        assert files(preserved) == after, "Recovery touched the preserved newer journal"
        print("PASS: previous build restores encrypted pre-upgrade backup as schema 5, all tables preserved; newer journal kept aside.", flush=True)

        new_recovery = temp / "new-compatible-recovery"
        new_recovery.mkdir()
        restored_new = new_recovery / "journal.sqlite"
        probe(new_binary, "restore-new", restored_new)
        assert image(restored_new) == original, "New-build recovery changed pre-upgrade records"
        print("PASS: new-build recovery preserves all original records and retains schema 6; it is not a downgrade.", flush=True)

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
