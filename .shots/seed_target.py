"""Warm a new worktree with third-party crates a sibling checkout already built.

Every checkout has its own `target/` (.cargo/config.toml), so a new worktree
starts cold although nearly all of a first build is registry crates that some
other checkout has compiled with the same toolchain. This copies those.

    python .shots/seed_target.py            # do nothing if target/ has a build
    python .shots/seed_target.py --dry-run

Workspace crates are never copied: Cargo compares their relative paths and file
times, so another checkout's build of them can look fresh. Registry crates are
identified by version, source, features, profile and compiler, and Cargo
recompiles whatever does not match. File times are kept, because Cargo compares
them. A unit written in the last minute is skipped: a build may still own it.

Best effort: with no usable sibling it says so and exits 0, and Cargo compiles
as usual. On ReFS (Dev Drive) the copies share disk blocks with the original.
"""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib

ROOT = Path(__file__).resolve().parent.parent
SETTLED_SECONDS = 60
ABANDONED_SECONDS = 3600
PROFILES = ('debug', 'release')


def registry_packages(lockfile):
    """Locked package names that only ever come from a registry."""
    packages = tomllib.loads(lockfile).get('package', [])
    local = {p['name'] for p in packages if 'source' not in p}
    return {p['name'] for p in packages} - local


def sibling_checkouts(root):
    done = subprocess.run(['git', 'worktree', 'list', '--porcelain'], cwd=root,
                          capture_output=True, text=True, encoding='utf-8')
    if done.returncode != 0:
        return []
    paths = [Path(line[len('worktree '):]) for line in done.stdout.splitlines()
             if line.startswith('worktree ')]
    return [p for p in paths if p.is_dir() and p.resolve() != Path(root).resolve()]


def read(path):
    return path.read_text(encoding='utf-8') if path.is_file() else None


def settled(unit, now):
    """No file or folder of the unit changed within SETTLED_SECONDS."""
    pending = [unit]
    while pending:
        path = pending.pop()
        if now - path.stat().st_mtime < SETTLED_SECONDS:
            return False
        if path.is_dir():
            pending.extend(path.iterdir())
    return True


def donor_units(checkout, names, now):
    """(relative path, source) of each settled registry unit in `checkout`."""
    units = []
    for profile in PROFILES:
        build = checkout / 'target' / profile / 'build'
        for name in sorted(names) if build.is_dir() else ():
            package = build / name
            for unit in sorted(package.iterdir()) if package.is_dir() else ():
                try:
                    if unit.is_dir() and settled(unit, now):
                        units.append((unit.relative_to(checkout / 'target'), unit))
                except OSError:
                    continue  # a running build replaced it, or a scanner holds it
    return units


def find_donor(root, checkouts, now):
    toolchain, lockfile = read(root / 'rust-toolchain.toml'), read(root / 'Cargo.lock')
    if toolchain is None or lockfile is None:
        return None, []
    names = registry_packages(lockfile)
    ranked = []
    for checkout in checkouts:
        if read(checkout / 'rust-toolchain.toml') != toolchain:
            continue
        units = donor_units(checkout, names, now)
        if units:
            ranked.append((read(checkout / 'Cargo.lock') == lockfile, len(units),
                           checkout, units))
    if not ranked:
        return None, []
    _, _, checkout, units = max(ranked, key=lambda row: row[:2])
    return checkout, units


def has_build(root):
    return any((root / 'target' / profile / 'build').is_dir() for profile in PROFILES)


def seed(root=ROOT, checkouts=None, now=None, dry_run=False):
    """Seed `root`; returns (donor, unit count), or (None, 0) when nothing fits."""
    root = Path(root)
    now = time.time() if now is None else now
    if has_build(root):
        return None, 0
    donor, units = find_donor(root, sibling_checkouts(root) if checkouts is None else checkouts, now)
    if donor is None or dry_run:
        return donor, len(units)
    target = root / 'target'
    target.mkdir(exist_ok=True)
    for left in target.glob('seed-*'):  # a killed run could not remove its copy
        if now - left.stat().st_mtime > ABANDONED_SECONDS:
            shutil.rmtree(left, ignore_errors=True)
    # Staged beside the destination and renamed, so an interrupted copy or a
    # build started meanwhile never sees half a unit.
    staging = Path(tempfile.mkdtemp(prefix='seed-', dir=target))
    count = 0
    try:
        for relative, source in units:
            try:
                shutil.copytree(source, staging / relative)
                complete = settled(source, now)
            except OSError:  # shutil.Error included: the donor changed or is locked
                complete = False
            if complete:
                count += 1
            else:
                shutil.rmtree(staging / relative, ignore_errors=True)
        for profile in PROFILES:
            staged, final = staging / profile / 'build', target / profile / 'build'
            if staged.is_dir() and not final.exists():
                final.parent.mkdir(exist_ok=True)
                os.rename(staged, final)
    finally:
        shutil.rmtree(staging, ignore_errors=True)
    return donor, count


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--dry-run', action='store_true', help='report the donor, copy nothing')
    args = parser.parse_args()
    if has_build(ROOT):
        print('seed: target/ already has a build; nothing to do')
        return 0
    started = time.time()
    try:
        donor, count = seed(dry_run=args.dry_run)
    except OSError as error:
        print('seed: skipped (%s); Cargo will compile everything' % error)
        return 0
    if donor is None:
        print('seed: no other checkout has a build with this toolchain; Cargo will compile everything')
    else:
        print('seed: %s%d third-party units from %s in %.1fs' % (
            'would copy ' if args.dry_run else '', count, donor, time.time() - started))
    return 0


if __name__ == '__main__':
    sys.exit(main())
