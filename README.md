# Пустыньникъ

Пустыньникъ (*Pustynnik*, “the hermit”) is an Old Church Slavonic reimagining
of [mrzavec](https://github.com/gold-silver-copper/mrzavec), itself a faithful
Rust/Bevy reconstruction of Rogue 5.4.5.

The player descends from a desert monastery into a shifting cave beneath the
wilderness. The prize on the twenty-sixth level is no longer the Amulet of
Yendor but the **Cross of Saint Clement** (Крьстъ Климента). The dungeon is
inhabited by beings from Slavic folklore, bestiaries, scripture, and medieval
legend; its provisions and objects have likewise become prosphora, herbs,
charters, relics, spears, mail, and gold coins.

This is a first playable language version. Its high-value vocabulary is curated
in historical Cyrillic and inflected at runtime with the
[`old-church-slavonic`](https://crates.io/crates/old-church-slavonic) crate.
Unconverted inherited sentence grammar remains backed by the upstream
Interslavic templates and is projected into historical Cyrillic at the display
boundary. That boundary is explicit: unsupported forms fall back
conservatively instead of being presented as attested dictionary forms. See
[THEME.md](THEME.md) for the language architecture and current limitations.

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
attribution are recorded in [UPSTREAM.md](UPSTREAM.md). The inherited
translation prompts and corpus tools remain in the repository as historical
engineering records; they do not describe the current player-facing language.
