"""The pinned HeroUI documentation bundle every prop and prose audit reads.

The repository ports HeroUI v3.2.7. `heroui.com/react/llms-full.txt` serves the
`v3` *branch*, not that tag, so reading it live measures the port against
whatever upstream shipped most recently. Nine audits did exactly that: the day
HeroUI publishes v3.3, they would quietly start reporting gaps against a
contract this port never claimed -- or accept a newly documented prop as one it
already owed.

So the bundle is checked in, compressed, frozen at the release the port names.
`resolve()` hands back a path to the decompressed text and refuses to return
anything whose latest release is not the pinned one. `HEROUI_BUNDLE` still wins
for exploring a newer upstream by hand, and is verified the same way -- pass
`HEROUI_BUNDLE_UNPINNED=1` to look at a different release deliberately.

Refreshing the pin is a deliberate act, not a side effect of running an audit:

    curl -sL https://heroui.com/react/llms-full.txt | gzip -9 > .shots/heroui-bundle.txt.gz
    # then update PINNED_RELEASE below and re-run every audit
"""

import gzip
import hashlib
import io
import os
import re
import shutil
import sys
import tarfile
import tempfile

PINNED_RELEASE = 'v3.2.7'

_HERE = os.path.dirname(os.path.abspath(__file__))
ARCHIVE = os.path.join(_HERE, 'heroui-bundle.txt.gz')


def _fail(message):
    """Audit-reader integrity: a bundle we cannot vouch for is not a zero-gap run."""
    sys.stderr.write('bundle: %s\n' % message)
    raise SystemExit(2)


def latest_release(text):
    """The release the bundle's own index calls current, or None."""
    match = re.search(r'##\s*Latest Release\s*\n+\s*###\s*(v[\d.]+)', text)
    return match.group(1) if match else None


def _verify(path):
    with io.open(path, encoding='utf-8', errors='replace') as handle:
        # The marker sits in the releases index; reading the whole 5MB bundle
        # twice per audit is wasteful, and it is well inside the first slice.
        head = handle.read(4_000_000)
    found = latest_release(head)
    if found is None:
        _fail('%s has no "Latest Release" heading; it is not an llms-full bundle' % path)
    if found != PINNED_RELEASE and not os.environ.get('HEROUI_BUNDLE_UNPINNED'):
        _fail(
            'bundle is %s but this port pins %s.\n'
            '  Set HEROUI_BUNDLE_UNPINNED=1 to audit against another release on purpose,\n'
            '  or refresh .shots/heroui-bundle.txt.gz and PINNED_RELEASE together.'
            % (found, PINNED_RELEASE)
        )
    return path


def _decompress_bundle(archive_path, cache_path):
    """Decompress `archive_path` into a private temp file and swap it onto `cache_path`."""
    parent = os.path.dirname(os.path.abspath(cache_path))
    os.makedirs(parent, exist_ok=True)
    with tempfile.NamedTemporaryFile(
        dir=parent,
        prefix=os.path.basename(cache_path) + '.part-',
        delete=False,
    ) as tmp:
        tmp_path = tmp.name
    try:
        with gzip.open(archive_path, 'rb') as source:
            with io.open(tmp_path, 'wb') as target:
                shutil.copyfileobj(source, target)
        try:
            os.replace(tmp_path, cache_path)
        except PermissionError:
            # Windows refuses to replace a file another audit has open. That
            # reader got a complete file, and `_verify` still judges it.
            if not os.path.exists(cache_path):
                raise
    finally:
        if os.path.exists(tmp_path):
            try:
                os.unlink(tmp_path)
            except OSError:
                pass


def resolve():
    """Path to the pinned bundle text, decompressing the archive on first use."""
    override = os.environ.get('HEROUI_BUNDLE')
    if override:
        if not os.path.exists(override):
            _fail('HEROUI_BUNDLE points at %s, which does not exist' % override)
        return _verify(override)

    if not os.path.exists(ARCHIVE):
        _fail('%s is missing; the pinned bundle is part of the parity contract' % ARCHIVE)

    # Keyed by the archive's digest, not by file time: worktrees share TEMP, and
    # two of them can pin the same release with different archives.
    cache = cache_dir_for('heroui-bundle', ARCHIVE) + '.txt'
    if not os.path.exists(cache):
        _decompress_bundle(ARCHIVE, cache)
    try:
        return _verify(cache)
    except SystemExit:
        _decompress_bundle(ARCHIVE, cache)
        return _verify(cache)


def read():
    """The pinned bundle's full text."""
    return io.open(resolve(), encoding='utf-8', errors='replace').read()


def cache_dir_for(prefix, archive_path):
    """Digest-versioned cache path under TEMP/tmp for `archive_path`."""
    if os.path.isfile(archive_path):
        with open(archive_path, 'rb') as archive:
            digest = hashlib.sha256(archive.read()).hexdigest()[:16]
    else:
        digest = 'missing'
    return os.path.join(
        os.environ.get('TEMP', '/tmp'), '%s-%s-%s' % (prefix, PINNED_RELEASE, digest)
    )


# The v3.2.7 component stylesheets, vendored the same way and for the same
# reason: design_audit, anim_audit and anatomy_audit all read them, and an
# empty cache does not read as "no findings" in any of the three -- anim_audit
# reported 22 phantom motion mismatches against one.
CSS_ARCHIVE = os.path.join(_HERE, 'heroui-css-v3.2.7.tar.gz')
# Separate releases and archive revisions, including different worktrees.
# An existing unversioned cache must never satisfy a newly pinned contract.
CSS_CACHE = cache_dir_for('heroui-css', CSS_ARCHIVE)


def _normalize_member_path(name, *, allow_dirs=False, max_member_bytes=32 * 1024 * 1024, member=None):
    """Return a clean relative POSIX path for a tar member, rejecting traversal and oversized entries."""
    rel = name.removeprefix('./')
    if member is not None and not member.isfile():
        if allow_dirs and member.isdir():
            if not rel or rel == '.':
                return None
            parts = [p for p in rel.split('/') if p]
            if rel.startswith('/') or '\\' in rel or '..' in parts:
                raise RuntimeError('unsafe archive directory path: %s' % name)
            return None
        raise RuntimeError('unexpected archive member type: %s' % name)
    parts = rel.split('/')
    if not rel or rel.startswith('/') or '\\' in rel or any(part in ('', '.', '..') for part in parts):
        raise RuntimeError('unsafe archive member path: %s' % name)
    if member is not None and (member.size < 0 or member.size > max_member_bytes):
        raise RuntimeError('oversized archive member %s: %d bytes' % (name, member.size))
    return rel


def _extract_dir_atomically(archive, target_dir, members=None):
    """Extract `members` (or all archive entries) into staging and move-aside swap onto `target_dir`."""
    parent = os.path.dirname(os.path.abspath(target_dir))
    os.makedirs(parent, exist_ok=True)
    staging = tempfile.mkdtemp(prefix=os.path.basename(target_dir) + '.part-', dir=parent)
    backup = None
    try:
        entries = archive.getmembers() if members is None else members
        for member in entries:
            try:
                archive.extract(member, staging, filter='data')
            except TypeError:
                archive.extract(member, staging)
        if os.path.exists(target_dir):
            backup = tempfile.mkdtemp(prefix=os.path.basename(target_dir) + '.old-', dir=parent)
            os.rmdir(backup)
            os.replace(target_dir, backup)
        try:
            os.replace(staging, target_dir)
        except Exception:
            if backup is not None and os.path.exists(backup) and not os.path.exists(target_dir):
                try:
                    os.replace(backup, target_dir)
                except OSError:
                    pass
            raise
    finally:
        if backup is not None and os.path.isdir(backup):
            shutil.rmtree(backup, ignore_errors=True)
        if os.path.isdir(staging):
            shutil.rmtree(staging, ignore_errors=True)


def restore_cached_archive(
    archive_path,
    target_dir,
    *,
    validate_member=None,
    max_member_bytes=32 * 1024 * 1024,
):
    """Safely extract regular files from `archive_path` into `target_dir` if not already warm."""
    if not os.path.isfile(archive_path):
        return False
    with tarfile.open(archive_path, 'r:gz') as archive:
        validated = []
        for member in archive.getmembers():
            if validate_member is not None:
                validate_member(member)
            rel = _normalize_member_path(
                member.name,
                allow_dirs=True,
                max_member_bytes=max_member_bytes,
                member=member,
            )
            if rel is None:
                continue
            member.name = rel
            validated.append((rel, member))
        expected = [rel for rel, _ in validated]
        if expected and os.path.isdir(target_dir) and all(
            os.path.isfile(os.path.join(target_dir, rel)) for rel in expected
        ):
            return True
        _extract_dir_atomically(archive, target_dir, [member for _, member in validated])
    return bool(expected) and all(
        os.path.isfile(os.path.join(target_dir, rel)) for rel in expected
    )


def css_cache():
    """Restore the vendored stylesheet cache. Returns whether it is complete."""
    return restore_cached_archive(CSS_ARCHIVE, CSS_CACHE)
