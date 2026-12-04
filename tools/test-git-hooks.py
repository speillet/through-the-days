#!/usr/bin/env python3
"""Exercise pre-push guards in disposable Git repositories with a fake npm command."""

import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
ZERO = "0" * 40


class GitHookTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="ttd-hook-tests-")
        self.addCleanup(self.temporary.cleanup)
        self.folder = Path(self.temporary.name).resolve()
        self.repo = self.folder / "repository with spaces"
        self.repo.mkdir()
        self.log = self.folder / "npm.log"
        fake_bin = self.folder / "bin"
        fake_bin.mkdir()
        npm = fake_bin / "npm"
        npm.write_text("""#!/usr/bin/env bash
printf '%s|%s\\n' "$PWD" "$*" >> "$TTD_FAKE_NPM_LOG"
if [ "${TTD_FAKE_NPM_MUTATE:-}" = tracked ]; then printf 'changed\\n' >> README.md; fi
if [ "${TTD_FAKE_NPM_MUTATE:-}" = head ]; then git -c commit.gpgsign=false commit --quiet --allow-empty -m 'Synthetic concurrent commit'; fi
exit "${TTD_FAKE_NPM_EXIT:-0}"
""")
        npm.chmod(0o755)
        self.env = dict(os.environ)
        for key in list(self.env):
            if key.startswith("GIT_") or key == "CI":
                del self.env[key]
        self.env.update({
            "PATH": str(fake_bin) + os.pathsep + os.environ["PATH"],
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": os.devnull,
            "GIT_AUTHOR_NAME": "Synthetic hook test",
            "GIT_AUTHOR_EMAIL": "hook@example.invalid",
            "GIT_COMMITTER_NAME": "Synthetic hook test",
            "GIT_COMMITTER_EMAIL": "hook@example.invalid",
            "TTD_FAKE_NPM_LOG": str(self.log),
        })
        self.git("init", "--quiet", "-b", "main")
        for relative in [".githooks/pre-push", "tools/install-git-hooks.sh"]:
            target = self.repo / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)
            target.chmod(0o755)
        self.write("README.md", "Synthetic journal project.\n")
        self.write("apps/desktop/src/App.tsx", "export const value = 1;\n")
        self.write("crates/journal-core/src/store.rs", "// Synthetic Rust fixture.\n")
        self.write("package.json", '{"scripts":{"verify:ui":"synthetic-only"}}\n')
        self.base = self.commit()

    def run_process(self, arguments, cwd=None, input_text=None, extra_env=None):
        env = self.env | (extra_env or {})
        return subprocess.run(arguments, cwd=cwd or self.repo, env=env,
                              input=input_text, text=True, capture_output=True)

    def git(self, *arguments, cwd=None):
        result = self.run_process(["git", *arguments], cwd=cwd)
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout.strip()

    def write(self, path, text):
        destination = self.repo / path
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_text(text)

    def commit(self, cwd=None):
        self.git("add", "-A", cwd=cwd)
        self.git("-c", "commit.gpgsign=false", "commit", "--quiet", "-m", "Synthetic fixture", cwd=cwd)
        return self.git("rev-parse", "HEAD", cwd=cwd)

    def update(self, head=None, remote=None, target="refs/heads/synthetic", cwd=None):
        return f"HEAD {head or self.git('rev-parse', 'HEAD', cwd=cwd)} {target} {remote or self.base}\n"

    def hook(self, input_text=None, extra_env=None, cwd=None, dispatcher=None):
        return self.run_process(["bash", str(dispatcher or self.repo / ".githooks/pre-push"),
                                 "origin", "synthetic://no-network"], cwd=cwd,
                                input_text=input_text if input_text is not None else self.update(cwd=cwd),
                                extra_env=extra_env)

    def install(self, cwd=None, extra_env=None):
        location = cwd or self.repo
        return self.run_process(["bash", str(location / "tools/install-git-hooks.sh")],
                                cwd=location, extra_env=extra_env)

    def calls(self):
        return self.log.read_text().splitlines() if self.log.exists() else []

    def frontend_commit(self):
        self.write("apps/desktop/src/App.tsx", "export const value = 2;\n")
        return self.commit()

    def test_frontend_update_runs_the_shared_verifier(self):
        self.frontend_commit()
        result = self.hook()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.calls(), [f"{self.repo}|run verify:ui"])

    def test_fixture_ignores_inherited_git_hook_repository_variables(self):
        env = self.env | {"GIT_DIR": str(self.repo / "nonexistent.git"),
                          "GIT_WORK_TREE": str(self.repo / "wrong-worktree"),
                          "GIT_INDEX_FILE": str(self.repo / "wrong-index"),
                          "GIT_COMMON_DIR": str(self.repo / "wrong-common-dir")}
        result = subprocess.run([sys.executable, str(Path(__file__).resolve()),
                                 "GitHookTests.test_frontend_update_runs_the_shared_verifier"],
                                env=env, text=True, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_docs_and_rust_only_update_skip_ui_checks(self):
        self.write("README.md", "Synthetic documentation correction.\n")
        self.write("crates/journal-core/src/store.rs", "// Another synthetic Rust fixture.\n")
        self.write("apps/desktop/src-tauri/src/lib.rs", "// Synthetic native Rust fixture.\n")
        self.commit()
        self.assertEqual(self.hook().returncode, 0)
        self.assertEqual(self.calls(), [])

    def test_shared_assets_and_verification_files_require_ui_checks(self):
        for path in ["crates/journal-core/assets/act-templates.json",
                     "crates/journal-core/assets/shared-prompt.md",
                     "crates/journal-core/tests/fixtures/emotion-vocabulary-v1.json",
                     ".github/workflows/app.yml", "package-lock.json", "Makefile",
                     "tsconfig.json", "tools/check-ui.mjs", "apps/desktop/src/with\nnewline.tsx"]:
            with self.subTest(path=path):
                previous = self.git("rev-parse", "HEAD")
                self.write(path, "Synthetic changed fixture.\n")
                self.commit()
                result = self.hook(self.update(remote=previous))
                self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len(self.calls()), 9)

    def test_new_branch_uses_the_remote_main_merge_base(self):
        self.git("update-ref", "refs/remotes/origin/main", self.base)
        self.write("README.md", "Synthetic documentation-only branch.\n")
        self.commit()
        self.assertEqual(self.hook(self.update(remote=ZERO)).returncode, 0)
        self.assertEqual(self.calls(), [])
        self.frontend_commit()
        self.assertEqual(self.hook(self.update(remote=ZERO)).returncode, 0)
        self.assertEqual(len(self.calls()), 1)

    def test_unknown_new_or_existing_remote_baseline_runs_conservatively(self):
        self.write("README.md", "Synthetic docs change.\n")
        self.commit()
        for remote in [ZERO, "1" * 40]:
            with self.subTest(remote=remote):
                result = self.hook(self.update(remote=remote))
                self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len(self.calls()), 2)

    def test_tags_and_deletions_skip_even_with_untracked_work(self):
        self.write("untracked.txt", "Synthetic pending input.\n")
        updates = self.update(target="refs/tags/synthetic") + self.update(head=ZERO)
        self.assertEqual(self.hook(updates).returncode, 0)
        self.assertEqual(self.calls(), [])

    def test_dirty_tracked_and_untracked_trees_are_refused(self):
        self.frontend_commit()
        for path in ["README.md", "untracked.txt"]:
            with self.subTest(path=path):
                previous = (self.repo / path).read_text() if (self.repo / path).exists() else None
                self.write(path, "Synthetic uncommitted input.\n")
                result = self.hook()
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("working tree", result.stderr)
                if previous is None:
                    (self.repo / path).unlink()
                else:
                    self.write(path, previous)
        self.assertEqual(self.calls(), [])

    def test_all_refs_are_read_before_any_validation(self):
        self.frontend_commit()
        result = self.hook(self.update() + self.update(head=self.base, target="refs/heads/another"))
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("not the current HEAD", result.stderr)
        self.assertEqual(self.calls(), [])

    def test_verifier_exit_status_is_propagated(self):
        self.frontend_commit()
        self.assertEqual(self.hook(extra_env={"TTD_FAKE_NPM_EXIT": "42"}).returncode, 42)
        self.assertEqual(len(self.calls()), 1)

    def test_changes_during_verification_are_refused(self):
        for change in ["tracked", "head"]:
            with self.subTest(change=change):
                if change == "head":
                    self.write("README.md", "Synthetic reset fixture.\n")
                    self.commit()
                result = self.hook(extra_env={"TTD_FAKE_NPM_MUTATE": change}, input_text=self.update(remote=ZERO))
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("changed while checks ran", result.stderr)

    def test_renaming_a_frontend_file_into_docs_still_requires_checks(self):
        self.git("mv", "apps/desktop/src/App.tsx", "README-renamed.md")
        self.commit()
        self.assertEqual(self.hook().returncode, 0)
        self.assertEqual(len(self.calls()), 1)

    def test_installer_is_idempotent_and_does_not_change_config(self):
        config = self.repo / ".git/config"
        before = config.read_bytes()
        self.assertEqual(self.install().returncode, 0)
        hook = self.repo / ".git/hooks/pre-push"
        content = hook.read_bytes()
        self.assertTrue(hook.stat().st_mode & 0o111)
        self.assertEqual(self.install().returncode, 0)
        self.assertEqual(hook.read_bytes(), content)
        self.assertEqual(config.read_bytes(), before)

    def test_installer_preserves_custom_hooks_and_symlinks(self):
        hook = self.repo / ".git/hooks/pre-push"
        hook.write_text("#!/bin/sh\n# Synthetic custom hook.\nexit 0\n")
        before = hook.read_bytes(), hook.stat().st_mode
        self.assertEqual(self.install().returncode, 0)
        self.assertEqual((hook.read_bytes(), hook.stat().st_mode), before)
        hook.unlink()
        target = self.folder / "external-hook"
        target.write_text("Synthetic untouched target.\n")
        hook.symlink_to(target)
        self.assertEqual(self.install().returncode, 0)
        self.assertTrue(hook.is_symlink())
        self.assertEqual(target.read_text(), "Synthetic untouched target.\n")

    def test_installer_preserves_configured_hook_paths_and_skips_ci(self):
        hook = self.repo / ".git/hooks/pre-push"
        custom = self.folder / "custom-hooks"
        configured = {"GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "core.hooksPath",
                      "GIT_CONFIG_VALUE_0": str(custom)}
        self.assertEqual(self.install(extra_env=configured).returncode, 0)
        self.assertFalse(hook.exists())
        self.assertFalse(custom.exists())
        for ci in ["true", "1"]:
            self.assertEqual(self.install(extra_env={"CI": ci}).returncode, 0)
            self.assertFalse(hook.exists())

    def test_installer_preserves_a_symlinked_hook_directory(self):
        hooks = self.repo / ".git/hooks"
        hooks.rename(self.repo / ".git/original-hooks")
        custom = self.folder / "external-hooks"
        custom.mkdir()
        hooks.symlink_to(custom, target_is_directory=True)
        self.assertEqual(self.install().returncode, 0)
        self.assertTrue(hooks.is_symlink())
        self.assertEqual(list(custom.iterdir()), [])

    def test_source_archive_inside_another_checkout_does_not_install_parent_hooks(self):
        archive = self.repo / "source-archive"
        tools = archive / "tools"
        tools.mkdir(parents=True)
        shutil.copyfile(ROOT / "tools/install-git-hooks.sh", tools / "install-git-hooks.sh")
        self.assertEqual(self.install(cwd=archive).returncode, 0)
        self.assertFalse((self.repo / ".git/hooks/pre-push").exists())

    def test_dispatcher_executes_the_clean_committed_validator(self):
        self.frontend_commit()
        self.assertEqual(self.install().returncode, 0)
        result = self.hook(dispatcher=self.repo / ".git/hooks/pre-push")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.calls(), [f"{self.repo}|run verify:ui"])

    def test_dispatcher_refuses_dirty_or_unavailable_tracked_validator(self):
        self.frontend_commit()
        self.assertEqual(self.install().returncode, 0)
        dispatcher = self.repo / ".git/hooks/pre-push"
        validator = self.repo / ".githooks/pre-push"
        external = self.folder / "uncommitted-validator"
        external.write_text("#!/usr/bin/env bash\nexit 0\n")
        for change in ["deleted", "empty", "symlink", "edited", "staged"]:
            with self.subTest(change=change):
                if change == "deleted":
                    validator.unlink()
                elif change == "symlink":
                    validator.unlink()
                    validator.symlink_to(external)
                else:
                    validator.write_text("" if change == "empty" else "#!/usr/bin/env bash\nexit 0\n")
                    if change == "staged":
                        self.git("add", ".githooks/pre-push")
                result = self.hook(dispatcher=dispatcher)
                self.git("restore", "--source=HEAD", "--staged", "--worktree", "--", ".githooks/pre-push")
                self.assertNotEqual(result.returncode, 0, result.stdout)
                self.assertIn("validator", result.stderr)
        self.assertEqual(self.calls(), [])

    def test_dispatcher_refuses_committed_empty_or_symlink_validator(self):
        self.assertEqual(self.install().returncode, 0)
        dispatcher = self.repo / ".git/hooks/pre-push"
        validator = self.repo / ".githooks/pre-push"
        validator.write_text("")
        self.commit()
        result = self.hook(dispatcher=dispatcher)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("validator", result.stderr)
        external = self.folder / "committed-symlink-target"
        external.write_text("#!/usr/bin/env bash\nexit 0\n")
        validator.unlink()
        validator.symlink_to(external)
        self.commit()
        result = self.hook(dispatcher=dispatcher)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("validator", result.stderr)
        self.assertEqual(self.calls(), [])

    def test_dispatcher_resolves_the_calling_worktree_and_skips_older_branches(self):
        self.assertEqual(self.install().returncode, 0)
        hook = self.repo / ".git/hooks/pre-push"
        linked = self.folder / "linked worktree"
        self.git("worktree", "add", "--quiet", "-b", "synthetic-linked", str(linked), "HEAD")
        linked_validator = linked / ".githooks/pre-push"
        linked_validator.write_text("#!/usr/bin/env bash\nprintf 'Synthetic linked validator\\n'\n")
        self.commit(cwd=linked)
        result = self.hook(self.update(cwd=linked), cwd=linked, dispatcher=hook)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Synthetic linked validator", result.stdout)
        linked_validator.unlink()
        self.commit(cwd=linked)
        self.assertEqual(self.install(cwd=linked).returncode, 0)
        result = self.hook(self.update(cwd=linked), cwd=linked, dispatcher=hook)
        self.assertEqual(result.returncode, 0)
        self.assertIn("no versioned validator", result.stderr)
        self.assertEqual(self.calls(), [])


if __name__ == "__main__":
    unittest.main(verbosity=2)
