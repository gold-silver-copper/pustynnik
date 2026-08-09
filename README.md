# Поустиньникъ

Поустиньникъ (*Pustynnik*, “the hermit”) is an Old Church Slavonic reimagining
of [mrzavec](https://github.com/gold-silver-copper/mrzavec), itself a faithful
Rust/Bevy reconstruction of Rogue 5.4.5.

The player descends from a desert monastery into a shifting cave beneath the
wilderness. The prize on the twenty-sixth level is no longer the Amulet of
Yendor but the **Cross of Saint Clement** (Крьстъ Климента). The dungeon is
inhabited by source-backed creatures from scripture and the medieval natural
world; its provisions and objects have likewise become unleavened bread, herbs,
writings, relics, spears, garments, and gold coins.

Player-facing templates and lexical keys are written directly in historical
Cyrillic Old Church Slavonic. Inflection markers carry OCS citation forms and
are rendered at runtime with the
[`old-church-slavonic`](https://crates.io/crates/old-church-slavonic) crate;
there is no Interslavic vocabulary layer or display transliterator. The
zero-unknown language gate accepts dictionary citations, exact source forms,
metadata-generated forms, and pinned source-example attestations. See
[THEME.md](THEME.md) for the language architecture.

## Run

Stable Rust is required.

```sh
cargo run
```

Movement uses Rogue's `hjklyubn` keys. `>` descends, `<` ascends, `s` searches,
`x` explores, `,` picks up, `i` opens inventory, `?` opens help, and `o` opens
options. Every original keyboard command and the touch-first action sheets are
preserved.

The options screen includes a live typeface selector. Use `N`/`]` and `P`/`[`,
Enter, or pointer/touch input to cycle through all 16 standalone Church Slavonic
font families bundled from the Slavonic Computing Initiative. FiraSlav is the
default because its fixed-width metrics suit the terminal grid.

Native saves default to `~/.pustynnik.save.json`; scores and locks use the same
project prefix. Options may be supplied through `PUSTYNNIKOPTS`.

## Browser build

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.126 --locked
./scripts/build-wasm.sh
python3 -m http.server 8000
```

Open <http://localhost:8000/web/>. The build script places the web package and
the page's Ponomar face under `web/`, so that directory is the deployment
artifact. The browser version stores saves and score tables in
`localStorage`; normal restores remain single-use as in Rogue.

## Deployment

The production game is published at <https://grift.rs/pustynnik/>. Every push
to `main` runs the native and WebAssembly checks, builds the browser artifact,
and deploys `web/` through GitHub Pages. The account-level `grift.rs` custom
domain exposes that project site at the repository-name path.

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo check --target wasm32-unknown-unknown
./scripts/check_lang.sh
```

`examples/ocs_lexicon_probe.rs` is a small real-data probe for the dictionary
cells on which the core theme depends:

```sh
cargo run --example ocs_lexicon_probe
```

## Fonts and provenance

The complete standalone OTF collection currently offered by the
[Slavonic Computing Initiative](https://sci.ponomar.net/fonts.html) is stored in
`assets/fonts/church-slavonic/` under the SIL Open Font License 1.1. The
special-purpose RussianMission font is also preserved under
`assets/fonts/experimental/` with its public-domain notice, but is not offered
as a game face because the catalogue states that it is not a standalone font.
See [THIRD_PARTY_FONTS.md](THIRD_PARTY_FONTS.md).

Code is distributed under BSD-3-Clause. The derivation point and upstream
attribution are recorded in [UPSTREAM.md](UPSTREAM.md). Vocabulary provenance,
stable Wiktionary sense IDs, and thematic substitutions are documented in
[GLOSSARY.md](GLOSSARY.md) and `game-vocabulary.tsv`.
