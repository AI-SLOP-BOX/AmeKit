"""Validate the standalone AmeKit controls with a prebuilt amec on Linux."""
import argparse
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
CASES = {
    "Browse": ("destination", "Movies/scene-01.mp4"),
    "Back": ("status", "Cancelled"),
    "Overwrite": ("status", "Confirmed"),
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("amec", type=Path, help="path to an existing amec binary")
    args = parser.parse_args()
    amec = args.amec.resolve()
    for example in ("showcase.ame", "export_controls.ame"):
        subprocess.run([amec, "check", example], cwd=ROOT, check=True)
    for width in (320, 360, 480, 768):
        for button, (key, value) in CASES.items():
            output = subprocess.check_output([
                amec, "measure", "export_controls.ame", "--viewport", f"{width}x300",
                "--max-overflows", "0", "--output", "summary", "--click", button,
                "--assert-state", f"{key}={json.dumps(value)}",
            ], cwd=ROOT, text=True)
            report = json.loads(output)
            frame, = report["viewports"]
            check, = frame["state_assertions"]
            if (not report["passed"] or check["name"] != key or not check["matched"]
                    or frame["layout_overflows"] or frame["clipped_text_pixels"]):
                raise RuntimeError(f"{button} failed at width {width}: {report}")
        print(f"{width}px: Browse, Back and Overwrite passed")


if __name__ == "__main__":
    main()
