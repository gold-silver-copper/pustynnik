# Upstream and derivation

Поустиньникъ is derived from
[`gold-silver-copper/mrzavec`](https://github.com/gold-silver-copper/mrzavec),
using commit `7f541753024392d4a055f04f44f72e2bc9a2faa9` as its starting point.
That project declares the BSD-3-Clause license in its Cargo package metadata.

The inherited game is a Rust/Bevy reconstruction of Rogue 5.4.5. Pustynnik
preserves its simulation, controls, save semantics, touch interface, and
browser port while changing the identity, world, vocabulary, language surface,
font system, documentation, package metadata, and storage namespace.

Substantial changes in this derivative include:

- the Поустиньникъ identity and hermit/cave/relic narrative;
- the Cross of Saint Clement as the quest object;
- an Old Church Slavonic-themed item, material, monster, and environment lexicon;
- runtime use of the `old-church-slavonic` inflection engine for curated forms;
- direct Cyrillic OCS templates and dictionary-backed inflection-marker lemmas;
- sixteen selectable Church Slavonic font families; and
- separate `.pustynnik` native paths and `pustynnik` browser storage keys.

Rogue and its historical game design remain the work of their respective
authors. No endorsement by the upstream project or original Rogue authors is
implied.
