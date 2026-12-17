"""Audit source distribution and the installable gallery CLI contract."""

from pathlib import Path
import re
import sys
import tomllib


ROOT = Path(__file__).resolve().parent.parent
PACKAGES = {
    "herogpui-core": ROOT / "crates/herogpui-core",
    "herogpui-theme": ROOT / "crates/herogpui-theme",
    "herogpui-components": ROOT / "crates/herogpui-components",
    "herogpui": ROOT / "crates/herogpui",
    "herogpui-gallery": ROOT / "gallery",
}


# Crates whose own `license` replaces the inherited Apache-2.0 because they
# package third-party assets under other licenses.
OWN_LICENSES = {
    "herogpui-gallery": "Apache-2.0 AND OFL-1.1 AND MIT",
    "herogpui-components": "Apache-2.0 AND ISC AND MIT",
}


def manifest(path):
    with path.open("rb") as source:
        return tomllib.load(source)


def read_lf(path):
    """File bytes with CRLF folded to LF, so comparisons do not depend on the
    checkout's line-ending settings (Windows `core.autocrlf` yields CRLF)."""
    return path.read_bytes().replace(b"\r\n", b"\n")


def contains_license(notice, license_text):
    """True when `notice` embeds `license_text`, ignoring line endings and
    surrounding whitespace."""
    needle = license_text.replace(b"\r\n", b"\n").strip()
    return bool(needle) and needle in notice.replace(b"\r\n", b"\n")


def inherited(package, key):
    value = package.get(key)
    return isinstance(value, dict) and value.get("workspace") is True


SKILL = ROOT / "skills/herogpui/SKILL.md"
LLMS = ROOT / "llms.txt"


def skill_version_errors(skill_text, package_version):
    """The agent skill advertises the release it documents: its frontmatter
    `version` must equal `[workspace.package].version`."""
    match = re.match(r"---\r?\n(.*?)\r?\n---\r?\n", skill_text, re.S)
    if match is None:
        return ["skills/herogpui/SKILL.md has no YAML frontmatter"], None
    found = re.search(r'(?m)^\s+version:\s*"?([^"\s]+)"?\s*$', match.group(1))
    if found is None:
        return ["skills/herogpui/SKILL.md frontmatter has no metadata version"], None
    if found.group(1) != package_version:
        return [
            f"skills/herogpui/SKILL.md version {found.group(1)!r} differs from "
            f"[workspace.package] version {package_version!r}"
        ], found.group(1)
    return [], found.group(1)


def llms_install_errors(llms_text, package_version):
    """`llms.txt`'s install snippet must name the current minor version."""
    major, minor = package_version.split(".")[:2]
    expected = f'herogpui = "{major}.{minor}"'
    pattern = re.compile(rf'^herogpui\s*=\s*"{re.escape(major)}\.{re.escape(minor)}(?:\.\d+)?"$', re.M)
    if not pattern.search(llms_text):
        return [f"llms.txt does not document `{expected}`"]
    return []


def self_test():
    """Prove the SKILL.md version check fails on bad input."""
    good = '---\nname: x\nmetadata:\n  version: "1.2.3"\n---\nbody\n'
    cases = {
        "matching version": (good, "1.2.3", False),
        "stale version": (good, "1.2.4", True),
        "no frontmatter": ("body\n", "1.2.3", True),
        "no version key": ("---\nname: x\n---\nbody\n", "1.2.3", True),
    }
    failures = [
        name for name, (text, version, should_fail) in cases.items()
        if bool(skill_version_errors(text, version)[0]) != should_fail
    ]
    # NOTICE matching must not depend on the checkout's line endings.
    lic = b"Copyright (c) 2022 YANDEX LLC\nPermission is hereby granted\n"
    notice_cases = {
        "notice LF contains license": (b"head\n" + lic + b"tail\n", lic, True),
        "notice CRLF contains LF license": (
            (b"head\n" + lic + b"tail\n").replace(b"\n", b"\r\n"), lic, True),
        "notice LF contains CRLF license": (
            b"head\n" + lic, lic.replace(b"\n", b"\r\n"), True),
        "notice CRLF without license": (b"head\r\nother\r\n", lic, False),
        "empty license never matches": (b"head\n", b"\r\n", False),
    }
    llms_cases = {
        "llms matching minor": ('```toml\nherogpui = "1.2"\n```\n', "1.2.3", False),
        "llms stale minor": ('```toml\nherogpui = "1.1.0"\n```\n', "1.2.3", True),
    }
    failures += [
        name for name, (notice, text, expected) in notice_cases.items()
        if contains_license(notice, text) != expected
    ]
    failures += [
        name for name, (text, version, should_fail) in llms_cases.items()
        if bool(llms_install_errors(text, version)) != should_fail
    ]
    cases = {**cases, **notice_cases, **llms_cases}
    for name in failures:
        print(f"! self-test: {name} misjudged")
    print("self-test FAIL" if failures else f"self-test PASS: {len(cases)} cases")
    return int(bool(failures))


def main():
    errors = []
    workspace = manifest(ROOT / "Cargo.toml")
    shared = workspace["workspace"]["package"]
    expected = {
        "edition": "2024",
        "rust-version": "1.100",
        "license": "Apache-2.0",
        "repository": "https://github.com/Porabuild/HeroGPUI",
    }
    for key, value in expected.items():
        if shared.get(key) != value:
            errors.append(f"workspace.package.{key} must be {value!r}")

    # GPUI must stay a registry dependency. A git dependency anywhere in the
    # workspace makes every crate unpublishable, which is why the published
    # official `gpui` / `gpui_platform` crates are used directly instead of a Zed git revision.
    internal = workspace["workspace"]["dependencies"]
    gpui = internal.get("gpui", {})
    platform = internal.get("gpui_platform", {})
    requirement = gpui.get("version", "")
    for name, dependency in (("gpui", gpui), ("gpui_platform", platform)):
        if dependency.get("git") or dependency.get("path"):
            errors.append(f"{name}: must come from crates.io, not git or a path")
        if dependency.get("package"):
            errors.append(
                f"{name}: must depend on official `{name}` directly, not package rename {dependency.get('package')!r}"
            )
        # The pin is exact: `gpui` 0.3.x is a 0.x release whose minor/patch
        # updates can change renderer/API behavior, so a caret (or any range)
        # would let a downstream build resolve GPUI code no release was tested on.
        pin = dependency.get("version", "")
        if not re.fullmatch(r"=\d+\.\d+\.\d+", pin):
            errors.append(f"{name}: version must be an exact `=X.Y.Z` pin, got {pin!r}")
    if not requirement:
        errors.append("GPUI must pin a published gpui version")
    if platform.get("version") != requirement:
        errors.append("GPUI and gpui_platform versions differ")
    version = requirement.lstrip("=^~")
    locked = manifest(ROOT / "Cargo.lock")["package"]
    # Reject any retired `gpui-pre*` packages and require every official `gpui`,
    # `gpui-macros`, and `gpui_*` crate in the lockfile to resolve to the
    # crates.io registry at the single pinned version. A path- or git-resolved
    # entry means a `[patch]` override crept back in somewhere.
    for entry in locked:
        pkg_name = entry["name"]
        if pkg_name.startswith("gpui-pre"):
            errors.append(f"{pkg_name}: retired gpui-pre package must not appear in Cargo.lock")
            continue
        if pkg_name == "gpui" or pkg_name == "gpui-macros" or pkg_name.startswith("gpui_"):
            if not (entry.get("source") or "").startswith("registry+"):
                errors.append(f"{pkg_name}: lockfile source is not the crates.io registry")
            if version and entry.get("version") != version:
                errors.append(f"{pkg_name}: lockfile version {entry.get('version')!r} is not the pinned {version!r}")
    for name in ("gpui", "gpui_platform"):
        entries = [entry for entry in locked if entry["name"] == name]
        if len(entries) != 1:
            errors.append(f"{name}: lockfile does not resolve to exactly one version")
            continue
        entry = entries[0]
        if version and entry.get("version") != version:
            errors.append(f"{name}: lockfile version is not the pinned {version}")
    if any((entry.get("source") or "").startswith("git+") for entry in locked):
        errors.append("lockfile still contains a git source; the crates cannot be published")
    # No `[patch]` table at all: any override, path or git, would silently
    # change what downstream users build (their own `[patch]` is ignored for
    # published dependencies) or break fresh clones.
    if "patch" in workspace:
        errors.append("workspace carries a [patch] table; vanilla registry GPUI only")
    for name in ("herogpui-core", "herogpui-theme", "herogpui-components", "herogpui"):
        dependency = internal.get(name, {})
        if not dependency.get("version") or not dependency.get("path"):
            errors.append(f"workspace dependency {name} needs both version and path")

    for name, directory in PACKAGES.items():
        data = manifest(directory / "Cargo.toml")
        package = data["package"]
        if package.get("name") != name:
            errors.append(f"{directory}: package name is not {name}")
        # herogpui-components packages the Lucide SVGs (ISC, the Feather-derived
        # icons MIT). The gallery packages OFL fonts and MIT Gravity UI icons.
        own_license = OWN_LICENSES.get(name)
        if own_license is not None:
            if package.get("license") != own_license:
                errors.append(f"{name}: license must be {own_license!r}")
        elif not inherited(package, "license"):
            errors.append(f"{name}: license is not inherited from workspace.package")
        for key in (
            "version",
            "edition",
            "rust-version",
            "readme",
            "repository",
            "keywords",
            "categories",
        ):
            if not inherited(package, key):
                errors.append(f"{name}: {key} is not inherited from workspace.package")
        if package.get("publish") is False:
            errors.append(f"{name}: publish is disabled")

        notice = directory / "NOTICE"
        if not notice.is_file():
            errors.append(f"{name}: NOTICE is missing")
        local_license = directory / "LICENSE"
        license_file = package.get("license-file")
        resolved_license = (
            (directory / license_file).resolve() if license_file else local_license
        )
        if not resolved_license.is_file():
            errors.append(f"{name}: packaged Apache license text is missing")

    # The Lucide license travels with everything that embeds the icons: the
    # components crate packages it beside the SVGs, the release attaches it
    # as LICENSE-lucide, and the website serves a byte-identical copy.
    lucide = PACKAGES["herogpui-components"] / "assets/lucide/LICENSE"
    site_copy = ROOT / "web/public/LICENSE-lucide.txt"
    if not lucide.is_file():
        errors.append("herogpui-components: assets/lucide/LICENSE is missing")
    elif not site_copy.is_file() or read_lf(site_copy) != read_lf(lucide):
        errors.append("web/public/LICENSE-lucide.txt is not a copy of the Lucide license")

    components = manifest(PACKAGES["herogpui-components"] / "Cargo.toml")
    if "gallery-source" not in components.get("features", {}):
        errors.append("herogpui-components: gallery-source feature is missing")

    gallery = manifest(PACKAGES["herogpui-gallery"] / "Cargo.toml")
    binaries = gallery.get("bin", [])
    if not any(binary.get("name") == "herogpui-gallery" for binary in binaries):
        errors.append("herogpui-gallery: installable herogpui-gallery binary is missing")
    gallery_components = gallery.get("dependencies", {}).get("herogpui-components", {})
    if "gallery-source" not in gallery_components.get("features", []):
        errors.append("herogpui-gallery: gallery-source feature is not enabled")

    gallery_sources = "\n".join(
        path.read_text(encoding="utf-8")
        for path in (PACKAGES["herogpui-gallery"] / "src").rglob("*.rs")
    )
    if "../crates/herogpui-" in gallery_sources:
        errors.append("herogpui-gallery: source still reaches outside its package")

    ci = (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
    release = (ROOT / ".github/workflows/release.yml").read_text(encoding="utf-8")
    if "cargo install --path gallery" not in ci:
        errors.append("CI does not exercise Cargo installation of the gallery CLI")
    if "cargo build --locked --release -p herogpui-gallery" not in release:
        errors.append("release workflow does not build the gallery binary")
    # Nothing ships unless the full CI gate passed for the tagged commit.
    if "workflow_call:" not in ci or "uses: ./.github/workflows/ci.yml" not in release:
        errors.append("release workflow does not run the full CI workflow before publishing")
    if "LICENSE-lucide" not in release:
        errors.append("release workflow does not attach the Lucide license")
    gravity = ROOT / "web/public/LICENSE-gravity-ui.txt"
    if not gravity.is_file() or b"Copyright (c) 2022 YANDEX LLC" not in read_lf(gravity):
        errors.append("website is missing the Gravity UI license")
    else:
        for directory in (ROOT, PACKAGES["herogpui-gallery"]):
            notice = directory / "NOTICE"
            if not notice.is_file() or not contains_license(notice.read_bytes(), gravity.read_bytes()):
                errors.append(f"{directory}: NOTICE must include the Gravity UI license")
    fonts = PACKAGES["herogpui-gallery"] / "assets/fonts/OFL.txt"
    web_fonts = ROOT / "web/public/LICENSE-fonts.txt"
    if not fonts.is_file() or not web_fonts.is_file() or read_lf(fonts) != read_lf(web_fonts):
        errors.append("gallery and website must ship the same font license")
    if "gallery/assets/fonts/OFL.txt" not in release:
        errors.append("release workflow does not attach the font license")
    if "needs: [plan, ci, github-release]" not in release:
        errors.append("publish-crates does not depend on the CI gate")
    # Public-API breaks are caught by cargo-semver-checks, not only by review:
    # on pull requests in CI, and in the release before the immutable GitHub
    # Release (and so before any publish) exists.
    if "cargo semver-checks" not in ci:
        errors.append("CI does not run cargo semver-checks on pull requests")
    if "cargo semver-checks" not in release:
        errors.append("release workflow does not run cargo semver-checks")
    if "needs: [plan, prepare-release, semver]" not in release:
        errors.append("github-release does not depend on the semver check")
    if "bash .shots/lint.sh" not in ci:
        errors.append("CI does not run the lint gate (.shots/lint.sh)")

    # MSRV. There is no separate MSRV job because the pinned toolchain *is*
    # the MSRV: every job builds on rust-toolchain.toml's channel. That only
    # holds while the channel is a release of `rust-version`, and clippy's
    # `msrv` mirrors the same value; the day either drifts, a real MSRV job
    # (or a pin bump) is needed, so this fails instead of letting CI quietly
    # stop testing the advertised minimum.
    msrv = shared.get("rust-version", "")
    toolchain = manifest(ROOT / "rust-toolchain.toml").get("toolchain", {})
    channel = toolchain.get("channel", "")
    if not re.fullmatch(r"\d+\.\d+\.\d+", channel):
        errors.append(f"rust-toolchain.toml: channel must pin an exact release, got {channel!r}")
    elif channel.rsplit(".", 1)[0] != msrv:
        errors.append(
            f"rust-toolchain.toml channel {channel} is not a {msrv} release; CI no longer "
            "builds on the MSRV, so add an MSRV job or move rust-version with the pin"
        )
    clippy_msrv = manifest(ROOT / "clippy.toml").get("msrv")
    if clippy_msrv != msrv:
        errors.append(f"clippy.toml msrv {clippy_msrv!r} differs from rust-version {msrv!r}")

    # The facade contract: `herogpui` must carry GPUI itself, so a consumer's
    # dependency list is one line. Both GPUI crates are therefore mandatory --
    # not optional, not behind a feature -- and every layer below the facade is
    # optional so the crate still compiles with `--no-default-features`.
    facade = manifest(PACKAGES["herogpui"] / "Cargo.toml")
    facade_features = facade.get("features", {})
    facade_deps = facade.get("dependencies", {})
    for name in ("gpui", "gpui_platform"):
        dependency = facade_deps.get(name)
        if dependency is None:
            errors.append(f"herogpui: {name} must be a direct dependency of the facade")
        elif isinstance(dependency, dict) and dependency.get("optional"):
            errors.append(
                f"herogpui: {name} must not be optional; the facade exists so a "
                "consumer never names it"
            )
    if facade_features.get("default") != ["components"]:
        errors.append('herogpui: default features must be ["components"]')
    for feature, requires in (
        ("components", "theme"),
        ("theme", "core"),
    ):
        if requires not in facade_features.get(feature, []):
            errors.append(f"herogpui: feature {feature} must imply {requires}")
    for name in ("herogpui-core", "herogpui-theme", "herogpui-components"):
        dependency = facade_deps.get(name, {})
        if not (isinstance(dependency, dict) and dependency.get("optional")):
            errors.append(
                f"herogpui: {name} must be optional so --no-default-features compiles"
            )
    for feature, forwarded in (
        (
            "test-support",
            ("gpui/test-support", "gpui_platform/test-support", "herogpui-components?/test-support"),
        ),
        ("profiler", ("gpui/profiler",)),
        ("serde", ("theme", "herogpui-theme/serde")),
    ):
        enabled = facade_features.get(feature, [])
        for target in forwarded:
            if target not in enabled:
                errors.append(f"herogpui: feature {feature} must forward {target}")

    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    if "cargo install --path gallery --locked" not in readme:
        errors.append("README does not document cargo install --path gallery --locked")
    # The facade is on crates.io; the documented install is the registry
    # dependency at the current minor version, the only line a consumer adds.
    major, minor = workspace["workspace"]["package"]["version"].split(".")[:2]
    registry_dep = f'herogpui = "{major}.{minor}"'
    if registry_dep not in readme:
        errors.append(f"README does not document `{registry_dep}`")
    if "not on crates.io" in readme:
        errors.append("README still says herogpui is not on crates.io")
    # One dependency is a claim a reader can check, so check it. A README that
    # tells a basic app consumer to add `gpui-pre*` or `gpui`/`gpui_platform`
    # inside `[dependencies]` has reintroduced the multi-dependency install the
    # facade replaced (while `[dev-dependencies]` `gpui` notes for
    # `#[gpui::test]` remain allowed).
    if "gpui-pre" in readme:
        errors.append("README still mentions retired `gpui-pre` package names")
    for command in ("cargo add gpui", "cargo add gpui_platform"):
        if command in readme:
            errors.append(
                f"README instructs consumers to run `{command}`; the facade re-exports "
                "GPUI so herogpui is the only dependency a consumer adds"
            )
    for block in readme.split("```")[1::2]:
        if not block.lstrip().startswith("toml"):
            continue
        body = block.split("\n", 1)[1] if "\n" in block else ""
        section = None
        for line in body.splitlines():
            stripped = line.strip()
            if stripped.startswith("["):
                section = stripped
                continue
            if section != "[dependencies]":
                continue
            name = line.split("=", 1)[0].strip()
            if name in ("gpui", "gpui_platform"):
                errors.append(
                    f"README's [dependencies] block names {name}; the facade re-exports "
                    "GPUI so herogpui is the only dependency a consumer adds"
                )

    skill_errors, skill_version = skill_version_errors(
        SKILL.read_text(encoding="utf-8"), shared["version"]
    )
    errors.extend(skill_errors)
    errors.extend(llms_install_errors(LLMS.read_text(encoding="utf-8"), shared["version"]))

    print(f"source packages      : {len(PACKAGES)}")
    print(f"skill version        : {skill_version} (workspace {shared['version']})")
    print(f"library install      : {registry_dep} (the only dependency)")
    print(f"facade features      : {' '.join(sorted(facade_features))}")
    print(f"msrv                 : {msrv} (toolchain pin {channel or 'missing'})")
    print("gallery install      : cargo install --path gallery --locked")
    print("license contract     : Apache-2.0 + NOTICE (components + ISC AND MIT, gallery + OFL-1.1 AND MIT)")
    print(f"PACKAGING ERRORS     : {len(errors)}")
    for error in errors:
        print(f"- {error}")
    return int(bool(errors))


if __name__ == "__main__":
    if "--self-test" in sys.argv[1:]:
        sys.exit(self_test())
    sys.exit(main())
