#!/usr/bin/env python3
"""Extract OCS-bearing Rust string literals for static vocabulary checking."""

import pathlib
import re


REPO = pathlib.Path(__file__).resolve().parent.parent
SOURCES = (
    "game.rs",
    "help.rs",
    "main.rs",
    "save.rs",
    "score.rs",
)
STRING = re.compile(r'"(?:\\.|[^"\\])*"', flags=re.DOTALL)
MARKER = re.compile(r"⟨([^⟩]+)⟩")
PLACEHOLDER = re.compile(r"\{[^{}]*\}|<[^<>]*>")
CYRILLIC = re.compile(r"[\u0400-\u052f\ua640-\ua69f]")


def unescape_rust(body: str) -> str:
    body = re.sub(
        r"\\u\{([0-9A-Fa-f]+)\}",
        lambda match: chr(int(match.group(1), 16)),
        body,
    )
    return (
        body.replace(r"\n", "\n")
        .replace(r"\r", "\n")
        .replace(r"\t", " ")
        .replace(r'\"', '"')
        .replace(r"\\", "\\")
    )


def expand_marker(match: re.Match[str]) -> str:
    # Keep lexical citations but remove ASCII marker tags and feature codes.
    return " ".join(part for part in match.group(1).split(":") if CYRILLIC.search(part))


def main() -> None:
    for name in SOURCES:
        source = (REPO / "src" / name).read_text(encoding="utf-8")
        test_module = source.rfind("#[cfg(test)]\nmod tests")
        if test_module != -1:
            source = source[:test_module]
        # Scroll titles are intentionally assembled from non-word fragments;
        # they are not semantic game prose or dictionary claims.
        source = re.sub(
            r"const SYLLABLES:.*?= &\[(.*?)\];",
            "",
            source,
            flags=re.DOTALL,
        )
        for match in STRING.finditer(source):
            literal = unescape_rust(match.group(0)[1:-1])
            if not CYRILLIC.search(literal):
                continue
            literal = MARKER.sub(expand_marker, literal)
            literal = PLACEHOLDER.sub(" ", literal)
            # Keyboard responses and short-option flags are interface data,
            # not Latin vocabulary.
            literal = re.sub(r"(?<![A-Za-z])[A-Za-z](?![A-Za-z])", " ", literal)
            for line in literal.splitlines():
                if line.strip():
                    print(line)


if __name__ == "__main__":
    main()
