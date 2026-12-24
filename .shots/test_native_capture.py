"""Regression tests for the native capture driver's pure helpers (macOS and Windows).

These cover the control-file protocol port, binary resolution, the CGWindow
choice filter and the stdlib PNG verification. Nothing here launches the
gallery, Cargo, or any GUI process.
"""
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch
import zlib

import native_capture as driver


def png_chunk(kind, body):
    return (len(body).to_bytes(4, "big") + kind + body
            + zlib.crc32(kind + body).to_bytes(4, "big"))


def write_png(path, width, height, rows, color_type=6):
    """A minimal 8-bit PNG writer so uniformity checks have real input."""
    ihdr = (width.to_bytes(4, "big") + height.to_bytes(4, "big")
            + bytes([8, color_type, 0, 0, 0]))
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[color_type]
    raw = b"".join(b"\x00" + row for row in rows)
    assert all(len(row) == width * channels for row in rows)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", ihdr)
        + png_chunk(b"IDAT", zlib.compress(raw)) + png_chunk(b"IEND", b""))


class BinaryLocationTests(unittest.TestCase):
    def test_inherited_target_dir_cannot_supply_another_checkouts_binary(self):
        with tempfile.TemporaryDirectory() as folder:
            repo, shared = Path(folder) / "repo", Path(folder) / "shared"
            name = driver.gallery_bin_name(driver.GALLERY_MANIFEST)
            for root in (repo / "target", shared):
                (root / "debug").mkdir(parents=True)
                (root / "debug" / name).write_bytes(b"")
            with patch.dict(driver.os.environ, CARGO_TARGET_DIR=str(shared)), \
                    patch.object(driver.subprocess, "run") as run:
                run.return_value.returncode = 0
                binary = driver.build_gallery(repo)
            self.assertEqual(binary, repo / "target" / "debug" / name)
            command = run.call_args.args[0]
            self.assertEqual(command[command.index("--target-dir") + 1], str(repo / "target"))


class ForegroundTests(unittest.TestCase):
    def test_focus_requires_explicit_visible_window_opt_in(self):
        self.assertFalse(driver.parse_args(["--method", "window"]).foreground)
        for args in [["--foreground"], ["--method", "window", "--expect-focus", "AXRow", "Kate"]]:
            with self.assertRaises(SystemExit):
                driver.parse_args(args)
        args = driver.parse_args(["--method", "window", "--foreground", "--expect-focus",
                                  "AXRow", "Kate Moore"])
        self.assertEqual(args.expect_focus, ["AXRow", "Kate Moore"])

    def test_window_launch_does_not_inherit_focus_settings(self):
        with patch.dict(driver.os.environ, HEROGPUI_UNFOCUSED="1"), \
                patch.object(driver.subprocess, "Popen") as spawn:
            for active in (True, False):
                driver.launch_gallery("app", ".", "control", None, None, foreground=active)
                env = spawn.call_args.kwargs["env"]
                self.assertEqual(env.get("HEROGPUI_UNFOCUSED"), None if active else "1")
            self.assertEqual(driver.os.environ["HEROGPUI_UNFOCUSED"], "1")
            with self.assertRaises(driver.DriverError):
                driver.launch_gallery("app", ".", "control", None, None, 0, foreground=True)

    def test_lost_focus_preserves_the_previous_capture(self):
        with tempfile.TemporaryDirectory() as folder:
            dest = Path(folder) / "row.png"
            dest.write_bytes(b"previous")
            with patch.object(driver, "wait_for_focus",
                              side_effect=[{}, driver.DriverError("focus left")]), \
                    patch.object(driver, "capture_window",
                                 side_effect=lambda _, path: path.write_bytes(b"new")):
                with self.assertRaisesRegex(driver.DriverError, "focus left"):
                    driver.capture_focused_window({"pid": 17}, dest, "helper", ["AXRow", "Kate"])
            self.assertEqual(dest.read_bytes(), b"previous")
            self.assertEqual(list(Path(folder).iterdir()), [dest])

    def test_background_stale_and_missing_focus_fail(self):
        expected = ["AXRow", "Kate"]
        node = {"role": "AXRow", "title": "Kate"}
        row = {"matches": [node], "frontmost": True, "appRole": "AXWindow"}
        with patch("ax_tree.ax_json") as read:
            for state in [{}, dict(row, frontmost=False), dict(row, matches=[node, node]),
                          dict(row, matches=[dict(node, title="John")]),
                          dict(row, matches=[dict(node, role="AXCell")])]:
                read.return_value = state
                with self.assertRaises(driver.DriverError):
                    driver.wait_for_focus("helper", 17, expected, timeout_s=0)
            read.return_value = row
            self.assertEqual(driver.wait_for_focus("helper", 17, expected, timeout_s=0),
                             {"role": "AXRow", "name": "Kate", "app_role": "AXWindow"})
            read.assert_called_with("helper", "active", 17)


class MetalTests(unittest.TestCase):
    def test_plain_stage_is_explicit_and_limited_to_component_previews(self):
        self.assertFalse(driver.parse_args(["--preview", "component"]).plain_stage)
        self.assertTrue(driver.parse_args(["--all-examples", "shots", "--plain-stage"]).plain_stage)
        with self.assertRaises(SystemExit):
            driver.parse_args(["--preview", "gallery", "--plain-stage"])

    def test_virtual_clock_requires_every_tick_and_input_boundary(self):
        steps = "down:2,3 wait:17 up:2,3"
        rows = [[f"{i:04}.png", str(step), str(i * 1_000_000 // 60)]
                for i, step in enumerate([0, 1, 2, 2, 3, 3, 3])]
        driver.check_fixed_clock(rows, 60, steps, 33)
        for broken in (rows[:2] + rows[3:], rows[:-1], rows + rows[-1:],
                       rows[:2] + rows[3:4] + rows[3:],
                       [*rows[:-1], ["0006.png", "2", "100000"]]):
            with self.assertRaises(driver.CaptureError):
                driver.check_fixed_clock(broken, 60, steps, 33)

    def test_virtual_clock_needs_a_metal_trace_and_valid_rate(self):
        self.assertEqual(driver.parse_args(["--frames", "--fps", "120"]).fps, 120)
        for args in (["--fps", "60"], ["--frames", "--fps", "0"],
                     ["--frames", "--fps", "241"], ["--frames", "--fps", "60", "--method", "window"]):
            with self.assertRaises(SystemExit):
                driver.parse_args(args)

    def test_trace_requires_every_frame_in_order_and_same_final_image(self):
        with tempfile.TemporaryDirectory() as tmp:
            control = Path(tmp) / "control.txt"
            source = control.with_suffix(".frames")
            source.mkdir()
            output = Path(tmp) / "result.png"
            output.write_bytes(b"last")
            index = source / "frames.csv"
            header = "frame,step,elapsed_us\n0000.png,0,5\n"
            index.write_text(header + "0001.png,1,10\n", encoding='utf-8')
            (source / "0000.png").write_bytes(b"first")
            with self.assertRaisesRegex(driver.CaptureError, "invalid frame"):
                driver.collect_frames(control, output)
            (source / "0001.png").write_bytes(b"wrong")
            with self.assertRaisesRegex(driver.CaptureError, "differs"):
                driver.collect_frames(control, output)
            (source / "0001.png").write_bytes(b"last")
            index.write_text(header + "0001.png,1,4\n", encoding='utf-8')
            with self.assertRaisesRegex(driver.CaptureError, "invalid frame"):
                driver.collect_frames(control, output)
            index.write_text(header + "0001.png,1,10\n", encoding='utf-8')
            self.assertEqual(driver.collect_frames(control, output),
                             {"directory": "result.frames", "count": 2, "elapsed_us": 10})
            self.assertTrue((output.with_suffix(".frames") / "frames.csv").is_file())
            with self.assertRaisesRegex(driver.CaptureError, "already exists"):
                driver.collect_frames(control, output)

    def test_only_trusted_readback_can_replace_a_capture(self):
        with tempfile.TemporaryDirectory() as folder:
            control = Path(folder) / "control.txt"
            png = control.with_suffix(".png")
            scale = control.with_suffix(".scale")
            dest = Path(folder) / "shots" / "result.png"
            row = bytes([30, 40, 50, 255]) * 4
            with self.assertRaises(driver.CaptureError):
                driver.capture_metal(control, dest, 17)
            scale.write_text("2", encoding='utf-8')
            write_png(png, 4, 2, [row, row])
            with self.assertRaisesRegex(driver.CaptureError, "blank"):
                driver.capture_metal(control, dest, 17)
            write_png(png, 4, 2, [row, bytes(16)])
            for invalid in ("0", "-1", "nan", "inf", "bad"):
                scale.write_text(invalid, encoding='utf-8')
                with self.assertRaises(driver.CaptureError):
                    driver.capture_metal(control, dest, 17)
            self.assertFalse(dest.exists())
            scale.write_text("2", encoding='utf-8')
            window, frame = driver.capture_metal(control, dest, 17)
            self.assertEqual(dest.read_bytes(), png.read_bytes())
            self.assertEqual(frame["logical"], {"width": 2, "height": 1})
            record = driver.provenance(["seq=2"], window, frame, "sha", Path("bin"),
                                       "debug", {}, {})
            self.assertIsNone(record["window"]["cg_window_id"])
            self.assertEqual(record["window"]["owner_pid"], 17)
            self.assertIn("Metal", record["capture"]["method"])

    def test_batch_has_one_path_per_example_and_theme(self):
        args = driver.parse_args(["--all-examples", "shots", "--theme", "dark", "--theme", "light"])
        plan = driver.capture_plan(args)
        self.assertEqual(args.preview, "component")
        self.assertEqual(args.reset, "1")
        self.assertIn(("Button", "Usage", "dark", Path("shots/button/usage-dark.png")), plan)
        self.assertEqual(len(plan), len({path for *_, path in plan}))
        self.assertEqual({(p, h) for p, h, t, _ in plan if t == "light"},
                         {(p, h) for p, h, t, _ in plan if t == "dark"})
        args.theme = ["dark", "dark"]
        with self.assertRaisesRegex(driver.DriverError, "duplicate path"):
            driver.capture_plan(args)

    def test_input_and_capture_defaults(self):
        self.assertEqual(driver.parse_args(["--preview", "component"]).input, "move:-1,-1 exit")
        self.assertEqual(driver.parse_args(["--all-examples", "shots"]).input, "move:-1,-1 exit")
        self.assertIsNone(driver.parse_args(["--preview", "component", "--frames"]).input)
        self.assertIsNone(driver.parse_args(["--preview", "component", "--method", "window"]).input)
        self.assertEqual(driver.parse_args(["--preview", "component", "--input", "move:1,2"]).input,
                         "move:1,2")
        args = driver.parse_args(["--input", "move:100,200 key:tab"])
        self.assertEqual(args.method, "metal")
        self.assertEqual(driver.control_lines("4", input_steps=args.input),
                         ["seq=4", "input=move:100,200 key:tab"])
        self.assertEqual(driver.parse_args(["--method", "window"]).method, "window")


class WindowsBackendTests(unittest.TestCase):
    """Pure logic of the Windows backend; runs on any host."""

    def test_dispatch_offers_one_backend_family_per_host(self):
        self.assertEqual(driver.parse_args([], host="win32").method, "printwindow")
        self.assertEqual(driver.parse_args([], host="darwin").method, "metal")
        for host, method in (("win32", "metal"), ("win32", "window"), ("darwin", "printwindow")):
            with self.assertRaises(SystemExit):
                driver.parse_args(["--method", method], host=host)
        with self.assertRaises(driver.DriverError):
            driver.parse_args([], host="linux")

    def test_windows_rejects_macos_only_options(self):
        for extra in (["--foreground"], ["--frames"], ["--frames", "--fps", "60"],
                      ["--expect-focus", "AXRow", "x"], ["--release"]):
            with self.assertRaises(SystemExit):
                driver.parse_args(extra, host="win32")
        with self.assertRaises(SystemExit):
            driver.parse_args(["--allow-stale"], host="darwin")
        args = driver.parse_args(["--allow-stale", "--preview", "component"], host="win32")
        self.assertTrue(args.allow_stale)
        # No synthetic pointer-parking step: the window is off-screen.
        self.assertIsNone(args.input)

    def test_request_lines_are_shared_with_the_macos_backend(self):
        args = driver.parse_args(["--page", "Button", "--section", "Usage", "--preview",
                                  "component", "--specimen", "btn-usage", "--window-size",
                                  "640x420"], host="win32")
        self.assertEqual(
            driver.control_lines("1", page=args.page, section=args.section, theme="dark",
                                 specimen=args.specimen, preview=args.preview),
            ["seq=1", "page=Button", "section=Usage", "specimen=btn-usage", "theme=dark",
             "preview=component"])
        self.assertEqual(args.window_size, "640x420")

    def test_bgra_crop_orders_channels_and_forces_opaque_alpha(self):
        # 3x2 bitmap; pixel (x, y) has blue=10*x, green=y, red=7, alpha=0.
        pixels = bytearray()
        for y in range(2):
            for x in range(3):
                pixels += bytes([10 * x, y, 7, 0])
        out = driver.bgra_crop_to_rgba(bytes(pixels), 3, 1, 1, 2, 1)
        self.assertEqual(out, bytes([7, 1, 10, 255, 7, 1, 20, 255]))
        for bad in ((2, 0, 2, 1), (0, 1, 3, 2), (0, 0, 0, 1), (-1, 0, 1, 1)):
            with self.assertRaises(driver.CaptureError):
                driver.bgra_crop_to_rgba(bytes(pixels), 3, *bad)

    def test_png_writer_round_trips_through_the_shared_verifier(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "sub" / "shot.png"
            pixels = bytes([1, 2, 3, 255]) * 3 + bytes([9, 8, 7, 255]) * 3
            driver.write_png_rgba(path, 3, 2, pixels)
            summary = driver.png_summary(path)
            self.assertEqual((summary["width"], summary["height"]), (3, 2))
            self.assertFalse(summary["uniform"])
            driver.write_png_rgba(path, 3, 2, bytes([5, 5, 5, 255]) * 6)
            self.assertTrue(driver.png_summary(path)["uniform"])
            self.assertEqual(list(path.parent.iterdir()), [path])
            with self.assertRaises(driver.CaptureError):
                driver.write_png_rgba(path, 3, 2, b"short")

    def test_window_choice_takes_the_largest_client_area(self):
        def window(ident, size):
            return {"id": ident, "client_px": size}
        chosen = driver.choose_win_window(
            [window(5, (0, 0)), window(2, (100, 100)), window(3, (1200, 800))])
        self.assertEqual(chosen["id"], 3)
        self.assertIsNone(driver.choose_win_window([window(1, (0, 10))]))
        self.assertIsNone(driver.choose_win_window([]))

    def test_wait_for_window_uses_the_supplied_discovery(self):
        calls = iter([None, {"id": 9}])
        self.assertEqual(driver.wait_for_window(1, timeout_s=5, discover=lambda: next(calls)),
                         {"id": 9})
        with self.assertRaisesRegex(driver.DriverError, "no capturable window"):
            driver.wait_for_window(1, timeout_s=0, discover=lambda: None)

    def test_windows_launch_detaches_without_a_console_or_inherited_overrides(self):
        with patch.dict(driver.os.environ, HEROGPUI_SECTION="x"), \
                patch.object(driver.sys, "platform", "win32"), \
                patch.object(driver.subprocess, "CREATE_NO_WINDOW", 0x08000000, create=True), \
                patch.object(driver.subprocess, "Popen") as spawn:
            driver.launch_gallery("app.exe", ".", "control", "800x600", None)
            kwargs = spawn.call_args.kwargs
            self.assertEqual(kwargs["creationflags"], 0x08000000)
            self.assertNotIn("start_new_session", kwargs)
            self.assertNotIn("HEROGPUI_SECTION", kwargs["env"])
            self.assertEqual(kwargs["env"]["HEROGPUI_WINDOW_SIZE"], "800x600")
            self.assertEqual(kwargs["env"]["HEROGPUI_UNFOCUSED"], "1")

    def test_launcher_resolution_reuses_the_powershell_drivers(self):
        done = driver.subprocess.CompletedProcess([], 0, "", "")
        with patch.object(driver, "powershell_exe", return_value="pwsh"), \
                patch.object(driver.subprocess, "run", return_value=done) as run:
            binary = driver.windows_launcher(Path("repo"), rebuild=True, allow_stale=True)
            commands = [call.args[0][-1] for call in run.call_args_list]
            self.assertIn("rebuild.ps1", commands[0])
            self.assertIn("Assert-GalleryLauncher -AllowStale", commands[1])
            self.assertEqual(binary, Path("repo") / "target" / "gallery" / "herogpui-gallery.exe")
            run.reset_mock()
            driver.windows_launcher(Path("repo"), rebuild=False)
            self.assertEqual(run.call_count, 1)
            self.assertNotIn("-AllowStale", run.call_args.args[0][-1])
        refused = driver.subprocess.CompletedProcess([], 1, "", "launcher is stale")
        with patch.object(driver, "powershell_exe", return_value="pwsh"), \
                patch.object(driver.subprocess, "run", return_value=refused):
            with self.assertRaisesRegex(driver.DriverError, "launcher is stale"):
                driver.windows_launcher(Path("repo"), rebuild=False)

    def test_provenance_records_platform_and_method_for_both_hosts(self):
        window = {"id": 77, "pid": 5, "owner": "herogpui-gallery", "title": "HeroGPUI",
                  "bounds": {"x": 0.0, "y": 0.0, "w": 800.0, "h": 600.0}}
        captured = {"method": driver.METHOD_PRINTWINDOW,
                    "png": {"width": 1000, "height": 750, "uniform": False},
                    "dpr": 1.25, "logical": {"width": 800.0, "height": 600.0}}
        win = driver.provenance(["seq=1"], window, captured, "h", Path("b"), "debug",
                                {"system": "Windows"}, {}, platform_name="win32")
        self.assertEqual(win["capture"]["platform"], "win32")
        self.assertEqual(win["capture"]["method"], driver.METHOD_PRINTWINDOW)
        self.assertEqual(win["capture"]["baseline_key"],
                         f"win32/{driver.METHOD_PRINTWINDOW}")
        self.assertEqual(win["capture"]["dpr"], 1.25)
        mac = driver.provenance(["seq=1"], window, dict(captured, method=driver.METHOD_METAL),
                                "h", Path("b"), "debug", {"system": "Darwin"}, {})
        self.assertEqual(mac["capture"]["platform"], "darwin")
        # Same schema and field set on both hosts.
        self.assertEqual(set(win), set(mac))
        self.assertEqual(set(win["capture"]), set(mac["capture"]))

    def test_comparison_key_keeps_platforms_apart(self):
        legacy_mac = {"host": {"system": "Darwin"}, "capture": {"method": driver.METHOD_METAL}}
        new_mac = {"host": {"system": "Darwin"},
                   "capture": {"method": driver.METHOD_METAL, "platform": "darwin"}}
        windows = {"host": {"system": "Windows"},
                   "capture": {"method": driver.METHOD_PRINTWINDOW, "platform": "win32"}}
        self.assertTrue(driver.comparable(legacy_mac, new_mac))
        self.assertFalse(driver.comparable(new_mac, windows))
        self.assertEqual(driver.baseline_key(legacy_mac), f"darwin/{driver.METHOD_METAL}")

    def test_uniform_printwindow_capture_preserves_existing_destination(self):
        class FakeUser32:
            def GetDC(self, _): return 1
            def ReleaseDC(self, _, __): return 1
            def PrintWindow(self, _, __, ___): return 1

        class FakeGdi32:
            def CreateCompatibleDC(self, _): return 2
            def CreateCompatibleBitmap(self, _, __, ___): return 3
            def SelectObject(self, _, __): return 4
            def DeleteDC(self, _): return 1
            def DeleteObject(self, _): return 1
            def GetDIBits(self, _, __, ___, lines, _buf, _hdr, ____): return lines

        class FakeWin32:
            user32 = FakeUser32()
            gdi32 = FakeGdi32()
            def metrics(self, _hwnd):
                return {"window_px": (4, 4), "client_px": (2, 2),
                        "client_offset_px": (0, 0), "dpr": 1.0}

        with tempfile.TemporaryDirectory() as tmp:
            dest = Path(tmp) / "existing.png"
            dest.write_bytes(b"prior-trusted-capture")
            with patch.object(driver, "win32", return_value=FakeWin32()):
                with self.assertRaisesRegex(driver.CaptureError, "uniform/blank"):
                    driver.capture_printwindow({"id": 99}, dest)
            self.assertEqual(dest.read_bytes(), b"prior-trusted-capture")
            self.assertEqual(list(Path(tmp).glob("*.tmp")), [])


class ControlPublicationTests(unittest.TestCase):
    def setUp(self):
        self.directory = Path(tempfile.mkdtemp(prefix="herogpui-native-test-"))
        self.control = self.directory / "control.txt"
        self.ack, self.error = driver.result_paths(self.control)

    def tearDown(self):
        shutil.rmtree(self.directory, ignore_errors=True)

    def test_result_paths_replace_the_last_extension(self):
        base = Path("/tmp/one/two.3.txt")
        ack, error = driver.result_paths(base)
        self.assertEqual(ack, Path("/tmp/one/two.3.ack"))
        self.assertEqual(error, Path("/tmp/one/two.3.error"))

    def test_publish_is_complete_utf8_and_retires_old_results(self):
        self.ack.write_text("old", encoding="utf-8")
        self.error.write_text("old error", encoding="utf-8")
        driver.write_control(self.control, ["seq=1", "page=Button", "section=État"])
        self.assertEqual(self.control.read_bytes(), "seq=1\npage=Button\nsection=État".encode())
        self.assertFalse(self.ack.exists() or self.error.exists())
        self.assertEqual(list(self.directory.glob("*.tmp")), [])

    def test_rejected_publication_cleans_up_and_retires_results_first(self):
        # A directory at the destination makes the replacing move fail on
        # every host; the PowerShell writer retires the result files *before*
        # the move, so a rejected publication must look the same here.
        driver.write_control(self.control, ["seq=1"])
        self.ack.write_text("1", encoding="utf-8")
        self.error.write_text("seq=0\nerror=stale", encoding="utf-8")
        blocked = self.directory / "blocked.txt"
        blocked.mkdir()
        with self.assertRaises(OSError):
            driver.write_control(blocked, ["seq=2", "page=Select"])
        self.assertEqual(list(self.directory.glob("*.tmp")), [])
        self.assertFalse(any(self.directory.glob("blocked.txt.ack")))
        self.assertFalse(any(self.directory.glob("blocked.txt.error")))
        self.assertEqual(self.control.read_text(encoding="utf-8"), "seq=1")

    def test_lines_keep_field_order_and_omit_unset_fields(self):
        self.assertEqual(
            driver.control_lines(
                "4", page="Combo Box", section="Usage", specimen="cb-main",
                theme="dark", overlays="1", reset="1", preview="component",
                motion="reduce"),
            ["seq=4", "page=Combo Box", "section=Usage", "specimen=cb-main",
             "theme=dark", "overlays=1", "reset=1", "preview=component",
             "motion=reduce"])
        # The gallery preserves an absent page/preview/motion and defaults the
        # rest, so the writer must not invent lines for omitted fields.
        self.assertEqual(driver.control_lines("2", page="Button"),
                         ["seq=2", "page=Button"])


class AcknowledgementTests(unittest.TestCase):
    def setUp(self):
        self.directory = Path(tempfile.mkdtemp(prefix="herogpui-native-test-"))
        self.control = self.directory / "control.txt"
        self.ack, self.error = driver.result_paths(self.control)
        self.alive = lambda: True

    def tearDown(self):
        shutil.rmtree(self.directory, ignore_errors=True)

    def test_matching_sequence_acknowledges_even_with_surrounding_space(self):
        self.ack.write_text(" 1\n", encoding="utf-8")
        ok, failure = driver.wait_ack(self.control, "1", self.alive, timeout_ms=300)
        self.assertTrue(ok, failure)

    def test_a_different_sequence_cannot_acknowledge(self):
        self.ack.write_text("other", encoding="utf-8")
        ok, failure = driver.wait_ack(self.control, "1", self.alive, timeout_ms=120,
                                      poll_ms=20)
        self.assertFalse(ok)
        self.assertEqual(failure, "no rendered-frame acknowledgement for 1")

    def test_sequences_match_case_sensitively(self):
        self.ack.write_text("RUN-A", encoding="utf-8")
        self.error.write_text("seq=RUN-A\nerror=wrong case", encoding="utf-8")
        ok, failure = driver.wait_ack(self.control, "run-a", self.alive, timeout_ms=120,
                                      poll_ms=20)
        self.assertFalse(ok)
        self.assertFalse(failure and "wrong case" in failure)

    def test_a_matching_error_surfaces_even_when_a_stale_ack_exists(self):
        self.ack.write_text("1", encoding="utf-8")
        self.error.write_text("seq=1\nerror=unknown page", encoding="utf-8")
        ok, failure = driver.wait_ack(self.control, "1", self.alive, timeout_ms=300)
        self.assertFalse(ok)
        self.assertIn("unknown page", failure)

    def test_an_error_for_a_different_sequence_is_ignored(self):
        self.error.write_text("seq=0\nerror=stale", encoding="utf-8")
        ok, failure = driver.wait_ack(self.control, "1", self.alive, timeout_ms=120,
                                      poll_ms=20)
        self.assertFalse(ok)
        self.assertEqual(failure, "no rendered-frame acknowledgement for 1")

    def test_a_dead_process_reports_before_any_result_file(self):
        ok, failure = driver.wait_ack(self.control, "1", lambda: False, timeout_ms=300)
        self.assertFalse(ok)
        self.assertEqual(failure, "gallery exited before acknowledging")


class BinaryResolutionTests(unittest.TestCase):
    def test_gallery_manifest_declares_one_binary(self):
        self.assertEqual(driver.gallery_bin_name(), "herogpui-gallery")

    def test_a_manifest_without_a_bin_fails_loudly(self):
        with tempfile.TemporaryDirectory() as directory:
            manifest = Path(directory) / "Cargo.toml"
            manifest.write_text('[package]\nname = "other"\n', encoding="utf-8")
            with self.assertRaises(driver.DriverError):
                driver.gallery_bin_name(manifest)


class WindowChoiceTests(unittest.TestCase):
    def window(self, window_id, pid, layer=0, title=None):
        return {"id": window_id, "pid": pid, "layer": layer, "title": title,
                "owner": "Gallery", "bounds": {"x": 0, "y": 0, "w": 1200, "h": 800}}

    def test_chooses_the_launched_process_normal_layer_window(self):
        windows = [
            self.window(99, 4242, layer=-1, title="Dock-adjacent"),
            self.window(20, 777, title="HeroGPUI"),  # another app can own the words
            self.window(30, 4242, title="HeroGPUI — Gallery"),
        ]
        chosen = driver.choose_window(windows, 4242)
        self.assertEqual(chosen["id"], 30)

    def test_no_candidate_is_none_not_a_guess(self):
        self.assertIsNone(driver.choose_window([self.window(1, 5)], 4242))
        self.assertIsNone(driver.choose_window([], 4242))

    def test_titles_do_not_drive_the_choice(self):
        # A redacted title (no Screen Recording permission) must still be
        # chosen, and a matching title on a foreign pid must never be.
        self.assertEqual(driver.choose_window(
            [self.window(7, 4242, title=None)], 4242)["id"], 7)
        self.assertIsNone(driver.choose_window(
            [self.window(8, 9, title="HeroGPUI — Gallery")], 4242))


class PngSummaryTests(unittest.TestCase):
    def setUp(self):
        self.directory = Path(tempfile.mkdtemp(prefix="herogpui-native-test-"))

    def tearDown(self):
        shutil.rmtree(self.directory, ignore_errors=True)

    def row(self, width, pixel):
        return bytes(pixel) * width

    def test_dimensions_and_uniformity(self):
        path = self.directory / "uniform.png"
        write_png(path, 5, 3, [self.row(5, (10, 20, 30, 255))] * 3)
        summary = driver.png_summary(path)
        self.assertEqual((summary["width"], summary["height"]), (5, 3))
        self.assertTrue(summary["uniform"])

    def test_content_outside_the_left_prefix_is_not_blank(self):
        path = self.directory / "centered.png"
        row = bytearray(self.row(1024, (245, 245, 245, 255)))
        row[512 * 4] = 0
        # Even identical scanlines can contain a visible vertical rule.
        write_png(path, 1024, 3, [row] * 3)
        self.assertFalse(driver.png_summary(path)["uniform"])

    def test_uniform_pixels_under_every_filter(self):
        path = self.directory / "filtered.png"
        pixel = bytes([5, 20, 61, 255])
        half = bytes((v + 1) // 2 for v in pixel)
        zeros = bytes(4)
        ihdr = (3).to_bytes(4, "big") * 2 + bytes([8, 6, 0, 0, 0])
        first = [pixel * 3, pixel + zeros * 2, pixel * 3, pixel + half * 2, pixel + zeros * 2]
        later = [pixel * 3, pixel + zeros * 2, zeros * 3, half + zeros * 2, zeros * 3]
        for index in range(5):
            tag = bytes([index])
            raw = tag + first[index] + (tag + later[index]) * 2
            for uniform in (True, False):
                encoded = raw if uniform else raw[:-1] + bytes([raw[-1] ^ 1])
                path.write_bytes(
                    b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", ihdr)
                    + png_chunk(b"IDAT", zlib.compress(encoded)) + png_chunk(b"IEND", b""))
                self.assertEqual(driver.png_summary(path)["uniform"], uniform, index)

    def test_one_different_pixel_makes_it_non_uniform(self):
        path = self.directory / "varied.png"
        rows = [bytearray(self.row(5, (10, 20, 30, 255))) for _ in range(3)]
        rows[2][4 * 4] = 200  # last pixel's red channel
        write_png(path, 5, 3, rows)
        self.assertFalse(driver.png_summary(path)["uniform"])

    def test_filtered_rows_are_unfiltered_before_comparison(self):
        # The same content encoded once unfiltered and once with Sub-filtered
        # rows must decode to identical scanline prefixes; a decoder that
        # skipped the filter would see shifted bytes instead.
        width, height = 4, 2
        plain = []
        for y in range(height):
            row = bytearray()
            for x in range(width):
                red = (40 + y * 10) if x % 2 else (x + y)
                row += bytes((red, 20, 30, 255))
            plain.append(bytes(row))
        self.assertNotEqual(plain[0], plain[1], "rows must differ for this test")

        path = self.directory / "plain.png"
        write_png(path, width, height, plain)
        plain_rows = driver.png_decoded_prefixes(path)
        self.assertEqual((plain_rows[0], plain_rows[1]), (width, height))
        self.assertEqual(plain_rows[2][0], plain[0][:width * 4])

        ihdr = (width.to_bytes(4, "big") + height.to_bytes(4, "big")
                + bytes([8, 6, 0, 0, 0]))
        # Filter type 1 (Sub) on every row: each byte delta from its left.
        raw = b"".join(
            b"\x01" + bytes((plain[y][i] - plain[y][i - 4]) & 0xFF
                            if i >= 4 else plain[y][i]
                            for i in range(width * 4))
            for y in range(height))
        filtered = self.directory / "filtered.png"
        filtered.write_bytes(
            b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", ihdr)
            + png_chunk(b"IDAT", zlib.compress(raw)) + png_chunk(b"IEND", b""))
        filtered_rows = driver.png_decoded_prefixes(filtered)
        self.assertEqual(filtered_rows, plain_rows)
        # And the decoded difference must still read as a real capture.
        self.assertFalse(driver.png_summary(path)["uniform"])
        self.assertFalse(driver.png_summary(filtered)["uniform"])

    def test_non_png_and_truncated_data_fail_loudly(self):
        not_png = self.directory / "not.png"
        not_png.write_bytes(b"GIF89a")
        with self.assertRaises(driver.CaptureError):
            driver.png_summary(not_png)
        truncated = self.directory / "truncated.png"
        write_png(truncated, 4, 4, [self.row(4, (1, 2, 3, 255))] * 4)
        body = truncated.read_bytes()
        # Locate the IDAT chunk by its kind field and keep only half the
        # compressed payload: an incomplete deflate stream must be reported,
        # never silently judged.
        idat_at = body.index(b"IDAT")
        length = int.from_bytes(body[idat_at - 4:idat_at], "big")
        cut = idat_at + 4 + length // 2
        truncated.write_bytes(body[:cut] + png_chunk(b"IEND", b""))
        with self.assertRaises(driver.CaptureError):
            driver.png_summary(truncated)


class ProvenanceTests(unittest.TestCase):
    def test_provenance_records_window_capture_and_request(self):
        window = {"id": 42, "pid": 4242, "owner": "herogpui-gallery",
                  "title": "HeroGPUI — Gallery",
                  "bounds": {"x": 0.0, "y": 33.0, "w": 1200.0, "h": 800.0}}
        captured = {
            "png": {"width": 2400, "height": 1600, "uniform": False},
            "dpr": 2.0,
            "logical": {"width": 1200.0, "height": 800.0},
        }
        record = driver.provenance(
            ["seq=1", "page=Button", "theme=dark"], window, captured,
            "deadbeef", Path("/target/debug/herogpui-gallery"), "debug",
            {"system": "Darwin"}, {"commit": "abc", "dirty": False})
        self.assertEqual(record["schema"], driver.PROVENANCE_SCHEMA)
        self.assertEqual(record["binary"]["sha256"], "deadbeef")
        self.assertEqual(record["window"]["cg_window_id"], 42)
        self.assertEqual(record["window"]["bounds_pt"]["w"], 1200.0)
        self.assertEqual(record["capture"]["png_width_px"], 2400)
        self.assertEqual(record["capture"]["dpr"], 2.0)
        self.assertEqual(record["capture"]["logical_size_px"], {"width": 1200.0, "height": 800.0})
        self.assertEqual(record["request"]["lines"], ["seq=1", "page=Button", "theme=dark"])

    def test_dpr_fractional_scales_round_for_the_record(self):
        window = {"id": 1, "pid": 1, "owner": None, "title": None,
                  "bounds": {"x": 0.0, "y": 0.0, "w": 1512.0, "h": 982.0}}
        captured = {
            "png": {"width": 2268, "height": 1473, "uniform": False},
            "dpr": 1.5,
            "logical": {"width": 1512.0, "height": 982.0},
        }
        record = driver.provenance(["seq=1"], window, captured, "h", Path("b"),
                                   "debug", {}, {})
        self.assertEqual(record["capture"]["dpr"], 1.5)
        self.assertEqual(record["capture"]["png_height_px"], 1473)


class SlugTests(unittest.TestCase):
    def test_slug_matches_the_driver_naming_style(self):
        self.assertEqual(driver.slug("Label & Messages"), "label-messages")
        self.assertEqual(driver.slug("Combo Box"), "combo-box")
        self.assertEqual(driver.slug(None), "")


if __name__ == "__main__":
    unittest.main()
