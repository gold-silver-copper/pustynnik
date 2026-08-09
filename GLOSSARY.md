# Old Church Slavonic vocabulary record

`game-vocabulary.tsv` is the semantic contract for player-facing vocabulary.
It is validated by `ocs-dict`, the offline Wiktionary-backed dictionary in the
`church-slavonic` workspace. Game templates, marker lemmas, and lexical tables
use the reviewed OCS citation forms directly.

The manifest has three trust states:

- `attested`: the selected Wiktionary sense directly matches the game concept;
- `thematic`: the lemma and selected sense are attested, but the game
  deliberately reimagines a modern or fantasy concept through it;
- `proper-name`: a reviewed project name for which no dictionary sense is
  claimed.

Every attested or thematic row pins a stable dictionary sense ID. The gate also
extracts direct `lex` entries, inflection-marker lemmas, and adjective/verb
mappings from the source and requires every non-name headword to resolve. This
closes the gap between a reviewed manifest and the code that actually renders
the game.

## Core terms

| Game role | OCS lemma | Decision |
| --- | --- | --- |
| player | поустиньникъ | attested desert-dwelling hermit; also the corrected display title |
| dungeon | пещера | attested cave, cavern, or dungeon |
| quest object | крьстъ | thematic Cross of Saint Clement |
| potion | зелиѥ | thematic fresh plant or herb |
| scroll | писмѧ | thematic writing; replaces an unsupported parchment label |
| ring | прьстꙑ | attested ring; `прьстень` is an inflected surface form |
| wand | жьзлъ | thematic stick or staff |
| staff | палица | attested staff |
| ration | опрѣснъкъ | thematic unleavened loaf |
| food | пищꙗ | attested food |
| gold piece | златикъ | attested gold coin |
| generic monster | бѣсъ | thematic demon or evil spirit |
| generic trap | сѣть | attested snare, trap, or net |
| dungeon image | образъ | thematic image, kept distinct from `писмѧ` |

## Creature reconstruction

The A–Z mechanics and glyphs are unchanged. Unsupported fantasy or modern
species are replaced with creatures and hostile figures actually present in the
source vocabulary.

| Rogue role | OCS surface concept |
| --- | --- |
| aquator | к҄итъ — whale |
| bat | пътица — bird |
| centaur | кон҄ь — horse |
| dragon | змии — dragon |
| emu | вранъ — raven |
| venus flytrap | моуха — fly |
| griffin | орьлъ — eagle |
| hobgoblin | неприꙗзнь — devil |
| ice monster | стоуденъ медвѣдь — cold bear |
| jabberwock | скотъ — animal |
| kestrel | акридъ — locust |
| leprechaun | тать — thief |
| medusa | змиꙗ — snake |
| nymph | доухъ — spirit |
| orc | тоуръ — bull |
| phantom | проказа — demon |
| quagga | волъ — ox |
| rattlesnake | великъ чрьвь — great worm |
| snake | жаба — frog |
| troll | исполинъ — giant |
| black unicorn | чрьнъ еднорогъ — black unicorn |
| vampire | мрьтвьць — corpse |
| wraith | бѣсъ — evil spirit |
| xeroc | хꙑщьникъ — predator |
| yeti | влькъ — wolf |
| zombie | мрьтвьць — corpse |

## Appearance vocabularies

Rogue needs more distinct random appearances than the surviving Wiktionary
snapshot supplies exact OCS gemstone, tree, and metal names for. The arrays
therefore use attested thematic vocabularies:

- stones draw from stone, metals, earth, salt, sulfur, wax, incense, oil, bone,
  horn, and rock;
- woods draw from trees, vines, herbs, forests, flowers, seed, fruit, hay,
  branch, and leaf vocabulary;
- metals draw from the same attested material palette without pretending that
  aluminium, titanium, or other anachronistic substances have ancient names;
- unsupported modern color distinctions become independently attested visual or
  sensory qualities such as fiery, pale, cold, clear, bitter, and muddy.

These substitutions are mechanics-neutral. The arrays store the OCS citation
forms themselves, and the player sees those lemmas or their generated forms.

## Verification

Run the complete language gate with a sibling `church-slavonic` workspace or an
installed `ocs-dict` binary:

```sh
./scripts/check_lang.sh
```

The gate validates the manifest, audits every curated code headword, renders the
dynamic game corpus, extracts every OCS-bearing player-facing Rust literal and
the visible webpage prose, and requires zero unclassified tokens. A source audit
rejects the distinctive Latin orthography used by the former Interslavic layer,
while the marker audit validates every lexical citation in player-facing
templates. `web/ocs-source-allow.txt` contains only the reviewed proper-name
forms for Clement; `web/ocs-page-allow.txt` is limited to reviewed web prose
forms and proper or technical names absent from the current source snapshot.
