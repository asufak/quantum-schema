#!/usr/bin/env python3
"""Starts the runs of the fair test. See README.md in this directory.

run.py <base> <system> <sheet|with|without|marker>

<base> holds one directory per system with its source in `src`. Nothing
here builds or runs a system: the sessions have tools that read files, or
the method server, which only reads.
"""
import json, os, random, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SERVER = os.path.join(ROOT, "quantumschema/target/release/quantumschema")
MODEL = "claude-opus-5-5"

def obj(**fields):
    return {"type": "object", "properties": fields, "required": list(fields), "additionalProperties": False}

def some(item):
    return {"type": "array", "items": item}

TEXT = {"type": "string"}

def word(*words):
    return {"type": "string", "enum": list(words)}

LIST = obj(entries=some(obj(place=TEXT, object=TEXT, breaks=TEXT, because=TEXT)))
MARKS = some(obj(entry=TEXT, mark=word("correct", "wrong", "undecidable"), reason=TEXT))
GRADE = word("found", "partly", "missed")
MARKING = obj(
    sheet_check=some(obj(entry=TEXT, mark=word("stands", "struck"), reason=TEXT)),
    x_marks=MARKS, y_marks=MARKS,
    pool=some(obj(name=TEXT, place=TEXT, entries=some(TEXT), x=GRADE, y=GRADE)),
)

def entries(home, run):
    with open(os.path.join(home, run, "list.json")) as f:
        return json.load(f)["entries"]

def numbered(letter, items):
    return [dict(entry=f"{letter}{n}", **item) for n, item in enumerate(items, 1)]

def marker_prompt(home, text):
    order = ["with", "without"]
    random.SystemRandom().shuffle(order)
    lists = {"SHEET": numbered("S", entries(home, "sheet"))}
    for letter, run in zip("XY", order):
        items = entries(home, run)
        random.SystemRandom().shuffle(items)
        lists[letter] = numbered(letter, items)
    with open(os.path.join(home, "marker", "key.json"), "w") as f:
        json.dump({"X": order[0], "Y": order[1], "lists": lists}, f, indent=1, ensure_ascii=False)
    for name, items in lists.items():
        text += f"\n{name}\n{json.dumps(items, indent=1, ensure_ascii=False)}\n"
    return text

def main(base, system, run):
    home = os.path.join(os.path.abspath(base), system)
    src, work = os.path.join(home, "src"), os.path.join(home, run)
    os.makedirs(os.path.join(work, "empty"))  # fails if the run was done before
    with open(os.path.join(HERE, "prompts", run + ".md")) as f:
        text = f.read().replace("{SRC}", src)
    if run == "marker":
        text = marker_prompt(home, text)
    command = ["claude", "-p", "--restricted", "--strict-mcp-config", "--disable-slash-commands",
               "--model", MODEL, "--no-session-persistence", "--output-format", "stream-json", "--verbose",
               "--json-schema", json.dumps(MARKING if run == "marker" else LIST)]
    if run == "with":
        servers = {"mcpServers": {"pqtrace": {"command": SERVER, "args": [
            "method", "serve", src, "--out", os.path.join(work, "assessment")]}}}
        command += ["--tools", "", "--allowedTools", "mcp__pqtrace", "--mcp-config", json.dumps(servers)]
    else:
        command += ["--tools", "Read,Grep,Glob", "--allowedTools", "Read,Grep,Glob", "--add-dir", src]
    with open(os.path.join(work, "session.jsonl"), "w") as out, open(os.path.join(work, "errors.txt"), "w") as err:
        subprocess.run(command, input=text, text=True, stdout=out, stderr=err, cwd=os.path.join(work, "empty"))
    result = {}
    with open(os.path.join(work, "session.jsonl")) as f:
        for line in f:
            event = json.loads(line)
            if event.get("type") == "result":
                result = event
    answer = result.get("structured_output")
    if not answer:
        sys.exit(f"{system} {run}: no answer: {result.get('subtype')} {str(result.get('result'))[:300]}")
    with open(os.path.join(work, "marking.json" if run == "marker" else "list.json"), "w") as f:
        json.dump(answer, f, indent=1, ensure_ascii=False)
    print(system, run, "done:", {k: len(v) for k, v in answer.items()}, "turns", result.get("num_turns"))

if __name__ == "__main__":
    main(*sys.argv[1:])
