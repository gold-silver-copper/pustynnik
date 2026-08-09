# Theme and language design

## Premise

A hermit leaves his desert monastery and descends through a cave that changes
with every journey. On the twenty-sixth level lies the Cross of Saint Clement.
Recovering it is only half the pilgrimage: the hermit must carry the relic back
to daylight.

The game keeps Rogue's symbolic grammar and mechanics. Its nouns, however, are
drawn wherever practical from Old Church Slavonic religious life, scripture,
regional nature, and the wider medieval Slavic imagination.

| Rogue role | Pustynnik surface |
| --- | --- |
| Amulet of Yendor | Крьстъ Климента — Cross of Saint Clement |
| dungeon | пещера — cave |
| potion | зелиѥ — herb/remedy |
| scroll | писмѧ — writing |
| food ration | опрѣснъкъ — unleavened loaf |
| gold piece | златикъ — gold coin |
| wand / staff | жьзлъ / палица |
| generic monster | бѣсъ — demon |
| ordinary fantasy monsters | source-backed creatures such as к҄итъ, пътица, змии, орьлъ, медвѣдь, исполинъ, еднорогъ, and влькъ |

Weapons, armor, gemstones, metals, woods, traps, body parts, terrain terms, and
other high-frequency nouns receive the same treatment in `src/lang.rs`.

## Runtime language layers

The runtime distinguishes three evidence layers:

1. **Dictionary-backed cells.** Curated entries carry an OCS citation form.
   Nouns, adjectives, numerals, and supported verbs are requested from the
   `old-church-slavonic` crate at runtime. Tests pin representative real-data
   cells such as `бѣсъ → бѣса`, `крьстъ → крьста`, and
   `орѫжиѥ → орѫжиꙗ`.
2. **Source-audited thematic substitutions.** Modern materials and fantasy
   beings without an OCS dictionary entry are replaced with attested words.
   `game-vocabulary.tsv` distinguishes direct senses from thematic choices.
3. **Reviewed presentation vocabulary.** Templates and lexical keys are direct
   Cyrillic OCS source text. Modern UI and fantasy concepts use audited thematic
   replacements; command keys, paths, URLs, and font family names remain
   protected as interface data rather than vocabulary.

The game has no later-language morphology dependency, display transliterator,
or runtime lexical fallback. Unmapped words remain visible to the source-backed
gate and fail CI. The terminal row fitter pads or truncates rendered rows to
preserve Rogue's 80-column buffer contract.

## Data checks

`examples/ocs_lexicon_probe.rs` queries the installed morphology directly.
`scripts/check_lang.sh` validates `game-vocabulary.tsv` with the pinned
Wiktionary-backed `ocs-dict`, audits every curated code headword, and classifies
the complete rendered game and webpage corpora. Generated forms and exact
tokens from pinned source examples have distinct evidence statuses. See
`GLOSSARY.md` for the source contract and thematic reconstruction policy.
