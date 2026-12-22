"""Compares both outputs. Only the differences listed here are expected."""
import json, sys
from pathlib import Path

out = Path(sys.argv[1])
failures = 0


def report(name, total, wrong, intended=0):
    global failures
    failures += len(wrong)
    print(f"{name}: {total} compared, {len(wrong)} unexpected, {intended} intended differences")
    for item in wrong[:8]:
        print("   ", item)


def rust(name):
    """Drops what the Rust test runner prints around the answer."""
    return [line[1:] for line in (out / name).read_text().splitlines() if line.startswith("\x1f")]


cases = json.loads((out / "cases.json").read_text())
old, new = (out / "match.swift").read_text().splitlines(), rust("match.rust")
wrong, intended = [], 0
assert len(old) == len(new)
for a, b in zip(old, new):
    if a == b:
        continue
    i, j, before = a.split()
    entry, running = cases["applications"][int(i)], cases["running"][int(j)]
    # Fixed bug: an unrelated app with the same name was locked too.
    if before == "true" and entry.get("bundleIdentifier"):
        intended += 1
    # An entry without a name matched apps without a name.
    elif before == "true" and not entry["displayName"]:
        intended += 1
    else:
        wrong.append((entry, running, a, b))
report("matching", len(old), wrong, intended)

old, new = (out / "describe.swift").read_text().splitlines(), rust("describe.rust")
report("system apps", len(old), sorted(set(old) ^ set(new)))


def settings(line):
    *values, applications = line.split("\t")
    return values, json.loads(applications)


for name in ("swift-to-rust", "rust-to-swift"):
    a, b = (settings(lines[-1]) for lines in ((out / f"{name}.swift").read_text().splitlines(), rust(f"{name}.rust")))
    report(f"settings {name}", 4 + len(a[1]), [] if a == b else [(a, b)])

CHANGED = {"unlock", "activate", "startAtLogin", "iconGrid"}
old, new = json.loads((out / "texts.swift").read_text()), json.loads(Path("src/lib/texts.json").read_text())
pairs = [(lang, key, text, new[lang].get(key)) for lang in old for key, text in old[lang].items()]
different = [p for p in pairs if p[2] != p[3]]
report("texts", len(pairs), [p for p in different if p[1] not in CHANGED], len([p for p in different if p[1] in CHANGED]))

sys.exit(bool(failures))
