"""Native-surface capture driver (macOS and Windows): build, launch, drive, capture.

    python3 .shots/native_capture.py --page Button --section Usage \
        --preview component --specimen btn-usage \
        --theme light --theme dark \
        --out-template 'docs/parity/evidence/native-button-usage/native-usage-{theme}.png'

Two backends share one session, one control protocol and one output
contract (PNG plus a provenance JSON beside it). macOS uses GPUI Metal
readback (default) or `screencapture`; Windows (`--method printwindow`, the
default there) launches this checkout's stamped launcher off-screen and reads
the window's client area with `PrintWindow(PW_RENDERFULLCONTENT)`. The
protocol, in order:

1. Build `herogpui-gallery` through Cargo when stale (Cargo itself is the
   staleness oracle; a fresh build is a no-op) and resolve the image from
   `gallery/Cargo.toml`'s `[[bin]]` plus `cargo metadata`'s target directory
   -- never from an assumed path.
2. Launch detached (unfocused unless --foreground) with a per-run
   `HEROGPUI_CONTROL` file, without touching the caller's environment.
3. Publish complete UTF-8 requests by atomic replacement -- the exact
   semantics of `.shots/control.ps1` -- and wait for the case-sensitive
   `seq` in `.ack`, or surface the matching `seq`/`error` record from
   `.error`.
4. Read back the hidden GPUI window's Metal scene after the requested
   frame. --method window instead uses screencapture on the child window.
   Verify pixels and record the capture method and provenance.
5. Stop the child and remove the temporary control and capture files.

The optional window method needs Screen Recording permission. See
`.shots/native_capture.md` for timing, input and provenance.
"""
from __future__ import annotations

import argparse
import csv
import ctypes
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
import uuid
import zlib

from interaction_inventory import CATALOG, EXAMPLES, ROOT, gallery_section_id, write_json_atomic

DRIVER = ".shots/native_capture.py"
PROVENANCE_SCHEMA = "herogpui-native-capture/1"
METHOD_METAL = "GPUI Metal render_to_image"
METHOD_SCREENCAPTURE = "screencapture -l<window-id> -x -o"
METHOD_PRINTWINDOW = "PrintWindow(PW_RENDERFULLCONTENT) client area"
# Methods each host offers; the first is that host's default.
HOST_METHODS = {"darwin": ("metal", "window"), "win32": ("printwindow",)}
DEFAULT_OUT_TEMPLATE = ".shots/~native-{n}.png"
# Matches Wait-GalleryControl's default in .shots/control.ps1.
DEFAULT_ACK_TIMEOUT_MS = 3600
WINDOW_TIMEOUT_S = 20.0

# One gallery package, one binary image; the name comes from the manifest so
# a rename cannot leave a driver launching a stale path behind.
GALLERY_MANIFEST = ROOT / "gallery" / "Cargo.toml"


class DriverError(RuntimeError):
    """A loud, named failure -- missing input is not an empty passing result."""


class CaptureError(DriverError):
    """The gallery rendered, but the window image could not be trusted."""


# -- the control protocol (port of .shots/control.ps1) ------------------------


def control_lines(seq, page=None, section=None, specimen=None, theme=None,
                  overlays=None, reset=None, preview=None, motion=None, input_steps=None):
    """One complete request in the field order the PowerShell drivers use.

    Omitted fields stay omitted: the gallery preserves an absent `page`,
    `preview` and `motion`, and resets `section`, `theme` and `overlays` to
    their defaults. `seq` must be nonempty and new for every request.
    """
    lines = [f"seq={seq}"]
    for key, value in (
        ("page", page),
        ("section", section),
        ("specimen", specimen),
        ("theme", theme),
        ("overlays", overlays),
        ("reset", reset),
        ("preview", preview),
        ("motion", motion),
        ("input", input_steps),
    ):
        if value is not None:
            lines.append(f"{key}={value}")
    return lines


def result_paths(path):
    """The sibling result files: `control.txt` produces `control.ack`/`control.error`."""
    path = Path(path)
    return path.with_suffix(".ack"), path.with_suffix(".error")


def write_control(path, lines):
    """Publish a complete UTF-8 request by atomic replacement.

    A sibling temporary file keeps readers from seeing a partial sequence
    number with the previous page's defaults; the previous `.ack`/`.error`
    files are retired before the new request appears, so a result can only
    ever answer the sequence currently published.
    """
    path = Path(path)
    ack, error = result_paths(path)
    temporary = path.with_name(f"{path.name}.{uuid.uuid4().hex}.tmp")
    try:
        # UTF-8 without a BOM: the reader is byte-exact, and a BOM would
        # become part of the first key.
        # Bytes, not write_text: text mode would turn each \n into \r\n on
        # Windows, and the reader is byte-exact.
        temporary.write_bytes("\n".join(lines).encode("utf-8"))
        ack.unlink(missing_ok=True)
        error.unlink(missing_ok=True)
        temporary.replace(path)
    finally:
        temporary.unlink(missing_ok=True)


def wait_ack(path, seq, still_running, timeout_ms=DEFAULT_ACK_TIMEOUT_MS,
             poll_ms=50):
    """Wait for the case-sensitive sequence in `.ack`, or surface `.error`.

    The acknowledgement is scheduled from the requested render and delivered
    on a later frame, so polling is the correct way to observe it; a fixed
    timer cannot establish that ordering. `still_running` is a callable so
    tests can stand in for the child process.
    """
    ack, error = result_paths(path)
    deadline = time.monotonic() + timeout_ms / 1000.0
    while time.monotonic() < deadline:
        if not still_running():
            return False, "gallery exited before acknowledging"
        reported = []
        try:
            reported = error.read_text(encoding="utf-8").splitlines()
        except OSError:
            pass
        if reported and reported[0] == f"seq={seq}":
            return False, " ".join(reported)
        try:
            seen = ack.read_text(encoding="utf-8")
        except OSError:
            seen = ""
        if seen and seen.strip() == seq:
            return True, ""
        time.sleep(poll_ms / 1000.0)
    return False, f"no rendered-frame acknowledgement for {seq}"


# -- binary resolution and build ------------------------------------------------


def gallery_bin_name(manifest=GALLERY_MANIFEST):
    """The gallery's binary image name, read from its `[[bin]]` table."""
    parsed = tomllib.loads(Path(manifest).read_text(encoding="utf-8"))
    names = sorted({entry["name"] for entry in (parsed.get("bin") or [])})
    if len(names) != 1:
        raise DriverError(
            f"{manifest} must declare exactly one [[bin]] (found {names or 'none'})")
    return names[0]


def cargo_target_dir(repo=ROOT):
    result = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        cwd=repo, capture_output=True, text=True, encoding='utf-8',
    )
    if result.returncode != 0:
        raise DriverError(f"cargo metadata failed: {result.stderr.strip()}")
    return Path(json.loads(result.stdout)["target_directory"])


def resolve_binary(repo=ROOT, release=False, manifest=GALLERY_MANIFEST):
    """Where Cargo writes the gallery image for this profile."""
    profile = "release" if release else "debug"
    binary = cargo_target_dir(repo) / profile / gallery_bin_name(manifest)
    if not binary.is_file():
        raise DriverError(
            f"gallery binary missing at {binary} -- build it first: "
            "cargo build -p herogpui-gallery")
    return binary


def build_gallery(repo=ROOT, release=False, metal=True):
    """Build the gallery package; Cargo decides what is stale."""
    command = ["cargo", "build", "-p", "herogpui-gallery"]
    if metal:
        command.extend(["--features", "native-capture"])
    if release:
        command.append("--release")
    result = subprocess.run(command, cwd=repo)
    if result.returncode != 0:
        raise DriverError(
            f"build failed ({result.returncode}) -- do not trust captures taken after this")
    return resolve_binary(repo, release=release)


# -- window discovery (the framework load lives in the function, so importing
#    this module and running its unit tests works on any host) -------------------


def onscreen_windows():
    """Every normal on-screen window of every process, via CGWindowList.

    Reads CoreGraphics through ctypes because pyobjc is not a dependency of
    this repository. Titles are only populated when the calling process holds
    Screen Recording permission; discovery never relies on them.
    """
    if sys.platform != "darwin":
        raise DriverError("window discovery requires macOS (this is a native driver)")

    class CGRect(ctypes.Structure):
        _fields_ = [
            ("x", ctypes.c_double), ("y", ctypes.c_double),
            ("width", ctypes.c_double), ("height", ctypes.c_double),
        ]

    cg = ctypes.cdll.LoadLibrary(
        "/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")
    cf = ctypes.cdll.LoadLibrary(
        "/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")
    cg.CGWindowListCopyWindowInfo.restype = ctypes.c_void_p
    cg.CGWindowListCopyWindowInfo.argtypes = [ctypes.c_uint32, ctypes.c_uint32]
    cf.CFArrayGetCount.restype = ctypes.c_long
    cf.CFArrayGetCount.argtypes = [ctypes.c_void_p]
    cf.CFArrayGetValueAtIndex.restype = ctypes.c_void_p
    cf.CFArrayGetValueAtIndex.argtypes = [ctypes.c_void_p, ctypes.c_long]
    cf.CFDictionaryGetValue.restype = ctypes.c_void_p
    cf.CFDictionaryGetValue.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    cf.CFStringGetLength.restype = ctypes.c_long
    cf.CFStringGetLength.argtypes = [ctypes.c_void_p]
    cf.CFStringGetCString.restype = ctypes.c_bool
    cf.CFStringGetCString.argtypes = [
        ctypes.c_void_p, ctypes.c_char_p, ctypes.c_long, ctypes.c_uint32]
    cf.CFNumberGetValue.restype = ctypes.c_bool
    cf.CFNumberGetValue.argtypes = [ctypes.c_void_p, ctypes.c_long, ctypes.c_void_p]
    cf.CFRelease.argtypes = [ctypes.c_void_p]
    cg.CGRectMakeWithDictionaryRepresentation.restype = ctypes.c_bool
    cg.CGRectMakeWithDictionaryRepresentation.argtypes = [
        ctypes.c_void_p, ctypes.POINTER(CGRect)]

    def constant(name):
        return ctypes.c_void_p.in_dll(cg, name).value

    def cfstring(pointer):
        if not pointer:
            return None
        length = cf.CFStringGetLength(pointer)
        buffer = ctypes.create_string_buffer(length * 4 + 1)
        if cf.CFStringGetCString(pointer, buffer, len(buffer), 0x08000100):
            return buffer.value.decode("utf-8")
        return None

    def cfnumber(pointer):
        if not pointer:
            return None
        value = ctypes.c_int64(0)
        if cf.CFNumberGetValue(pointer, 4, ctypes.byref(value)):
            return value.value
        return None

    # kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements
    array = cg.CGWindowListCopyWindowInfo(1 | 16, 0)
    windows = []
    try:
        for index in range(cf.CFArrayGetCount(array)):
            entry = cf.CFArrayGetValueAtIndex(array, index)
            bounds_rect = CGRect()
            bounds_value = cf.CFDictionaryGetValue(
                entry, constant("kCGWindowBounds"))
            if not bounds_value or not cg.CGRectMakeWithDictionaryRepresentation(
                    bounds_value, ctypes.byref(bounds_rect)):
                continue
            windows.append({
                "id": cfnumber(cf.CFDictionaryGetValue(entry, constant("kCGWindowNumber"))),
                "pid": cfnumber(cf.CFDictionaryGetValue(entry, constant("kCGWindowOwnerPID"))),
                "owner": cfstring(cf.CFDictionaryGetValue(entry, constant("kCGWindowOwnerName"))),
                "title": cfstring(cf.CFDictionaryGetValue(entry, constant("kCGWindowName"))),
                "layer": cfnumber(cf.CFDictionaryGetValue(entry, constant("kCGWindowLayer"))),
                "bounds": {
                    "x": bounds_rect.x, "y": bounds_rect.y,
                    "w": bounds_rect.width, "h": bounds_rect.height,
                },
            })
    finally:
        cf.CFRelease(array)
    return windows


def choose_window(windows, pid):
    """The gallery's own content window: matching pid, normal layer.

    The pid is authoritative because the driver launched the process; a title
    match is neither required (titles are redacted without permission) nor
    safe (another app's window can carry the same words).
    """
    candidates = [
        window for window in windows
        if window["pid"] == pid and window["layer"] == 0 and window["id"]
    ]
    if not candidates:
        return None
    return sorted(candidates, key=lambda window: window["id"])[0]


# -- PNG verification (stdlib: this repository has no PIL dependency) -----------


def png_scanlines(path):
    """Read the raw filtered scanlines of a non-interlaced 8-bit capture."""
    data = Path(path).read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise CaptureError(f"{path} is not a PNG")
    offset = 8
    header = None
    compressed = b""
    while offset + 8 <= len(data):
        length = int.from_bytes(data[offset:offset + 4], "big")
        kind = data[offset + 4:offset + 8]
        body = data[offset + 8:offset + 8 + length]
        offset += 12 + length
        if kind == b"IHDR":
            header = body
        elif kind == b"IDAT":
            compressed += body
        elif kind == b"IEND":
            break
    if header is None:
        raise CaptureError(f"{path} has no IHDR")
    width = int.from_bytes(header[0:4], "big")
    height = int.from_bytes(header[4:8], "big")
    bit_depth, color_type, interlace = header[8], header[9], header[12]
    if interlace != 0:
        raise CaptureError(f"{path} is interlaced; refusing to guess at it")
    if bit_depth != 8 or color_type not in (0, 2, 3, 4, 6):
        raise CaptureError(
            f"{path} uses bit depth {bit_depth}, color type {color_type}; unsupported")
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[color_type]
    try:
        raw = zlib.decompress(compressed)
    except zlib.error as decode_error:
        raise CaptureError(f"{path} could not be decoded: {decode_error}") from decode_error

    stride = width * channels
    if len(raw) < height * (stride + 1):
        raise CaptureError(f"{path} image data is truncated")
    if width == 0 or height == 0:
        raise CaptureError(f"{path} has zero dimensions")
    return width, height, channels, raw


def png_decoded_prefixes(path, sample_pixels=96):
    """Return the reconstructed left edge for callers inspecting scanlines."""
    width, height, channels, raw = png_scanlines(path)
    stride = width * channels
    span = min(width, sample_pixels) * channels
    bpp = channels
    rows = []
    previous = bytearray(span)
    for y in range(height):
        row = y * (stride + 1)
        filter_kind = raw[row]
        line = bytearray(raw[row + 1:row + 1 + span])
        # Undo the filter over the sampled prefix. Every predictor needs only
        # the left, upper and upper-left bytes, all inside the prefix.
        if filter_kind == 1:
            for i in range(bpp, span):
                line[i] = (line[i] + line[i - bpp]) & 0xFF
        elif filter_kind == 2:
            for i in range(span):
                line[i] = (line[i] + previous[i]) & 0xFF
        elif filter_kind == 3:
            for i in range(span):
                left = line[i - bpp] if i >= bpp else 0
                line[i] = (line[i] + (left + previous[i]) // 2) & 0xFF
        elif filter_kind == 4:
            for i in range(span):
                a = line[i - bpp] if i >= bpp else 0
                b = previous[i]
                c = previous[i - bpp] if i >= bpp else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                predictor = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[i] = (line[i] + predictor) & 0xFF
        elif filter_kind != 0:
            raise CaptureError(f"{path} row {y} has unknown filter {filter_kind}")
        rows.append(bytes(line))
        previous = line
    return width, height, rows


def png_summary(path):
    """Check every pixel, including centered previews on a solid stage.

    For a constant image each scanline filter has exactly one encoding.
    Compare against those encodings in bulk instead of reconstructing
    millions of individual channel values in Python.
    """
    width, height, channels, raw = png_scanlines(path)
    stride = width * channels
    # The top left pixel has no predictors under any of the five filters.
    pixel = raw[1:1 + channels]
    solid = pixel * width
    zeros = bytes(stride)
    sub = pixel + zeros[channels:]
    # Average predicts floor(value / 2) where just one neighbor exists.
    half = bytes((value + 1) // 2 for value in pixel)
    # None, Sub, Up, Average, Paeth. On later rows Paeth predicts the
    # previous pixel value even at x=0, where only the upper neighbor exists.
    first = (solid, sub, solid, pixel + half * (width - 1), sub)
    later = (solid, sub, zeros, half + zeros[channels:], zeros)
    uniform = True
    for y in range(height):
        start = y * (stride + 1)
        kind = raw[start]
        if kind > 4:
            raise CaptureError(f"{path} row {y} has unknown filter {kind}")
        if uniform:
            uniform = raw.startswith((first if y == 0 else later)[kind], start + 1)
    return {"width": width, "height": height, "uniform": uniform}


# -- capture --------------------------------------------------------------------


def capture_metal(control, out_path, pid):
    """Consume the acknowledged frame before publishing the next request."""
    png = control.with_suffix(".png")
    try:
        dpr = float(control.with_suffix(".scale").read_text(encoding="utf-8"))
        summary = png_summary(png)
    except (OSError, ValueError) as error:
        raise CaptureError(
            f"missing or invalid Metal frame (build with --features native-capture): {error}"
        ) from error
    if not math.isfinite(dpr) or dpr <= 0:
        raise CaptureError(f"invalid Metal scale factor: {dpr}")
    if summary["uniform"]:
        raise CaptureError("Metal capture is uniform/blank")
    width, height = summary["width"] / dpr, summary["height"] / dpr
    window = {"id": None, "pid": pid, "owner": "herogpui-gallery", "title": None,
              "bounds": {"w": width, "h": height}}
    out_path.parent.mkdir(parents=True, exist_ok=True)
    # The temporary directory and output can live on different volumes.
    staging = out_path.with_name(f"{out_path.name}.{uuid.uuid4().hex}.tmp")
    try:
        staging.write_bytes(png.read_bytes())
        staging.replace(out_path)
    finally:
        staging.unlink(missing_ok=True)
    return window, {
        "method": METHOD_METAL,
        "png": summary, "dpr": dpr, "logical": {"width": width, "height": height},
    }


def capture_window(window, out_path):
    """Photograph one window with `screencapture -l<id> -x -o` and verify it.

    `-l` reads the window's own backing store rather than the screen, `-x`
    silences the capture sound, and `-o` drops the drop shadow so the PNG is
    exactly the window. The verification exists because a Screen Recording
    denial does not fail the command -- it silently produces a uniform frame
    or the desktop wallpaper instead of the window.
    """
    out_path = Path(out_path)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    result = subprocess.run(
        ["screencapture", "-x", "-o", f"-l{window['id']}", str(out_path)],
        capture_output=True, text=True,
        # screencapture's stderr is diagnostic only; never fail on a stray byte.
        encoding='utf-8', errors='replace',
    )
    if result.returncode != 0 or not out_path.is_file():
        detail = (result.stderr or result.stdout).strip() or "no output"
        raise CaptureError(
            f"screencapture -l{window['id']} failed ({result.returncode}): {detail}")
    summary = png_summary(out_path)
    if summary["uniform"]:
        raise CaptureError(
            f"capture of window {window['id']} is uniform/blank -- Screen Recording "
            "permission is likely missing for this process; grant it to the host "
            "terminal or app, or fall back to the computer-use screenshot path "
            "(see .shots/native_capture.md)")
    bounds = window["bounds"]
    if bounds["w"] <= 0 or bounds["h"] <= 0:
        raise CaptureError(f"window {window['id']} reports degenerate bounds {bounds}")
    png_ratio = summary["width"] / summary["height"]
    bounds_ratio = bounds["w"] / bounds["h"]
    if abs(png_ratio - bounds_ratio) / bounds_ratio > 0.02:
        raise CaptureError(
            f"capture {summary['width']}x{summary['height']} does not match window "
            f"bounds {bounds['w']:.0f}x{bounds['h']:.0f} -- the frame may not be "
            "this window's content")
    dpr = summary["width"] / bounds["w"]
    return {
        "png": summary,
        "dpr": dpr,
        "logical": {"width": summary["width"] / dpr, "height": summary["height"] / dpr},
    }


# -- Windows backend: stamped launcher + PrintWindow ----------------------------


def write_png_rgba(path, width, height, rgba):
    """Write an 8-bit RGBA PNG with stdlib only (filter 0, like `write_png` in tests)."""
    if len(rgba) != width * height * 4 or width <= 0 or height <= 0:
        raise CaptureError(f"pixel buffer does not match {width}x{height}")
    stride = width * 4
    raw = b"".join(b"\x00" + rgba[y * stride:(y + 1) * stride] for y in range(height))

    def chunk(kind, body):
        return (len(body).to_bytes(4, "big") + kind + body
                + zlib.crc32(kind + body).to_bytes(4, "big"))

    ihdr = width.to_bytes(4, "big") + height.to_bytes(4, "big") + bytes([8, 6, 0, 0, 0])
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    staging = path.with_name(f"{path.name}.{uuid.uuid4().hex}.tmp")
    try:
        staging.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr)
                            + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))
        staging.replace(path)
    finally:
        staging.unlink(missing_ok=True)


def bgra_crop_to_rgba(data, full_width, x0, y0, width, height):
    """Crop a top-down BGRA bitmap to a rectangle and return opaque RGBA bytes.

    GDI hands back BGRA with an undefined alpha channel (DirectComposition
    surfaces often leave it zero), so alpha is forced opaque.
    """
    stride = full_width * 4
    if x0 < 0 or y0 < 0 or width <= 0 or height <= 0 or x0 + width > full_width \
            or (y0 + height) * stride > len(data):
        raise CaptureError(
            f"crop {width}x{height}+{x0}+{y0} lies outside the {full_width}-px-wide bitmap")
    rows = bytearray()
    for y in range(y0, y0 + height):
        start = y * stride + x0 * 4
        rows += data[start:start + width * 4]
    rows[0::4], rows[2::4] = rows[2::4], rows[0::4]
    rows[3::4] = b"\xff" * (width * height)
    return bytes(rows)


def choose_win_window(candidates):
    """The gallery's content window: the visible top-level window with the largest client."""
    usable = [c for c in candidates if c["client_px"][0] > 0 and c["client_px"][1] > 0]
    if not usable:
        return None
    return max(usable, key=lambda c: (c["client_px"][0] * c["client_px"][1], -c["id"]))


class _Win32:
    """ctypes bindings, created on first use so importing works on any host."""

    def __init__(self):
        from ctypes import wintypes
        self.wintypes = wintypes
        self.user32 = ctypes.WinDLL("user32", use_last_error=True)
        self.gdi32 = ctypes.WinDLL("gdi32", use_last_error=True)
        user32, gdi32, w = self.user32, self.gdi32, wintypes
        handle = ctypes.c_void_p
        self.enum_proc = ctypes.WINFUNCTYPE(w.BOOL, handle, w.LPARAM)
        user32.EnumWindows.argtypes = [self.enum_proc, w.LPARAM]
        user32.GetWindowThreadProcessId.argtypes = [handle, ctypes.POINTER(w.DWORD)]
        user32.IsWindowVisible.argtypes = [handle]
        user32.GetClientRect.argtypes = [handle, ctypes.POINTER(w.RECT)]
        user32.GetWindowRect.argtypes = [handle, ctypes.POINTER(w.RECT)]
        user32.ClientToScreen.argtypes = [handle, ctypes.POINTER(w.POINT)]
        user32.GetDpiForWindow.argtypes = [handle]
        user32.GetDpiForWindow.restype = w.UINT
        user32.GetWindowTextW.argtypes = [handle, w.LPWSTR, ctypes.c_int]
        user32.SetWindowPos.argtypes = [handle, handle, ctypes.c_int, ctypes.c_int,
                                        ctypes.c_int, ctypes.c_int, w.UINT]
        user32.PrintWindow.argtypes = [handle, handle, w.UINT]
        user32.GetDC.argtypes = [handle]
        user32.GetDC.restype = handle
        user32.ReleaseDC.argtypes = [handle, handle]
        gdi32.CreateCompatibleDC.argtypes = [handle]
        gdi32.CreateCompatibleDC.restype = handle
        gdi32.CreateCompatibleBitmap.argtypes = [handle, ctypes.c_int, ctypes.c_int]
        gdi32.CreateCompatibleBitmap.restype = handle
        gdi32.SelectObject.argtypes = [handle, handle]
        gdi32.SelectObject.restype = handle
        gdi32.GetDIBits.argtypes = [handle, handle, w.UINT, w.UINT, ctypes.c_void_p,
                                    ctypes.c_void_p, w.UINT]
        gdi32.DeleteObject.argtypes = [handle]
        gdi32.DeleteDC.argtypes = [handle]
        try:  # physical pixels for every rect this process reads
            user32.SetProcessDpiAwarenessContext.argtypes = [handle]
            user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
        except (AttributeError, OSError):
            pass

    def metrics(self, hwnd):
        """Window rect, client rect and client origin in physical pixels, and the DPI scale."""
        w = self.wintypes
        window, client, origin = w.RECT(), w.RECT(), w.POINT(0, 0)
        if not (self.user32.GetWindowRect(hwnd, ctypes.byref(window))
                and self.user32.GetClientRect(hwnd, ctypes.byref(client))
                and self.user32.ClientToScreen(hwnd, ctypes.byref(origin))):
            raise CaptureError(f"window {hwnd} is gone")
        dpi = self.user32.GetDpiForWindow(hwnd) or 96
        return {
            "window_px": (window.right - window.left, window.bottom - window.top),
            "client_px": (client.right - client.left, client.bottom - client.top),
            "client_offset_px": (origin.x - window.left, origin.y - window.top),
            "dpr": dpi / 96.0,
        }


_WIN32 = None


def win32():
    global _WIN32
    if sys.platform != "win32":
        raise DriverError("the PrintWindow backend requires Windows")
    if _WIN32 is None:
        _WIN32 = _Win32()
    return _WIN32


def windows_gallery_windows(pid):
    """Visible top-level windows owned by `pid`, with client size and DPI scale."""
    api = win32()
    found = []

    def visit(hwnd, _):
        owner = api.wintypes.DWORD()
        api.user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid and api.user32.IsWindowVisible(hwnd):
            try:
                measured = api.metrics(hwnd)
            except CaptureError:
                return True
            title = ctypes.create_unicode_buffer(256)
            api.user32.GetWindowTextW(hwnd, title, 256)
            dpr = measured["dpr"]
            width, height = measured["client_px"]
            found.append({
                "id": hwnd or 0, "pid": pid, "owner": "herogpui-gallery",
                "title": title.value or None, "layer": 0,
                "client_px": (width, height), "dpr": dpr,
                "bounds": {"x": 0.0, "y": 0.0, "w": width / dpr, "h": height / dpr},
            })
        return True

    api.user32.EnumWindows(api.enum_proc(visit), 0)
    return found


def park_offscreen(hwnd):
    """Move the window far off-screen without activating or resizing it.

    Off-screen windows keep rendering; only minimizing stops that.
    """
    # SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE
    win32().user32.SetWindowPos(hwnd, None, -32000, -32000, 0, 0, 0x0001 | 0x0004 | 0x0010)


def find_windows_window(pid):
    return choose_win_window(windows_gallery_windows(pid))


def capture_printwindow(window, out_path):
    """Read the window's client area with `PrintWindow(PW_RENDERFULLCONTENT)`.

    GPUI presents through DirectComposition, so a plain `PrintWindow` returns
    black; flag 2 asks DWM to compose the full content. It reads the window's
    own surface, never the screen, so a parked off-screen window is captured
    pixel-exactly and nothing the user is doing can leak in. The non-client
    frame is cropped away: the PNG is exactly what GPUI drew, in physical
    pixels (`dpr` = DPI / 96).
    """
    out_path = Path(out_path)
    api = win32()
    hwnd = window["id"]
    m = api.metrics(hwnd)
    full_w, full_h = m["window_px"]
    cw, ch = m["client_px"]
    ox, oy = m["client_offset_px"]
    if cw <= 0 or ch <= 0:
        raise CaptureError(f"window {hwnd} reports a degenerate client area {cw}x{ch}")
    screen = api.user32.GetDC(None)
    memory = api.gdi32.CreateCompatibleDC(screen)
    bitmap = api.gdi32.CreateCompatibleBitmap(screen, full_w, full_h)
    previous = api.gdi32.SelectObject(memory, bitmap)
    try:
        if not api.user32.PrintWindow(hwnd, memory, 2):
            raise CaptureError(f"PrintWindow failed for window {hwnd}")

        class BitmapInfoHeader(ctypes.Structure):
            _fields_ = [
                ("size", ctypes.c_uint32), ("width", ctypes.c_int32),
                ("height", ctypes.c_int32), ("planes", ctypes.c_uint16),
                ("bit_count", ctypes.c_uint16), ("compression", ctypes.c_uint32),
                ("size_image", ctypes.c_uint32), ("x_ppm", ctypes.c_int32),
                ("y_ppm", ctypes.c_int32), ("used", ctypes.c_uint32),
                ("important", ctypes.c_uint32),
            ]

        header = BitmapInfoHeader(ctypes.sizeof(BitmapInfoHeader), full_w, -full_h, 1, 32, 0)
        buffer = ctypes.create_string_buffer(full_w * full_h * 4)
        # Deselect before reading so the bitmap is not selected into a DC.
        api.gdi32.SelectObject(memory, previous)
        if api.gdi32.GetDIBits(memory, bitmap, 0, full_h, buffer,
                               ctypes.byref(header), 0) != full_h:
            raise CaptureError("GetDIBits returned an incomplete bitmap")
    finally:
        api.gdi32.DeleteDC(memory)
        api.gdi32.DeleteObject(bitmap)
        api.user32.ReleaseDC(None, screen)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    staging = out_path.with_name(f".{out_path.name}.{os.getpid()}.staging.tmp")
    try:
        write_png_rgba(staging, cw, ch, bgra_crop_to_rgba(buffer.raw, full_w, ox, oy, cw, ch))
        summary = png_summary(staging)
        if summary["uniform"]:
            raise CaptureError(
                f"PrintWindow capture of window {hwnd} is uniform/blank -- the window may "
                "not have presented a frame yet")
        staging.replace(out_path)
    finally:
        staging.unlink(missing_ok=True)
    dpr = m["dpr"]
    return {
        "method": METHOD_PRINTWINDOW, "png": summary, "dpr": dpr,
        "logical": {"width": summary["width"] / dpr, "height": summary["height"] / dpr},
    }


def powershell_exe():
    exe = shutil.which("pwsh") or shutil.which("powershell")
    if exe is None:
        raise DriverError("PowerShell is required to resolve the Windows gallery launcher")
    return exe


def windows_launcher(repo=ROOT, rebuild=True, allow_stale=False):
    """This checkout's stamped launcher, rebuilt first unless `rebuild` is false.

    Reuses `.shots/rebuild.ps1` and `Assert-GalleryLauncher` (control.ps1), so
    the same refusals apply as for drive.ps1: a launcher missing, built from
    another source tree, or stale against the working tree is an error.
    """
    shell = [powershell_exe(), "-NoProfile", "-NonInteractive", "-Command"]
    shots = Path(repo) / ".shots"
    if rebuild:
        result = subprocess.run([*shell, f". '{shots / 'rebuild.ps1'}'"], cwd=repo)
        if result.returncode != 0:
            raise DriverError(
                f"rebuild.ps1 failed ({result.returncode}) -- do not trust captures taken after this")
    flag = " -AllowStale" if allow_stale else ""
    result = subprocess.run(
        [*shell, f". '{shots / 'control.ps1'}'; Assert-GalleryLauncher{flag} | Out-Null"],
        cwd=repo, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if result.returncode != 0:
        raise DriverError(f"gallery launcher refused: {(result.stderr or result.stdout).strip()}")
    return Path(repo) / "target" / "gallery" / "herogpui-gallery.exe"


def launcher_profile(binary):
    """`debug` or `release`, from the image's own `--build-info`."""
    result = subprocess.run([str(binary), "--build-info"], capture_output=True,
                            text=True, encoding='utf-8')
    try:
        return "debug" if json.loads(result.stdout.splitlines()[0])["debug_assertions"] else "release"
    except (IndexError, KeyError, ValueError) as error:
        raise DriverError(f"{binary} --build-info is unreadable: {error}") from error


def baseline_key(record):
    """What a capture may be pixel-compared against: platform and method.

    Pixels differ legitimately between hosts (font rasterisation, DPI, GPU
    backend), so equality is only meaningful inside one key. Records written
    before the platform field existed were macOS captures.
    """
    capture = record.get("capture", {})
    platform_name = capture.get("platform") or (
        "win32" if record.get("host", {}).get("system") == "Windows" else "darwin")
    return f"{platform_name}/{capture.get('method')}"


def comparable(record_a, record_b):
    return baseline_key(record_a) == baseline_key(record_b)


# -- provenance -----------------------------------------------------------------


def git_state(repo=ROOT):
    def git(*arguments):
        result = subprocess.run(
            ["git", *arguments], cwd=repo, capture_output=True, text=True, encoding='utf-8')
        return result.stdout.strip() if result.returncode == 0 else None

    commit = git("rev-parse", "HEAD")
    return {"commit": commit, "dirty": bool(git("status", "--porcelain"))}


def provenance(request_lines, window, captured, binary_sha256, binary_path,
               profile, host, git_info, platform_name="darwin"):
    return {
        "schema": PROVENANCE_SCHEMA,
        "driver": DRIVER,
        "captured_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "host": host,
        "git": git_info,
        "binary": {
            "path": str(binary_path),
            "sha256": binary_sha256,
            "profile": profile,
            "package": "herogpui-gallery",
        },
        "window": {
            # CGWindowNumber on macOS, the HWND on Windows; None for Metal readback.
            "cg_window_id": window["id"],
            "title": window["title"],
            "owner_pid": window["pid"],
            "owner_name": window["owner"],
            "bounds_pt": window["bounds"],
        },
        "capture": {
            "method": captured.get("method", METHOD_SCREENCAPTURE),
            "platform": platform_name,
            "png_width_px": captured["png"]["width"],
            "png_height_px": captured["png"]["height"],
            "dpr": round(captured["dpr"], 4),
            "logical_size_px": {
                "width": round(captured["logical"]["width"], 2),
                "height": round(captured["logical"]["height"], 2),
            },
            "uniform": captured["png"]["uniform"],
            "retina_note": "PNG pixels are dpr x the window's logical points; "
                           "logical px = png px / dpr",
            "baseline_key": f"{platform_name}/{captured.get('method', METHOD_SCREENCAPTURE)}",
        },
        "request": {"lines": request_lines},
    }


# -- the session -----------------------------------------------------------------


def slug(value):
    return re.sub(r"[^A-Za-z0-9]+", "-", value or "").strip("-").lower()


def check_fixed_clock(rows, fps, input_steps, settle_ms):
    """Derive the complete timeline independently from the control request."""
    def ticks(ms):
        return (ms * fps + 999) // 1000

    chunks = [1]  # settled mount at virtual time zero
    for step in (input_steps or "").split():
        chunks.append(max(1, ticks(int(step[5:]))) if step.startswith("wait:") else 1)
    chunks[-1] += ticks(settle_ms)
    if len(rows) != sum(chunks):
        raise CaptureError(f"expected {sum(chunks)} fixed-clock frames, got {len(rows)}")
    index = 0
    for step, count in enumerate(chunks):
        for _ in range(count):
            expected = index * 1_000_000 // fps
            if rows[index][1:] != [str(step), str(expected)]:
                raise CaptureError(f"incorrect step or timestamp at frame {index}")
            index += 1


def collect_frames(control, output, fps=None, input_steps=None, settle_ms=0):
    """Validate an entire Metal trace before publishing its directory."""
    source = control.with_suffix(".frames")
    destination = output.with_suffix(".frames")
    if destination.exists():
        raise CaptureError(f"frame directory already exists: {destination}")
    if not (source / "frames.csv").is_file():
        raise CaptureError("missing frame index; rebuild with native-capture")
    with (source / "frames.csv").open(newline="", encoding="utf-8") as index:
        rows = list(csv.reader(index))
    if len(rows) < 2 or rows[0] != ["frame", "step", "elapsed_us"]:
        raise CaptureError("missing frames or invalid frame index")
    if fps is not None:
        check_fixed_clock(rows[1:], fps, input_steps, settle_ms)
        dimensions = png_decoded_prefixes(output, sample_pixels=1)[:2]
    step = elapsed = 0
    for i, row in enumerate(rows[1:]):
        if (len(row) != 3 or row[0] != f"{i:04}.png" or not (source / row[0]).is_file()
                or not row[1].isdecimal() or int(row[1]) < step
                or not row[2].isdecimal() or int(row[2]) < elapsed):
            raise CaptureError(f"missing or invalid frame {i}")
        if fps is not None and png_decoded_prefixes(source / row[0], sample_pixels=1)[:2] != dimensions:
            raise CaptureError(f"frame {i} dimensions changed")
        step, elapsed = int(row[1]), int(row[2])
    if (source / rows[-1][0]).read_bytes() != output.read_bytes():
        raise CaptureError("final trace frame differs from the capture")
    shutil.move(str(source), str(destination))
    meta = {"directory": destination.name, "count": len(rows) - 1, "elapsed_us": elapsed}
    if fps is not None:
        meta.update(clock="gpui-test-dispatcher", fps=fps)
    return meta


def launch_gallery(binary, repo, control_path, window_size, log_file, capture_ms=None, frames=False, fps=None, plain_stage=False, *, foreground=False):
    """Start the gallery detached; its environment overrides are the child's own.

    Every HEROGPUI_* variable of the caller is stripped first, so a stray
    HEROGPUI_SECTION in the shell cannot quietly win over the control file.
    """
    environment = {
        name: value for name, value in os.environ.items()
        if not name.startswith("HEROGPUI_")
    }
    environment["HEROGPUI_CONTROL"] = str(control_path)
    if plain_stage:
        environment["HEROGPUI_STAGE"] = "plain"
    if capture_ms is not None:
        environment["HEROGPUI_CAPTURE_MS"] = str(capture_ms)
        if frames:
            environment["HEROGPUI_CAPTURE_FRAMES"] = "1"
            if fps is not None:
                environment["HEROGPUI_CAPTURE_FPS"] = str(fps)
    if foreground and capture_ms is not None:
        raise DriverError("a hidden Metal window cannot take foreground focus")
    if not foreground:
        environment["HEROGPUI_UNFOCUSED"] = "1"
    if window_size:
        environment["HEROGPUI_WINDOW_SIZE"] = window_size
    # The child's output goes to a file handle, so no text decoding happens here.
    if sys.platform == "win32":
        return subprocess.Popen(
            [str(binary)], cwd=str(repo), env=environment, stdin=subprocess.DEVNULL,
            stdout=log_file, stderr=log_file, creationflags=subprocess.CREATE_NO_WINDOW,
        )
    return subprocess.Popen(
        [str(binary)], cwd=str(repo), env=environment, stdin=subprocess.DEVNULL,
        stdout=log_file, stderr=log_file, start_new_session=True,
    )


def stop_gallery(child):
    """SIGTERM, then SIGKILL; the drivers stop the child before cleaning files."""
    if child is None or child.poll() is not None:
        return
    child.terminate()
    try:
        child.wait(timeout=5)
    except subprocess.TimeoutExpired:
        child.kill()
        child.wait()


def wait_for_window(pid, timeout_s=WINDOW_TIMEOUT_S, discover=None):
    """Poll until the gallery's content window exists (CGWindowList by default)."""
    discover = discover or (lambda: choose_window(onscreen_windows(), pid))
    deadline = time.monotonic() + timeout_s
    while time.monotonic() < deadline:
        window = discover()
        if window is not None:
            return window
        time.sleep(0.25)
    raise DriverError(f"gallery process {pid} opened no capturable window in {timeout_s:.0f}s")


def tail(path, limit=1500):
    """The child's captured output, for a loud failure that names the cause."""
    try:
        return "\n" + Path(path).read_text(encoding="utf-8", errors="replace")[-limit:]
    except OSError:
        return ""


def capture_plan(args, repo=ROOT):
    """Use the same section inventory and PNG paths as gallery-smoke.mjs."""
    if not args.all_examples:
        return [(args.page, args.section, theme, Path(args.out_template.format(
            n=n, theme=slug(theme), page=slug(args.page), section=slug(args.section))))
            for n, theme in enumerate(args.theme, start=1)]
    examples = json.loads((repo / EXAMPLES).read_text(encoding="utf-8"))
    catalog = json.loads((repo / CATALOG).read_text(encoding="utf-8"))["components"]
    if not examples or set(examples) != set(catalog):
        raise DriverError("example inventory and component catalog must agree")
    plan = []
    paths = set()
    for theme in args.theme:
        for key, sections in examples.items():
            if not sections or not re.fullmatch(r"[a-z0-9-]+", key):
                raise DriverError(f"invalid or empty component: {key!r}")
            for row in sections:
                heading = row["heading"]
                section = gallery_section_id(key, heading).split("/")[-1]
                path = args.all_examples / key / f"{section}-{theme}.png"
                if path in paths or not heading.strip():
                    raise DriverError(f"duplicate path or empty heading: {path}")
                paths.add(path)
                plan.append((catalog[key]["title"], heading, theme, path))
    return plan


def read_focus(helper, pid):
    import ax_tree
    try:
        return ax_tree.ax_json(helper, "active", pid)
    except (RuntimeError, subprocess.TimeoutExpired, ValueError) as exc:
        raise DriverError(f"cannot read gallery keyboard focus: {exc}") from exc


def wait_for_focus(helper, pid, expected, timeout_s=3):
    """Read the child app's focused AX element without sending it a focus action."""
    import ax_tree
    deadline = time.monotonic() + timeout_s
    while True:
        state = read_focus(helper, pid)
        actual = [[node.get("role"), ax_tree.node_name(node)] for node in state.get("matches", [])]
        if state.get("frontmost") is True and actual == [list(expected)]:
            return {"role": actual[0][0], "name": actual[0][1],
                    "app_role": state.get("appRole")}
        if time.monotonic() >= deadline:
            raise DriverError(f"expected foreground focus {expected}, got {actual} "
                              f"(frontmost={state.get('frontmost')}, app={state.get('appRole')})")
        time.sleep(0.05)


def capture_focused_window(window, out_path, helper, expected):
    """Only publish the screenshot if focus survives the capture."""
    staging = out_path.with_name(f"{out_path.stem}.{uuid.uuid4().hex}.png")
    try:
        wait_for_focus(helper, window["pid"], expected)
        captured = capture_window(window, staging)
        verified = wait_for_focus(helper, window["pid"], expected, timeout_s=0)
        staging.replace(out_path)
        return captured, verified
    finally:
        staging.unlink(missing_ok=True)


def parse_args(argv=None, host="darwin"):
    """`host` is the platform whose backends are offered; `main` passes `sys.platform`."""
    if host not in HOST_METHODS:
        raise DriverError(f"no native capture backend for platform {host!r}")
    methods = HOST_METHODS[host]
    parser = argparse.ArgumentParser(
        description="native-surface gallery capture driver (macOS Metal/screencapture, "
                    "Windows PrintWindow)",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=__doc__,
    )
    parser.add_argument("--all-examples", type=Path, metavar="DIR",
                        help="capture every isolated preview using web gallery shot paths")
    parser.add_argument("--method", choices=("metal", "window", "printwindow"),
                        default=methods[0],
                        help="macOS: hidden Metal scene (default) or window backing store; "
                             "Windows: printwindow (default), the off-screen client area")
    parser.add_argument("--allow-stale", action="store_true",
                        help="Windows: launch a launcher whose build stamp no longer matches")
    parser.add_argument("--foreground", action="store_true",
                        help="activate the visible gallery for keyboard testing (interrupts typing)")
    parser.add_argument("--expect-focus", nargs=2, metavar=("AX_ROLE", "NAME"),
                        help="require this macOS accessibility focus during window capture")
    parser.add_argument("--frames", action="store_true",
                        help="save every driver-drawn Metal frame and its timestamp alongside the PNG")
    parser.add_argument("--fps", type=int, help="step GPUI time at 1–240 fps (requires --frames)")
    parser.add_argument("--input", help="gallery control steps, e.g. 'move:512,340 key:tab'")
    parser.add_argument("--page", help="exact navigation title, e.g. 'Combo Box'")
    parser.add_argument("--section", help="case-insensitive substring/CSV section filter")
    parser.add_argument("--specimen", help="stable specimen key; requires --preview component")
    parser.add_argument("--theme", action="append", choices=("light", "dark"),
                        help="one capture step per theme (repeatable; default light)")
    parser.add_argument("--overlays", choices=("0", "1"))
    parser.add_argument("--reset", choices=("0", "1"))
    parser.add_argument("--preview", choices=("gallery", "component"))
    parser.add_argument("--plain-stage", action="store_true",
                        help="omit decorative dots in component previews")
    parser.add_argument("--motion", choices=("full", "reduce"))
    parser.add_argument("--out-template", default=DEFAULT_OUT_TEMPLATE,
                        help="path template with {n}, {theme}, {page}, {section} "
                             f"(default {DEFAULT_OUT_TEMPLATE})")
    parser.add_argument("--window-size", metavar="WxH",
                        help="HEROGPUI_WINDOW_SIZE; macOS may clamp a size larger "
                             "than the display (unlike the Windows drivers)")
    parser.add_argument("--ack-timeout-ms", type=int, default=DEFAULT_ACK_TIMEOUT_MS)
    parser.add_argument("--settle-ms", type=int, default=500,
                        help="delay before capture, so a short "
                             "exit animation can finish")
    parser.add_argument("--release", action="store_true",
                        help="build and launch the release profile")
    parser.add_argument("--skip-build", action="store_true",
                        help="launch the existing image without invoking Cargo")
    args = parser.parse_args(argv)
    if args.method not in methods:
        parser.error(f"--method {args.method} is not available on {host}; use one of {methods}")
    if host == "win32" and (args.foreground or args.expect_focus or args.frames or args.fps
                            or args.release):
        parser.error("on Windows --foreground, --expect-focus, --frames, --fps and --release "
                     "are unsupported (use capture2.ps1 for foreground input)")
    if args.allow_stale and host != "win32":
        parser.error("--allow-stale applies to the Windows launcher only")
    if args.foreground and args.method != "window":
        parser.error("--foreground requires --method window")
    if args.expect_focus and not args.foreground:
        parser.error("--expect-focus requires --foreground")
    if args.fps is not None and (not args.frames or not 1 <= args.fps <= 240):
        parser.error("--fps requires --frames and a rate between 1 and 240")
    if args.frames and args.method != "metal":
        parser.error("--frames requires --method metal")
    if args.settle_ms < 0 or args.ack_timeout_ms <= 0:
        parser.error("settle time must be nonnegative and ack timeout positive")
    if args.input and len(args.input.splitlines()) != 1:
        parser.error("input must fit on one control line")
    if args.all_examples:
        if (args.page or args.section or args.specimen or args.preview == "gallery"
                or args.reset == "0" or args.out_template != DEFAULT_OUT_TEMPLATE):
            parser.error("--all-examples uses its own preview, reset, page, section and output")
        args.preview, args.reset = "component", "1"
    if args.plain_stage and args.preview != "component":
        parser.error("--plain-stage requires --preview component or --all-examples")
    # An occluded window can start with the real pointer over a control.
    # Keep idle comparisons deterministic without changing interaction traces.
    if args.method == "metal" and args.preview == "component" and args.input is None and not args.frames:
        args.input = "move:-1,-1 exit"
    args.theme = args.theme or ["light"]
    return args


def main(argv=None):
    try:
        args = parse_args(argv, host=sys.platform)
    except DriverError as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 2
    if args.specimen and args.preview != "component":
        print("FAIL: --specimen requires --preview component", file=sys.stderr)
        return 2

    fields = dict(
        specimen=args.specimen,
        overlays=args.overlays, reset=args.reset, preview=args.preview,
        motion=args.motion, input_steps=args.input,
    )
    try:
        # Both branches below shell out to cargo against the published
        # `gpui` / `gpui_platform` 0.3.0 crates directly -- no setup step needed.
        plan = capture_plan(args)
        if args.expect_focus:
            import ax_tree
            try:
                helper = ax_tree.compile_helper()
            except RuntimeError as exc:
                raise DriverError(str(exc)) from exc
        if args.frames:
            for *_, output in plan:
                if output.with_suffix(".frames").exists():
                    raise CaptureError(f"frame directory already exists for {output}")
        metal = args.method == "metal"
        if args.method == "printwindow":
            binary = windows_launcher(rebuild=not args.skip_build, allow_stale=args.allow_stale)
        else:
            binary = (resolve_binary(release=args.release) if args.skip_build
                      else build_gallery(release=args.release, metal=metal))
    except (DriverError, ValueError, KeyError, OSError) as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    binary_sha256 = hashlib.sha256(binary.read_bytes()).hexdigest()
    profile = (launcher_profile(binary) if args.method == "printwindow"
               else "release" if args.release else "debug")

    control = Path(tempfile.gettempdir()) / f"herogpui-native-{uuid.uuid4().hex}.txt"
    ack, error = result_paths(control)
    log_path = Path(tempfile.gettempdir()) / f"herogpui-native-{uuid.uuid4().hex}.log"
    child = None
    started = False
    captures = []
    try:
        with log_path.open("w", encoding="utf-8") as log_file:
            child = launch_gallery(binary, ROOT, control, args.window_size, log_file,
                                   args.settle_ms if metal else None, frames=args.frames, fps=args.fps,
                                   plain_stage=args.plain_stage, foreground=args.foreground)
            started = True
            if args.method == "printwindow":
                parked = wait_for_window(child.pid, discover=lambda: find_windows_window(child.pid))
                park_offscreen(parked["id"])
            elif not metal:
                wait_for_window(child.pid)
                if args.expect_focus:
                    # Activate AccessKit before sending the first keystroke.
                    read_focus(helper, child.pid)

            git_info = git_state()
            host = {
                "system": platform.system(),
                "release": platform.release(),
                "mac_ver": platform.mac_ver()[0],
                "machine": platform.machine(),
            }
            if sys.platform == "win32":
                host["version"] = platform.version()
            for n, (page, section, theme, out_path) in enumerate(plan, start=1):
                if child.poll() is not None:
                    raise DriverError(f"gallery exited before step {n}{tail(log_path)}")
                lines = control_lines(str(n), page=page, section=section, theme=theme, **fields)
                write_control(control, lines)
                ok, failure = wait_ack(
                    control, str(n), still_running=lambda: child.poll() is None,
                    timeout_ms=args.ack_timeout_ms + (args.settle_ms if metal else 0))
                if child.poll() is not None:
                    raise DriverError(f"gallery died rendering step {n}{tail(log_path)}")
                if not ok:
                    raise DriverError(
                        f"step {n} was not acknowledged: {failure}{tail(log_path)}")
                if metal:
                    window, captured = capture_metal(control, out_path, child.pid)
                    control.with_suffix(".png").unlink()
                    control.with_suffix(".scale").unlink()
                elif args.method == "printwindow":
                    time.sleep(args.settle_ms / 1000.0)
                    window = find_windows_window(child.pid)
                    if window is None:
                        raise DriverError(f"gallery window vanished before capture {n}")
                    captured = capture_printwindow(window, out_path)
                else:
                    time.sleep(args.settle_ms / 1000.0)
                    window = choose_window(onscreen_windows(), child.pid)
                    if window is None:
                        raise DriverError(f"gallery window vanished before capture {n}")
                    if args.expect_focus:
                        captured, verified = capture_focused_window(
                            window, out_path, helper, args.expect_focus)
                    else:
                        captured = capture_window(window, out_path)
                record = provenance(lines, window, captured, binary_sha256, binary, profile,
                                    host, git_info, platform_name=sys.platform)
                record["capture"]["settle_ms"] = args.settle_ms
                if args.foreground:
                    record["capture"]["foreground_requested"] = True
                if args.expect_focus:
                    record["capture"]["verified_focus"] = verified
                if args.preview == "component":
                    record["capture"]["stage"] = "plain" if args.plain_stage else "dotted"
                if args.frames:
                    record["capture"]["frames"] = collect_frames(
                        control, out_path, args.fps, args.input, args.settle_ms)
                write_json_atomic(out_path.with_suffix(".json"), record)
                captures.append(out_path)
                print(
                    f"{page or '(current page)'} {section or ''} {theme}: "
                    f"{captured['png']['width']}x{captured['png']['height']} px "
                    f"@ {captured['dpr']:.2f}x -> {out_path}")
    except (DriverError, OSError) as failure:
        print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    finally:
        if started:
            stop_gallery(child)
        if args.frames:
            shutil.rmtree(control.with_suffix(".frames"), ignore_errors=True)
        for leftover in (control, ack, error, log_path, control.with_suffix(".png"),
                         control.with_suffix(".scale")):
            Path(leftover).unlink(missing_ok=True)

    print(f"{len(captures)} capture(s); provenance JSON beside each PNG")
    return 0


if __name__ == "__main__":
    sys.exit(main())
