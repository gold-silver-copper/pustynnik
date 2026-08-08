//! Inspect the dictionary identities and common cells used by the game theme.
//!
//! This is intentionally a maintenance tool: it makes additions to the
//! hand-curated game lexicon reviewable against the pinned OCS dictionary.

use old_church_slavonic::{Case, Number, PartOfSpeech, lookup, noun};
use pustynnik::lang::{MONSTER_LEX, POTION, WEAPON_LEX, counted, lpart, ph, phrase, speak};

fn main() {
    for lemma in [
        "бѣсъ",
        "змии",
        "кънига",
        "крьстъ",
        "хлѣбъ",
        "злато",
        "орѫжиѥ",
        "брънь",
        "жезлъ",
        "посохъ",
        "пръстень",
        "пещера",
        "пустыньникъ",
        "знамениѥ",
    ] {
        let identities = lookup(lemma, PartOfSpeech::Noun);
        let nom = noun(lemma, Case::Nominative, Number::Singular)
            .map(|forms| forms.primary_text().to_owned());
        let genitive = noun(lemma, Case::Genitive, Number::Singular)
            .map(|forms| forms.primary_text().to_owned());
        println!("{lemma}\t{identities:?}\tnom={nom:?}\tgen={genitive:?}");
    }

    use interslavic::{Case as IsvCase, Gender, Number as IsvNumber};
    println!(
        "bat.nom={}",
        phrase(&MONSTER_LEX[1], IsvCase::Nom, IsvNumber::Singular)
    );
    println!(
        "bat.acc={}",
        phrase(&MONSTER_LEX[1], IsvCase::Acc, IsvNumber::Singular)
    );
    println!(
        "sword.nom={}",
        phrase(&WEAPON_LEX[1], IsvCase::Nom, IsvNumber::Singular)
    );
    println!(
        "asp.acc={}",
        phrase(&MONSTER_LEX[17], IsvCase::Acc, IsvNumber::Singular)
    );
    let potion = ph(None, POTION);
    println!(
        "potions={}, {}, {}",
        counted(1, &potion),
        counted(3, &potion),
        counted(7, &potion)
    );
    println!(
        "lpart={}",
        lpart("ubiti", Gender::Feminine, IsvNumber::Singular)
    );
    for template in [
        "⟨v2:čuti⟩ sę ⟨cav:siľny⟩",
        "⟨n:strěla:nom⟩ ⟨ty:acc⟩ ⟨lp:ubiti:f⟩",
        "v ⟨a:tvoj:torba:loc⟩ ⟨n:torba:loc⟩ ne jest ⟨n:město:gen⟩",
    ] {
        println!("speak={}", speak(template));
    }
}
