"""The README charts come from the same release records as the history page."""
import json
import re
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

STORE = Path(__file__).resolve().with_name("store.py")


class Chart(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.data = Path(folder.name)

    def store(self, version, times, *, platform="linux-x64", cpu="A & B", harness="one",
              hosted="github-hosted", software=None, rendered=None, main=None, drawing=None, pictures=None):
        record = {
            "schema": 1, "version": version, "platform": platform, "commit": "abc", "date": "2026-12-01",
            "machine": {"cpu": cpu, "runner_environment": hosted}, "harness": {"tree": harness},
            "prepare": {"results": [{"scene": "idle", "library": lib, "median_us": us} for lib, us in times.items()]},
            "software": software or {},
        }
        if rendered is not None:
            record["rendered"] = rendered
        if drawing:
            record["drawing"] = {"1x": {"results": drawing}}
        if main:
            record |= {"commit": main[0], "date": main[1], "tag": None}
        path = self.data / "record.json"
        path.write_text(json.dumps(record), encoding="utf-8")
        subprocess.run([sys.executable, "-B", STORE, "--data", self.data,
                        "--main" if main else "--record", path, *(["--drawing", pictures] if pictures else [])], check=True, stdout=subprocess.DEVNULL)

    def test_latest_linux_release_and_backfill(self):
        self.store("0.221.0", {"ruin": 777}, platform="windows-x64")
        self.assertIn("No Linux releases", (self.data / "frames.svg").read_text(encoding="utf-8"))
        self.store("0.220.0", {"ruin": 123}, cpu="Other", hosted="self-hosted")
        self.store("0.220.0", {"ruin": 1250, "dear-imgui": 710, "egui": 4200})
        self.store("0.219.0", {"ruin": 0.25})
        self.store("0.219.1", {"egui": 5700}, harness="two")
        for name in ("frames.svg", "frames-dark.svg"):
            root = ET.parse(self.data / name)
            labels = {node.text: node for node in root.findall("{*}text")}
            self.assertIn("Linux x64 · 3 releases", labels)
            self.assertIn("v0.220.0 · A & B", labels)
            self.assertEqual(labels["710 µs"].get("font-weight"), "700")
            self.assertIn("1,250 µs", labels)
            self.assertIn("4,200 µs", labels)
            paths = root.findall("{*}path")
            marks = [p for p in paths if "stroke-dasharray" in p.attrib]
            self.assertTrue(marks)
            self.assertTrue(all(p.get("d").count("M") == 2 for p in marks))
            ruin = next(p for p in paths if p.get("stroke") == labels["Ruin"].get("fill"))
            self.assertEqual(ruin.get("d").count("M"), 2)  # No line across the gap at 0.219.1.
            self.assertNotIn("L", ruin.get("d"))

    def test_archive_is_kept_out_of_both_charts_and_their_scales(self):
        old = ["0.99.0", "0.218.0", "0.218.1", "0.219.0-rc.1"]
        for version in old + ["0.219.0", "1.0.0"]:
            us = 99999 if version in old else 20
            row = {"scene": "counter", "backend": "ruin-cpu", "complete_us": us}
            self.store(version, {"ruin": us}, software={"1x": {"results": [row]}})
            if version == old[-1]:
                self.assertIn("No Linux releases measured from 0.219.0", (self.data / "frames.svg").read_text(encoding="utf-8"))
        index = json.loads((self.data / "index.json").read_text(encoding="utf-8"))
        self.assertEqual([v["version"] for v in index["versions"]], old + ["0.219.0", "1.0.0"])
        for name in ["frames", "completed"]:
            for suffix in [".svg", "-dark.svg"]:
                chart = ET.parse(self.data / (name + suffix))
                labels = [node.text for node in chart.findall("{*}text")]
                self.assertIn("Linux x64 · 2 releases", labels)
                self.assertIn("0.219.0", labels)
                self.assertIn("1.0.0", labels)
                self.assertEqual(labels.count("20 µs"), 1)
                self.assertNotIn("1×", labels)  # A lone measurement has no competitor.
                line = next(p for p in chart.findall("{*}path") if "stroke-linecap" in p.attrib)
                self.assertEqual(line.get("d").count("L"), 1)

    def test_linear_axis_includes_zero_and_halfway_is_half_the_height(self):
        for i, us in enumerate([0, 10, 20]):
            self.store(f"0.{219 + i}.0", {"ruin": us})
        chart = ET.parse(self.data / "frames.svg")
        line = next(p for p in chart.findall("{*}path") if "stroke-linecap" in p.attrib)
        bottom, middle, top = map(float, re.findall(r",([\d.]+)", line.get("d")))
        self.assertLess(top, bottom)
        self.assertEqual(middle, (top + bottom) / 2)
        self.assertIn("20 µs", [node.text for node in chart.findall("{*}text")])

    def test_completed_frames_have_their_own_chart_and_scale(self):
        rows = [{"scene": "counter", "backend": lib, "complete_us": us, "completed": 120}
                for lib, us in [("ruin-cpu", 37), ("rmlui-gl3", 14500), ("thorvg-sw", 65)]]
        rows.append({"scene": "column", "backend": "ruin-cpu", "complete_us": 42, "completed": 0})
        self.store("0.219.0", {"ruin": 17}, software={
            "1x": {"results": rows},
            "2x": {"results": [{"scene": "column", "backend": "ruin-cpu", "complete_us": 999}]},
        })
        for suffix in [".svg", "-dark.svg"]:
            labels = [node.text for node in ET.parse(self.data / ("completed" + suffix)).findall("{*}text")]
            for label in ["CPU mode · Time to draw a frame", "One counter", "37 µs", "1×", "14,500 µs", "392×"]:
                self.assertIn(label, labels)
            for label in ["One column", "17 µs", "42 µs", "999 µs", "ThorVG", "65 µs"]:
                self.assertNotIn(label, labels)
            self.assertNotIn("14,500 µs", (self.data / ("frames" + suffix)).read_text(encoding="utf-8"))

    def test_drawing_alone_is_a_table_of_ruin_and_thorvg(self):
        def times(ruin):
            return [{"scene": "boxes", "backend": lib, "complete_us": us} for lib, us in [("ruin-cpu", ruin), ("thorvg-sw", 300)]]

        with tempfile.TemporaryDirectory() as pictures:
            picture = Path(pictures) / "boxes.png"
            picture.write_bytes(b"new")
            self.store("0.220.0", {"ruin": 17}, drawing=times(600), pictures=pictures)
            # An earlier release measured later changes neither the table nor the pictures.
            picture.write_bytes(b"old")
            self.store("0.219.0", {"ruin": 17}, drawing=times(150), pictures=pictures)
        self.assertEqual((self.data / "drawing" / "boxes.png").read_bytes(), b"new")
        for name in ("drawing.svg", "drawing-dark.svg"):
            labels = [node.text for node in ET.parse(self.data / name).findall("{*}text")]
            for label in ["v0.220.0", "ThorVG", "Move boxes", "600 µs", "2×", "300 µs", "1×", "–"]:
                self.assertIn(label, labels)
            self.assertNotIn("150 µs", labels)

    def test_gpu_preview_only_changes_for_the_planned_pc(self):
        cpu = "Intel(R) Core(TM) i5-14400F"
        adapter = {"device": "NVIDIA GeForce GTX 1650", "device type": "DiscreteGpu", "backend": "Vulkan"}
        rows = [{"scene": "hover", "backend": lib, "complete_us": us, "completed": 120}
                for lib, us in [("ruin-cpu", 1), ("ruin-gpu", 21), ("imgui-wgpu", 42), ("egui-wgpu", 63)]]
        suite = {"environment": adapter, "results": rows}
        self.store("0.219.0", {"ruin": 17}, software={"1x": {"results": [rows[0]]}})
        for version, platform, processor, rendered in [
            ("0.220.0", "windows-x64", cpu, {"1x": suite}),
            ("0.221.0", "linux-x64", "Other", {"1x": suite}),
            ("0.222.0", "linux-x64", cpu, {"1x": dict(suite, environment=dict(adapter, device="Other"))}),
            ("0.223.0", "linux-x64", cpu, {"2x": suite}),
            ("0.224.0", "linux-x64", cpu, {"1x": dict(suite, results=[rows[0]])}),
            ("0.225.0", "linux-x64", cpu, {"1x": dict(suite, environment={**adapter, "device type": "Cpu"})}),
        ]:
            self.store(version, {}, platform=platform, cpu=processor, hosted="self-hosted", rendered=rendered)
        for name in ("gpu.svg", "gpu-dark.svg"):
            chart = ET.parse(self.data / name)
            labels = [node.text for node in chart.findall("{*}text")]
            for label in ("Coming soon", "Intel Core i5-14400F", "GeForce GTX 1650 · 4 GB",
                          "16 GB DDR4", "512 GB NVMe SSD", "Linux x64 · 5.6 L all-aluminum case"):
                self.assertIn(label, labels)
            for system in ("Ruin", "Dear ImGui", "egui", "RmlUi", "Chrome", "Firefox",
                           "WebKitGTK", "Flutter (Impeller)", "Dioxus", "macOS", "Safari"):
                self.assertIn(system, " ".join(labels))
            self.assertEqual(labels.count("–"), 8)
            self.assertFalse(any(label.endswith(("µs", "×")) for label in labels))
            self.assertFalse(chart.findall("{*}circle"))

        self.store("0.219.0", {}, cpu=cpu, hosted="self-hosted", rendered={"1x": suite})
        for suffix in (".svg", "-dark.svg"):
            chart = ET.parse(self.data / ("gpu" + suffix))
            labels = [node.text for node in chart.findall("{*}text")]
            for label in ("GPU mode · Time to draw a frame", "Linux x64 · 1 release", "0.219.0",
                          "21 µs", "42 µs", "63 µs", "1×", "2×", "3×"):
                self.assertIn(label, labels)
            for label in ("Coming soon", "RmlUi", "ThorVG", "wgpu · lavapipe", "1 µs"):
                self.assertNotIn(label, labels)
            self.assertEqual(labels.count("wgpu"), 3)
            self.assertEqual(len(chart.findall("{*}circle")), 3)
            cpu_chart = (self.data / ("completed" + suffix)).read_text(encoding="utf-8")
            self.assertIn(">1 µs<", cpu_chart)
            self.assertNotIn(">21 µs<", cpu_chart)
            self.assertIn(">17 µs<", (self.data / ("frames" + suffix)).read_text(encoding="utf-8"))

    def test_main_is_one_point_past_the_releases_and_apart_from_them(self):
        def rows(us):
            return {"1x": {"results": [{"scene": "hover", "backend": lib, "complete_us": value}
                                       for lib, value in [("ruin-cpu", us), ("egui-wgpu", 50)]]}}

        def chart(name):
            root = ET.parse(self.data / name)
            return root, [node.text for node in root.findall("{*}text")]

        def index():
            return json.loads((self.data / "index.json").read_text(encoding="utf-8"))

        self.store("0.219.0", {"ruin": 10, "egui": 40}, software=rows(30))
        self.store("0.220.0", {"ruin": 20, "egui": 40}, software=rows(20))
        before, (_, without) = index(), chart("frames.svg")
        # The workspace still has the last release's version on main.
        self.store("0.220.0", {"ruin": 77, "egui": 88}, software=rows(66), main=("1" * 40, "2026-12-02T10:00:00-05:00"))
        newest = rows(10)
        newest["1x"]["results"].append({"scene": "scroll", "backend": "ruin-cpu", "complete_us": 9})
        self.store("0.220.0", {"ruin": 5, "egui": 40}, software=newest, main=("2" * 40, "2026-12-03T10:00:00-05:00"))
        # A run of an earlier commit that ends last doesn't move it back.
        self.store("0.220.0", {"ruin": 77}, main=("1" * 40, "2026-12-02T10:00:00-05:00"))
        after = index()
        self.assertEqual((after["versions"], after["setups"]), (before["versions"], before["setups"]))
        self.assertIsNone(before["main"])
        self.assertEqual(after["main"]["platforms"]["linux-x64"]["commit"], "2" * 40)
        self.assertEqual([p.name for p in (self.data / "main").iterdir()], ["linux-x64.json"])
        for name in ("frames.svg", "frames-dark.svg", "completed.svg", "completed-dark.svg"):
            root, labels = chart(name)
            self.assertIn("Linux x64 · 2 releases · Ring: main at 222222222, 2026-12-03", labels)
            self.assertTrue(labels[labels.index("Scene") - 2].startswith("v0.220.0"))
            self.assertIn("main", labels)
            if name.startswith("completed"):
                self.assertNotIn("Scroll a list", labels)  # No release has it yet.
            rings = [n for n in root.iter() if n.get("class") == "main" and n.tag.endswith("circle")]
            self.assertEqual(len(rings), 2)
            dots = [float(n.get("cx")) for n in root.findall("{*}circle") if n.get("class") != "main"]
            self.assertEqual(len(dots), 4)
            self.assertGreaterEqual(min(float(rings[0].get("cx")) - x for x in dots[:2]), 34)
        # The numbers are still the release's.
        _, labels = chart("frames.svg")
        self.assertEqual([t for t in labels if t.endswith(("µs", "×"))], [t for t in without if t.endswith(("µs", "×"))])

        # Main's point would be behind a release that came out since.
        self.store("0.221.0", {"ruin": 20})
        self.assertIsNotNone(index()["main"])  # Its commit is of 2026-12-01, so main is still past it.
        path = self.data / "runs" / "0.221.0"
        for file in path.iterdir():
            file.write_text(file.read_text(encoding="utf-8").replace('"2026-12-01"', '"2026-12-04T00:00:00+00:00"'), encoding="utf-8")
        subprocess.run([sys.executable, "-B", STORE, "--data", self.data, "--migrate"], check=True, stdout=subprocess.DEVNULL)
        self.assertIsNone(index()["main"])
        self.assertNotIn("main", chart("frames.svg")[1])

    def test_remeasurement_replaces_the_point(self):
        self.store("1.0.0", {"ruin": 13})
        self.store("1.0.0", {"ruin": 0.75, "ruin-im": 20})
        chart = ET.parse(self.data / "frames.svg")
        self.assertEqual(len(chart.findall("{*}circle")), 1)
        labels = [node.text for node in chart.findall("{*}text")]
        self.assertIn("0.75 µs", labels)
        self.assertNotIn("13 µs", labels)

    def test_multiplier_colors_are_consistent_and_only_winners_have_badges(self):
        libraries = ["ruin-cpu", "imgui-wgpu", "egui-wgpu", "rmlui-gl3"]
        rows = [{"scene": scene, "backend": lib, "complete_us": us, "completed": 120}
                for scene, times in [("hover", [1, 2, 10, 100]), ("scroll", [2, 2, 20, 60000]),
                                      ("redraw", [0.5, 9000, 700, 800])]
                for lib, us in zip(libraries, times)]
        self.store("0.219.0", {}, software={"1x": {"results": rows}})
        for name in ("completed.svg", "completed-dark.svg"):
            root = ET.parse(self.data / name)
            labels = [n for n in root.findall("{*}text") if n.text.endswith("×")]
            self.assertEqual([n.text for n in labels],
                             ["1×", "2×", "10×", "100×", "1×", "1×", "10×", "30,000×"])
            # Where nothing changed, Ruin draws nothing: times, and no comparison of them.
            texts = [n.text for n in root.findall("{*}text")]
            self.assertIn("9,000 µs", texts[texts.index("Nothing changed"):])
            colors = [n.get("fill") for n in labels]
            self.assertEqual(len(set(colors[1:4])), 3)
            self.assertEqual(colors[2:4], colors[6:])  # The outlier saturates without rescaling the row.
            self.assertEqual(labels[3].get("font-weight"), "700")
            badges = [n for n in root.findall("{*}rect") if n.get("width") != "100%"]
            self.assertEqual(len(badges), 3)
            for label in labels:
                x, y = float(label.get("x")), float(label.get("y"))
                covered = any(float(r.get("x")) <= x <= float(r.get("x")) + float(r.get("width"))
                              and float(r.get("y")) <= y <= float(r.get("y")) + float(r.get("height"))
                              for r in badges)
                self.assertEqual(covered, label.text == "1×")
