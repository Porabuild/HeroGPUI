"""Worktrees must never build, run or test each other's code.

Cargo identifies a workspace crate by its path relative to the workspace root
plus file times, so two checkouts writing intermediates to one folder can link
each other's crates and report success. `.cargo/config.toml` prevents that with
`build.build-dir`. These tests build two-crate toy workspaces that carry this
repository's real config and toolchain pin, and reproduce the setups in use
here: one `CARGO_TARGET_DIR` for every checkout, and worktrees nested inside
the main checkout.

    python .shots/isolation/test_worktree_isolation.py

Needs cargo, but no network and no registry crate. A missing cargo is a failure,
not a skip: a skipped guard would read as a pass.
"""
import os
from pathlib import Path
import re
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
CONFIG = (ROOT / '.cargo' / 'config.toml').read_text(encoding='utf-8')
CHANNEL = re.search(r'^channel = "([^"]+)"$',
                    (ROOT / 'rust-toolchain.toml').read_text(encoding='utf-8'), re.M).group(1)
# Older than any build made here: file times cannot tell the checkouts apart.
OLD = 1_600_000_000


class IsolationTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix='herogpui-isolation-')
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def checkout(self, path, name, config=CONFIG):
        """A workspace whose app prints, and whose test asserts, `name`."""
        files = {
            'Cargo.toml': '[workspace]\nmembers = ["app", "lib"]\nresolver = "2"\n',
            'app/Cargo.toml': ('[package]\nname = "app"\nversion = "0.1.0"\nedition = "2021"\n'
                               '[dependencies]\nlib = { path = "../lib" }\n'),
            'app/src/main.rs': 'fn main() { println!("{}", lib::name()); }\n',
            'lib/Cargo.toml': '[package]\nname = "lib"\nversion = "0.1.0"\nedition = "2021"\n',
            'lib/src/lib.rs': (
                'pub fn name() -> &\'static str { "%s" }\n'
                '#[test] fn checkout_%s() { assert_eq!(name(), "%s"); }\n' % (name, name, name)),
        }
        if config is not None:
            files['.cargo/config.toml'] = config
        for rel, body in files.items():
            file = path / rel
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(body, encoding='utf-8', newline='\n')
            os.utime(file, (OLD, OLD))
        return path

    def cargo(self, cwd, *args, shared=None):
        env = {k: v for k, v in os.environ.items()
               if not k.startswith('CARGO_BUILD_') and k not in ('CARGO_TARGET_DIR', 'RUSTFLAGS')}
        env['RUSTUP_TOOLCHAIN'] = CHANNEL
        if shared is not None:
            env['CARGO_TARGET_DIR'] = str(shared)
        done = subprocess.run(['cargo', *args, '--offline'], cwd=cwd, env=env,
                              capture_output=True, text=True, encoding='utf-8')
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertNotIn('unused config key', done.stderr,
                         'the pinned Cargo does not support build.build-dir')
        return done.stdout.strip()

    def test_checkouts_sharing_a_target_dir_run_their_own_code(self):
        shared = self.root / 'shared'
        a = self.checkout(self.root / 'a', 'alpha')
        b = self.checkout(self.root / 'b', 'beta')
        for path, name in ((a, 'alpha'), (b, 'beta'), (a, 'alpha')):
            self.assertEqual(self.cargo(path, 'run', '-q', shared=shared), name)
        for path, name in ((a, 'alpha'), (b, 'beta')):
            self.assertIn('checkout_%s' % name, self.cargo(path, 'test', shared=shared))

    def test_worktree_inside_the_main_checkout_runs_its_own_code(self):
        main = self.checkout(self.root / 'main', 'main')
        self.assertEqual(self.cargo(main, 'run', '-q'), 'main')
        # A branch that predates the setting has no config of its own, so Cargo
        # takes the one from the enclosing main checkout.
        for name, config in (('current', CONFIG), ('older', None)):
            tree = self.checkout(main / '.claude' / 'worktrees' / name, name, config)
            self.assertEqual(self.cargo(tree, 'run', '-q'), name)
            self.assertTrue((tree / 'target' / 'debug').is_dir(), name)

    def test_shared_intermediates_really_mix_checkouts(self):
        """The control: without the setting this suite's setup does go wrong."""
        shared = self.root / 'shared'
        a = self.checkout(self.root / 'a', 'alpha', None)
        b = self.checkout(self.root / 'b', 'beta', None)
        self.assertEqual(self.cargo(a, 'run', '-q', shared=shared), 'alpha')
        self.assertEqual(self.cargo(b, 'run', '-q', shared=shared), 'alpha',
                         'Cargo now separates checkouts itself; build-dir may be unnecessary')


if __name__ == '__main__':
    unittest.main()
