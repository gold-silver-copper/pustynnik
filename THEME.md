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
| scroll | хартиꙗ — charter/parchment |
| food ration | просфора трапеза — prosphora provision |
| gold piece | златица — gold coin |
| wand / staff | жезлъ / посохъ |
| generic monster | бѣсъ — demon |
| ordinary fantasy monsters | creatures such as водьникъ, китоврасъ, змии, грифъ, вила, ѹпирь, навь, лѣшь |

Weapons, armor, gemstones, metals, woods, traps, body parts, terrain terms, and
other high-frequency nouns receive the same treatment in `src/lang.rs`.

## Runtime language layers

The first version intentionally distinguishes three levels of confidence:

1. **Dictionary-backed cells.** Curated entries carry an OCS citation form.
   Nouns, adjectives, numerals, and supported verbs are requested from the
   `old-church-slavonic` crate at runtime. Tests pin representative real-data
   cells such as `бѣсъ → бѣса`, `крьстъ → крьста`, and
   `орѫжиѥ → орѫжиꙗ`.
2. **Productive conservative forms.** When a curated word is absent from the
   imported dictionary, the project applies a small, explicit hard-stem
   fallback. These forms are useful game language, not a claim of manuscript
   attestation.
3. **Inherited sentence scaffolding.** The upstream Interslavic template system
   still supplies much of the connective prose and unsupported verbal grammar.
   Immediately before presentation, `church_slavonic_surface` projects this
   layer into historical Cyrillic while protecting command keys, paths, URLs,
   quoted option keys, and font family names.

This architecture makes incomplete coverage visible in the code and lets the
curated OCS layer grow without inventing dictionary evidence. A later language
pass should replace the inherited sentence scaffolding with independently
specified OCS syntax and productive verb classes.

## Data checks

`examples/ocs_lexicon_probe.rs` queries the installed dictionary directly and
prints the cells used by the core theme. Unit tests also exercise those cells,
numeral government, fallback behavior, surface projection, and font catalogue
navigation. `game-lexicon.tsv` and the older Interslavic prompt documents remain
as records of the upstream translation machinery rather than as authority for
the new OCS vocabulary.
