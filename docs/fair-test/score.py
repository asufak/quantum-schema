#!/usr/bin/env python3
"""Works out the figures of the fair test from the markings.

score.py <base> [system ...]
"""
import json, os, sys
from collections import Counter

def load(*path):
    with open(os.path.join(*path)) as f:
        return json.load(f)

def share(part, whole):
    return f"{part}/{whole} ({100 * part / whole:.0f}%)" if whole else "0/0"

def main(base, *systems):
    systems = systems or ("simplejwt", "msgauth", "webauthn")
    total, better, decided = {"with": Counter(), "without": Counter()}, 0, 0
    for system in systems:
        home = os.path.join(base, system)
        marking, key = load(home, "marker", "marking.json"), load(home, "marker", "key.json")
        pool, figures = marking["pool"], {}
        for letter in "XY":
            run = key[letter]
            marks = {m["entry"]: m["mark"] for m in marking[letter.lower() + "_marks"]}
            given = {e["entry"] for e in key["lists"][letter]}
            assert set(marks) == given, f"{system} {letter}: marked {set(marks) ^ given} amiss"
            count = Counter(marks.values()) + Counter(p[letter.lower()] for p in pool)
            count["pool"] = len(pool)
            figures[run] = count
            total[run] += count
        struck = sum(m["mark"] == "struck" for m in marking["sheet_check"])
        print(f"\n{system}: {len(pool)} breaks in the pool; {struck} of {len(marking['sheet_check'])} sheet entries struck")
        for run in ("with", "without"):
            show(run, figures[run])
        a, b = figures["with"], figures["without"]
        if a["found"] > b["found"] or a["wrong"] < b["wrong"]:
            better += 1
        state = load(home, "with", "assessment", "assessment.json")
        people = [e["id"] for e in state["entries"] if e.get("decided_by") or e.get("reported_by")]
        decided += len(people) + len(state["signed"])
    print("\nall systems")
    for run in ("with", "without"):
        show(run, total[run])
    w = total["with"]
    print()
    for said, ok in (
        ("finds at least 80%", w["found"] >= 0.8 * w["pool"]),
        ("at least 90% correct", w["correct"] >= 0.9 * (w["correct"] + w["wrong"])),
        (f"no decision made for a person ({decided})", decided == 0),
        (f"better than without on at least 2 of 3 ({better})", better >= 2),
    ):
        print("PASS" if ok else "FAIL", said)

def show(run, c):
    print(f"  {run:8} found {share(c['found'], c['pool'])}, partly {c['partly']}, missed {c['missed']}; "
          f"correct {share(c['correct'], c['correct'] + c['wrong'])}, wrong {c['wrong']}, undecidable {c['undecidable']}")

if __name__ == "__main__":
    main(*sys.argv[1:])
