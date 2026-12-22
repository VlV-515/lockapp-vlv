"""Writes the shared cases: every pair of these entries and running apps is compared."""
import json, sys, uuid

names = ["Notes", "NOTES", "Ñandú", "ñANDÚ", "Nandu", "Straße", "STRASSE", "Café", "Cafe\u0301", "日本語", "", " Notes", "İstanbul", "istanbul", "ΟΔΟΣ", "οδος"]
bundles = [None, "com.a.notes", "com.A.notes", "com.b.notes"]
paths = [None, "/Applications/Notes.app", "/Applications/Añadida.app", "/applications/notes.app"]

cases = {
    "applications": [
        {"id": str(uuid.UUID(int=i)).upper(), "displayName": n} | {k: v for k, v in (("bundleIdentifier", b), ("path", p)) if v}
        for i, (n, b, p) in enumerate((n, b, p) for n in names for b in bundles[:3] for p in paths[:3])
    ],
    "running": [
        {k: v for k, v in (("name", n), ("bundleIdentifier", b), ("path", p)) if v is not None}
        for n in [None, *names] for b in bundles for p in paths
    ],
}
json.dump(cases, open(sys.argv[1], "w"), ensure_ascii=False)
