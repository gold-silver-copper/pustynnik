#!/usr/bin/env python3
"""Verify that every curated OCS citation in game source has lexical evidence."""

import csv
import json
import pathlib
import re
import subprocess
import sys

REPO = pathlib.Path(__file__).resolve().parent.parent
SRC = REPO / "src"
LANG = SRC / "lang.rs"
MANIFEST = REPO / "game-vocabulary.tsv"
DICT = REPO / "scripts" / "run-ocs-dict.sh"


def marker_lemmas(source: str) -> set[str]:
    """Extract dictionary citations from the renderer's public marker syntax."""
    lemmas: set[str] = set()
    for body in re.findall(r"⟨([^⟩]+)⟩", source):
        parts = body.split(":")
        tag = parts[0]
        if tag == "n" and len(parts) > 1:
            lemmas.add(parts[1])
        elif tag == "a" and len(parts) > 2:
            lemmas.update(parts[1:3])
        elif tag == "ap" and len(parts) > 2:
            lemmas.update(parts[1:3])
        elif tag == "sup" and len(parts) > 2:
            lemmas.update(parts[1:3])
        elif tag in {
            "v1",
            "v2",
            "v3",
            "v3p",
            "vim",
            "vpf3",
            "v3h",
            "lp",
            "pp",
            "adv",
            "cav",
            "cmp",
        } and len(parts) > 1:
            lemmas.add(parts[1])
    return lemmas


def curated_lemmas(source: str) -> set[str]:
    # Nouns used by the static lexicon and adjective heads attached to phrases.
    lemmas = set(re.findall(r'\blex(?:_indecl)?\(\s*"([^"]+)"', source))
    lemmas.update(re.findall(r'\bph\(Some\("([^"]+)"\)', source))

    # Appearance adjectives are stored as a plain string array.
    colors = re.search(
        r"pub const COLOR_ADJ:.*?= \[(.*?)\];",
        source,
        flags=re.DOTALL,
    )
    if not colors:
        raise RuntimeError("cannot find COLOR_ADJ")
    lemmas.update(re.findall(r'"([^"]+)"', colors.group(1)))

    # Direct morphology calls used to construct effect labels outside markers.
    lemmas.update(re.findall(r'\bgerund_nom\("([^"]+)"\)', source))

    # Marker literals in the actual player-facing modules. Tests in lang.rs
    # deliberately contain malformed markers, so that file is not scanned here.
    for path in (SRC / name for name in ("game.rs", "help.rs", "main.rs", "save.rs", "score.rs")):
        lemmas.update(marker_lemmas(path.read_text(encoding="utf-8")))

    fruit = re.search(r'pub const DEFAULT_FRUIT: &str = "([^"]+)"', source)
    if not fruit:
        raise RuntimeError("cannot find DEFAULT_FRUIT")
    lemmas.add(fruit.group(1))
    return {lemma for lemma in lemmas if re.search(r"[\u0400-\u052f\ua640-\ua69f]", lemma)}


def proper_names() -> set[str]:
    with MANIFEST.open(newline="", encoding="utf-8") as handle:
        return {
            row["lemma"]
            for row in csv.DictReader(handle, delimiter="\t")
            if row["status"] == "proper-name"
        }


def lookup(lemma: str) -> list[dict]:
    result = subprocess.run(
        [str(DICT), "show", lemma, "--json"],
        check=False,
        capture_output=True,
        text=True,
        cwd=REPO,
    )
    if result.returncode != 0:
        raise RuntimeError(result.stderr.strip() or f"lookup failed for {lemma}")
    return json.loads(result.stdout)


def main() -> int:
    lemmas = curated_lemmas(LANG.read_text(encoding="utf-8"))
    names = proper_names()
    unresolved = []
    for lemma in sorted(lemmas - names):
        if not lookup(lemma):
            unresolved.append(lemma)

    if unresolved:
        print("OCS VOCABULARY: FAIL — unresolved curated headwords", file=sys.stderr)
        for lemma in unresolved:
            print(f"  {lemma}", file=sys.stderr)
        return 1

    unused_names = names - lemmas
    if unused_names:
        print("OCS VOCABULARY: FAIL — unused proper-name exemptions", file=sys.stderr)
        for lemma in sorted(unused_names):
            print(f"  {lemma}", file=sys.stderr)
        return 1

    print(
        f"OCS VOCABULARY: PASS — {len(lemmas) - len(names)} source-backed "
        f"headwords and {len(names)} reviewed proper name(s)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
