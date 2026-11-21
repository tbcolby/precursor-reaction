"""Renode capture sequence for Reaction.

Run from xous-dev-toolkit:
    python3 scripts/renode_capture.py --app reaction --script ../precursor-reaction/capture.py

Contract: run(ctl, outdir) -> number of failed steps. The app is already launched.
"""
import os


def run(ctl, outdir) -> int:
    failures = 0

    def shot(name):
        nonlocal failures
        if not ctl.try_screenshot(os.path.join(outdir, name)):
            failures += 1

    shot("01_presets.png")
    ctl.inject_line("")  # Enter: run Mitosis
    ctl.sleep(5.0)
    shot("02_early.png")
    ctl.sleep(20.0)
    shot("03_later.png")
    ctl.inject_line("")  # Enter: pause
    ctl.sleep(1.0)
    shot("04_paused.png")
    return failures
