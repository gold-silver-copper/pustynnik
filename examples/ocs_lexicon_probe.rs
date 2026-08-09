//! Inspect the dictionary identities and common cells used by the game theme.
//!
//! This is intentionally a maintenance tool: it makes additions to the
//! hand-curated game lexicon reviewable against the pinned OCS dictionary.

use old_church_slavonic::{Case, Number, PartOfSpeech, Person, lookup, noun, present};
use pustynnik::lang::{
    MONSTER_LEX, POTION, PronounStyle, WEAPON_LEX, comp_adv, counted, lex, lpart, pers, ph, phrase,
    poss, ppart, speak, v2, v3, v3pl, vimp,
};

fn main() {
    for lemma in [
        "бѣсъ",
        "змии",
        "крьстъ",
        "златикъ",
        "пищꙗ",
        "образъ",
        "съдравьѥ",
        "искоусъ",
        "заповѣдь",
        "дѣиство",
        "чинъ",
        "пѫть",
        "гладъ",
        "слабость",
        "немощь",
        "злато",
        "орѫжиѥ",
        "прьстꙑ",
        "пещера",
        "знамениѥ",
    ] {
        let identities = lookup(lemma, PartOfSpeech::Noun);
        let nom = noun(lemma, Case::Nominative, Number::Singular)
            .map(|forms| forms.primary_text().to_owned());
        let genitive = noun(lemma, Case::Genitive, Number::Singular)
            .map(|forms| forms.primary_text().to_owned());
        println!("{lemma}\t{identities:?}\tnom={nom:?}\tgen={genitive:?}");
    }

    use old_church_slavonic::{Case as IsvCase, Gender, Number as IsvNumber};
    println!(
        "bat.nom={}",
        phrase(&MONSTER_LEX[1], IsvCase::Nominative, IsvNumber::Singular)
    );
    println!(
        "bat.acc={}",
        phrase(&MONSTER_LEX[1], IsvCase::Accusative, IsvNumber::Singular)
    );
    println!(
        "sword.nom={}",
        phrase(&WEAPON_LEX[1], IsvCase::Nominative, IsvNumber::Singular)
    );
    println!(
        "asp.acc={}",
        phrase(&MONSTER_LEX[17], IsvCase::Accusative, IsvNumber::Singular)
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
    for lemma in ["напасти", "оузьрѣти", "трѧсти", "стоꙗти", "сътворити"]
    {
        println!(
            "verb={lemma}\t2sg={:?}\t3sg={:?}",
            present(lemma, Person::Second, Number::Singular),
            present(lemma, Person::Third, Number::Singular)
        );
    }
    println!("v2={}", v2("udarjati"));
    println!("hold.v2={}", v2("dŕžati"));
    println!("v3={}", v3("udarjati"));
    println!("v3pl={}", v3pl("tancevati"));
    println!("vimp={}", vimp("počivati"));
    println!(
        "pers2acc={}",
        pers(
            Person::Second,
            Number::Singular,
            old_church_slavonic::Gender::Masculine,
            Case::Accusative,
            PronounStyle::Clitic,
        )
    );
    println!(
        "pers3gen={}",
        pers(
            Person::Third,
            Number::Singular,
            old_church_slavonic::Gender::Masculine,
            Case::Genitive,
            PronounStyle::AfterPreposition,
        )
    );
    let bag = lex(
        "torba",
        old_church_slavonic::Gender::Feminine,
        old_church_slavonic::Animacy::Inanimate,
    );
    println!(
        "poss={}",
        poss("tvoj", &bag, Case::Locative, Number::Singular)
    );
    println!("comp={}", comp_adv("bystry"));
    println!(
        "ppart={}",
        ppart("opoznati", &bag, Case::Nominative, Number::Singular)
    );
}
