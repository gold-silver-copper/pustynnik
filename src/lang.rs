//! Old Church Slavonic game lexicon and conservative inflection helpers.
//!
//! Message templates use Old Church Slavonic Cyrillic citation forms directly.
//! Curated vocabulary is inflected by `old-church-slavonic`; unattested fantasy
//! names use the small, explicit fallback below.

use old_church_slavonic as ocs;
pub use old_church_slavonic::{Animacy, Case, Gender, Number, Person};
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PronounStyle {
    Clitic,
    Full,
    AfterPreposition,
}

/// A declinable OCS noun with its agreement data.
#[derive(Clone, Copy)]
pub struct Lex {
    /// OCS citation form used directly by message templates.
    pub lemma: &'static str,
    pub gender: Gender,
    pub animacy: Animacy,
    pub indecl: bool,
}

/// A noun phrase: optional agreeing adjective plus head noun. The adjective is
/// stored as its OCS nominative-singular masculine citation form.
#[derive(Clone, Copy)]
pub struct Phrase {
    pub adj: Option<&'static str>,
    pub head: Lex,
}

pub const fn lex(lemma: &'static str, gender: Gender, animacy: Animacy) -> Lex {
    Lex {
        lemma,
        gender,
        animacy,
        indecl: false,
    }
}
pub const fn lex_indecl(lemma: &'static str, gender: Gender, animacy: Animacy) -> Lex {
    Lex {
        lemma,
        gender,
        animacy,
        indecl: true,
    }
}
pub const fn ph(adj: Option<&'static str>, head: Lex) -> Phrase {
    Phrase { adj, head }
}

use Animacy::{Animate, Inanimate};
use Gender::{Feminine, Masculine, Neuter};

fn has_cyrillic(text: &str) -> bool {
    text.chars()
        .any(|ch| matches!(ch as u32, 0x0400..=0x052f | 0x2de0..=0x2dff | 0xa640..=0xa69f))
}

fn ocs_verb_lemma(key: &str) -> Option<&str> {
    has_cyrillic(key).then_some(key)
}

fn ocs_present(key: &str, person: Person, number: Number) -> Option<String> {
    let lemma = ocs_verb_lemma(key)?;
    ocs::verb(lemma, person, number)
        .ok()
        .map(|forms| forms.primary_text().to_owned())
}

fn trim_suffix<'a>(word: &'a str, suffix: &str) -> Option<&'a str> {
    word.strip_suffix(suffix)
}

fn ocs_noun_lemma(key: &str) -> Option<&str> {
    has_cyrillic(key).then_some(key)
}

/// Transparent fallback for game-specific names absent from the attested
/// dictionary. It covers only the productive hard-stem cells the game asks
/// for; unsupported shapes remain in citation form rather than being guessed.
fn fallback_ocs_noun(l: &Lex, citation: &str, case: Case, number: Number) -> String {
    if l.indecl {
        return citation.to_owned();
    }
    if let Some(stem) = trim_suffix(citation, "ъ") {
        let ending = match (number, case) {
            (Number::Singular, Case::Nominative) => "ъ",
            (Number::Singular, Case::Accusative) if l.animacy == Animate => "а",
            (Number::Singular, Case::Accusative) => "ъ",
            (Number::Singular, Case::Genitive) => "а",
            (Number::Singular, Case::Dative) => "у",
            (Number::Singular, Case::Instrumental) => "омь",
            (Number::Singular, Case::Locative) => "ѣ",
            (Number::Plural, Case::Nominative) => "и",
            (Number::Plural, Case::Accusative) if l.animacy == Animate => "ъ",
            (Number::Plural, Case::Accusative) => "и",
            (Number::Plural, Case::Genitive) => "ъ",
            (Number::Plural, Case::Dative) => "омъ",
            (Number::Plural, Case::Instrumental) => "ꙑ",
            (Number::Plural, Case::Locative) => "ѣхъ",
            (Number::Dual, _) | (_, Case::Vocative) => return citation.to_owned(),
        };
        return format!("{stem}{ending}");
    }
    if let Some(stem) = trim_suffix(citation, "а") {
        let ending = match (number, case) {
            (Number::Singular, Case::Nominative) => "а",
            (Number::Singular, Case::Accusative) => "ѫ",
            (Number::Singular, Case::Genitive) => "ꙑ",
            (Number::Singular, Case::Dative | Case::Locative) => "ѣ",
            (Number::Singular, Case::Instrumental) => "оѭ",
            (Number::Plural, Case::Nominative | Case::Accusative) => "ꙑ",
            (Number::Plural, Case::Genitive) => "ъ",
            (Number::Plural, Case::Dative) => "амъ",
            (Number::Plural, Case::Instrumental) => "ами",
            (Number::Plural, Case::Locative) => "ахъ",
            (Number::Dual, _) | (_, Case::Vocative) => return citation.to_owned(),
        };
        return format!("{stem}{ending}");
    }
    if let Some(stem) = trim_suffix(citation, "о") {
        let ending = match (number, case) {
            (Number::Singular, Case::Nominative | Case::Accusative) => "о",
            (Number::Singular, Case::Genitive) => "а",
            (Number::Singular, Case::Dative) => "у",
            (Number::Singular, Case::Instrumental) => "омь",
            (Number::Singular, Case::Locative) => "ѣ",
            (Number::Plural, Case::Nominative | Case::Accusative) => "а",
            (Number::Plural, Case::Genitive) => "ъ",
            (Number::Plural, Case::Dative) => "омъ",
            (Number::Plural, Case::Instrumental) => "ꙑ",
            (Number::Plural, Case::Locative) => "ѣхъ",
            (Number::Dual, _) | (_, Case::Vocative) => return citation.to_owned(),
        };
        return format!("{stem}{ending}");
    }
    if let Some(stem) = trim_suffix(citation, "ѥ") {
        let ending = match (number, case) {
            (Number::Singular, Case::Nominative | Case::Accusative) => "ѥ",
            (Number::Singular, Case::Genitive) => "ꙗ",
            (Number::Singular, Case::Dative) => "ю",
            (Number::Singular, Case::Instrumental) => "емь",
            (Number::Singular, Case::Locative) => "и",
            (Number::Plural, Case::Nominative | Case::Accusative) => "ꙗ",
            (Number::Plural, Case::Genitive) => "ь",
            (Number::Plural, Case::Dative) => "емъ",
            (Number::Plural, Case::Instrumental) => "и",
            (Number::Plural, Case::Locative) => "ихъ",
            (Number::Dual, _) | (_, Case::Vocative) => return citation.to_owned(),
        };
        return format!("{stem}{ending}");
    }
    citation.to_owned()
}

/// Decline a lexicon noun. Attested cells come from the OCS engine.
pub fn decl(l: &Lex, case: Case, number: Number) -> String {
    if l.indecl {
        return l.lemma.to_string();
    }
    if let Some(citation) = ocs_noun_lemma(l.lemma) {
        return ocs::noun(citation, case, number)
            .map(|forms| forms.primary_text().to_owned())
            .unwrap_or_else(|_| fallback_ocs_noun(l, citation, case, number));
    }
    l.lemma.to_string()
}

fn ocs_adjective_lemma(key: &str) -> Option<&str> {
    has_cyrillic(key).then_some(key)
}

fn fallback_ocs_adjective(citation: &str, l: &Lex, case: Case, number: Number) -> String {
    let Some(stem) = citation.strip_suffix('ъ') else {
        return citation.to_owned();
    };
    if number != Number::Singular {
        return match case {
            Case::Nominative => format!("{stem}ии"),
            Case::Accusative if l.animacy == Animate => format!("{stem}ꙑихъ"),
            Case::Accusative => format!("{stem}ии"),
            Case::Genitive | Case::Locative => format!("{stem}ꙑихъ"),
            Case::Dative => format!("{stem}ꙑимъ"),
            Case::Instrumental => format!("{stem}ꙑими"),
            Case::Vocative => citation.to_owned(),
        };
    }
    match (l.gender, case) {
        (Masculine, Case::Nominative) => format!("{stem}ꙑи"),
        (Masculine, Case::Accusative) if l.animacy == Animate => format!("{stem}аго"),
        (Masculine, Case::Accusative) => format!("{stem}ꙑи"),
        (Masculine, Case::Genitive) => format!("{stem}аго"),
        (Masculine, Case::Dative) => format!("{stem}ому"),
        (Masculine, Case::Instrumental) => format!("{stem}ꙑимь"),
        (Masculine, Case::Locative) => format!("{stem}ѣмь"),
        (Feminine, Case::Nominative) => format!("{stem}аꙗ"),
        (Feminine, Case::Accusative) => format!("{stem}ѫѭ"),
        (Feminine, Case::Genitive) => format!("{stem}ꙑѩ"),
        (Feminine, Case::Dative | Case::Locative) => format!("{stem}ѣи"),
        (Feminine, Case::Instrumental) => format!("{stem}оѭ"),
        (Neuter, Case::Nominative | Case::Accusative) => format!("{stem}оѥ"),
        (Neuter, Case::Genitive) => format!("{stem}аго"),
        (Neuter, Case::Dative) => format!("{stem}ому"),
        (Neuter, Case::Instrumental) => format!("{stem}ꙑимь"),
        (Neuter, Case::Locative) => format!("{stem}ѣмь"),
        (_, Case::Vocative) => citation.to_owned(),
    }
}

/// Decline an adjective to agree with a lexicon noun.
pub fn adj_for(a: &str, l: &Lex, case: Case, number: Number) -> String {
    if let Some(citation) = ocs_adjective_lemma(a) {
        return ocs::adjective(citation, case, number, l.gender, l.animacy)
            .map(|forms| forms.primary_text().to_owned())
            .unwrap_or_else(|_| fallback_ocs_adjective(citation, l, case, number));
    }
    a.to_string()
}

/// Decline a full phrase (agreeing adjective + head noun).
pub fn phrase(p: &Phrase, case: Case, number: Number) -> String {
    match p.adj {
        Some(a) => format!(
            "{} {}",
            adj_for(a, &p.head, case, number),
            decl(&p.head, case, number)
        ),
        None => decl(&p.head, case, number),
    }
}

/// Numeral government for a counted phrase in a syntactic slot.
pub fn counted_in(n: u64, p: &Phrase, case: Case) -> String {
    let (governed_case, governed_number) = if n % 10 == 1 && n % 100 != 11 {
        (case, Number::Singular)
    } else if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) {
        (Case::Genitive, Number::Singular)
    } else {
        (Case::Genitive, Number::Plural)
    };
    phrase(p, governed_case, governed_number)
}

/// Convenience wrapper for nominative counted phrases.
pub fn counted(n: u32, p: &Phrase) -> String {
    counted_in(n as u64, p, Case::Nominative)
}

/// Genitive singular of a verb's verbal noun — the standard "X of <doing>"
/// effect-name pattern. Verbal nouns are neuter.
/// Gerund nominative/accusative (used after "za" — for neuter nouns the
/// accusative equals this form, which is an official paradigm cell).
pub fn gerund_nom(infinitive: &str) -> String {
    ocs_verb_lemma(infinitive)
        .and_then(|lemma| ocs::verbal_noun(lemma).ok())
        .map_or_else(|| infinitive.to_string(), |forms| forms.into_primary_text())
}

pub fn gerund_gen(infinitive: &str) -> String {
    let verbal_noun = gerund_nom(infinitive);
    ocs::noun(&verbal_noun, Case::Genitive, Number::Singular)
        .map_or(verbal_noun, |forms| forms.into_primary_text())
}

fn gen_sg(l: &Lex) -> String {
    decl(l, Case::Genitive, Number::Singular)
}
fn gen_pl(l: &Lex) -> String {
    decl(l, Case::Genitive, Number::Plural)
}

// ---------------------------------------------------------------------------
// Speech helpers: the only source of inflected word forms in game text.
// Every form is produced by the OCS engine and memoized process-wide.
// ---------------------------------------------------------------------------

type FormCache = Mutex<HashMap<(u8, String, u8), String>>;

fn cache() -> &'static FormCache {
    static CACHE: OnceLock<FormCache> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn memo(kind: u8, lemma: &str, cell: u8, produce: impl FnOnce() -> String) -> String {
    let key = (kind, lemma.to_string(), cell);
    let lock = |m: &'static FormCache| m.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(hit) = lock(cache()).get(&key) {
        return hit.clone();
    }
    let value = produce();
    lock(cache()).insert(key, value.clone());
    value
}

/// Second-person-singular present — the narration voice.
pub fn v2(inf: &str) -> String {
    memo(1, inf, 0, || {
        ocs_present(inf, Person::Second, Number::Singular).unwrap_or_else(|| inf.to_string())
    })
}

/// Third-person-singular present.
pub fn v3(inf: &str) -> String {
    memo(1, inf, 1, || {
        ocs_present(inf, Person::Third, Number::Singular).unwrap_or_else(|| inf.to_string())
    })
}

/// Third-person-plural present.
pub fn v3pl(inf: &str) -> String {
    memo(1, inf, 2, || {
        ocs_present(inf, Person::Third, Number::Plural).unwrap_or_else(|| inf.to_string())
    })
}

/// 1st-person-singular present (wizard-mode voice).
pub fn v1(inf: &str) -> String {
    memo(1, inf, 3, || {
        ocs_present(inf, Person::First, Number::Singular).unwrap_or_else(|| inf.to_string())
    })
}

/// Imperative second-person singular.
pub fn vimp(inf: &str) -> String {
    memo(1, inf, 4, || {
        if let Some(lemma) = ocs_verb_lemma(inf)
            && let Ok(forms) = ocs::imperative(lemma, Person::Second, Number::Singular)
        {
            return forms.primary_text().to_owned();
        }
        inf.to_string()
    })
}

/// Bare l-participle for fixed-gender past subjects.
pub fn lpart(inf: &str, gender: Gender, number: Number) -> String {
    let cell = 10 + gender as u8 * 2 + number as u8;
    memo(2, inf, cell, || {
        if let Some(lemma) = ocs_verb_lemma(inf)
            && let Ok(forms) = ocs::l_participle(lemma, gender, number)
        {
            return forms.primary_text().to_owned();
        }
        inf.to_string()
    })
}

/// Past passive participle agreeing with a lexicon noun.
pub fn ppart(inf: &str, l: &Lex, case: Case, number: Number) -> String {
    let cell = 40 + case as u8 * 12 + number as u8 * 6 + l.gender as u8 * 2 + l.animacy as u8;
    memo(3, inf, cell, || {
        let Some(lemma) = ocs_verb_lemma(inf) else {
            return inf.to_string();
        };
        ocs::past_passive_participle(lemma)
            .and_then(|participle| participle.short(case, number, l.gender, l.animacy))
            .map_or_else(|_| inf.to_string(), |forms| forms.into_primary_text())
    })
}

/// Personal pronoun; panics on unattested cells so a template bug is loud.
pub fn pers(
    person: Person,
    number: Number,
    gender: Gender,
    case: Case,
    style: PronounStyle,
) -> String {
    let (lemma, person_feature, gender_feature) = if person == Person::Third {
        // `и` is an oblique-only third-person paradigm; OCS uses `тъ` for
        // the corresponding nominative cells.
        let lemma = if case == Case::Nominative {
            "тъ"
        } else {
            "и"
        };
        (lemma, None, Some(gender))
    } else {
        ("азъ", Some(person), None)
    };
    let forms = ocs::advanced::raw_features::closed_class(
        lemma,
        ocs::PartOfSpeech::Pronoun,
        ocs::advanced::cells::ClosedClassCell {
            case,
            number,
            gender: gender_feature,
            person: person_feature,
        },
    )
    .expect("template requests an unattested personal-pronoun cell");
    let selected = match style {
        PronounStyle::Clitic => forms.texts().last().unwrap_or(forms.primary_text()),
        PronounStyle::Full | PronounStyle::AfterPreposition => forms.primary_text(),
    };
    if style == PronounStyle::AfterPreposition
        && person == Person::Third
        && !selected.starts_with('н')
    {
        format!("н{selected}")
    } else {
        selected.to_string()
    }
}

/// Possessive or pronominal determiner agreeing with a lexicon noun.
pub fn poss(lemma: &str, l: &Lex, case: Case, number: Number) -> String {
    let cell = 40 + case as u8 * 12 + number as u8 * 6 + l.gender as u8 * 2 + l.animacy as u8;
    memo(4, lemma, cell, || {
        ocs::advanced::raw_features::closed_class(
            lemma,
            ocs::PartOfSpeech::Pronoun,
            ocs::advanced::cells::ClosedClassCell {
                case,
                number,
                gender: Some(l.gender),
                person: None,
            },
        )
        .map_or_else(|_| lemma.to_string(), |forms| forms.into_primary_text())
    })
}

fn determiner(lemma: &str, l: &Lex, case: Case, number: Number) -> Option<String> {
    if matches!(lemma, "твои" | "мои") {
        return Some(poss(lemma, l, case, number));
    }
    if lemma == "вьсь" {
        return ocs::adjective("вьсь", case, number, l.gender, l.animacy)
            .ok()
            .map(|forms| forms.into_primary_text());
    }
    let citation = match lemma {
        "тъ" => "тъ",
        "вьсѣкъ" => "вьсѣкъ",
        "кꙑи" => "кꙑи",
        _ => return None,
    };
    let forms = if citation == "кꙑи" {
        ocs::advanced::raw_features::closed_class(
            citation,
            ocs::PartOfSpeech::Determiner,
            ocs::advanced::cells::ClosedClassCell {
                case,
                number,
                gender: Some(l.gender),
                person: None,
            },
        )
    } else {
        ocs::advanced::raw_features::closed_class(
            citation,
            ocs::PartOfSpeech::Pronoun,
            ocs::advanced::cells::ClosedClassCell {
                case,
                number,
                gender: Some(l.gender),
                person: None,
            },
        )
    };
    forms.ok().map(|forms| forms.into_primary_text())
}

fn interrogative(lemma: &str, case: Case) -> Option<String> {
    let (citation, negative) = match lemma {
        "чьто" => ("чьто", false),
        "къто" => ("къто", false),
        "ничьтоже" => ("чьто", true),
        "никътоже" => ("къто", true),
        _ => return None,
    };
    let forms = ocs::advanced::raw_features::closed_class(
        citation,
        ocs::PartOfSpeech::Pronoun,
        ocs::advanced::cells::ClosedClassCell {
            case,
            number: Number::Singular,
            gender: None,
            person: None,
        },
    )
    .ok()?;
    let form = forms.primary_text();
    Some(if negative {
        format!("ни{form}же")
    } else {
        form.to_owned()
    })
}

fn adverbial_adjective(key: &str) -> Option<String> {
    let lemma = ocs_adjective_lemma(key)?;
    ocs::short_adjective(
        lemma,
        Case::Nominative,
        Number::Singular,
        Gender::Neuter,
        Animacy::Inanimate,
    )
    .ok()
    .map(|forms| forms.into_primary_text())
}

/// Comparative adverb.
pub fn comp_adv(a: &str) -> String {
    memo(5, a, 0, || match a {
        "бꙑстръ" | "льгъкъ" => "брьзо".to_string(),
        "добръ" | "крѣпъкъ" | "слабъ" => "вельми".to_string(),
        _ => ocs_adjective_lemma(a).unwrap_or(a).to_string(),
    })
}

// ---------------------------------------------------------------------------
// Item-class head nouns
// ---------------------------------------------------------------------------

pub const POTION: Lex = lex("зелиѥ", Neuter, Inanimate);
pub const SCROLL: Lex = lex("писмѧ", Neuter, Inanimate);
pub const RING: Lex = lex("прьстꙑ", Masculine, Inanimate);
pub const WAND: Lex = lex("жьзлъ", Masculine, Inanimate);
pub const STAFF: Lex = lex("палица", Feminine, Inanimate);
pub const AMULET: Lex = lex("крьстъ", Masculine, Inanimate);
pub const FOOD_PORTION: Lex = lex("опрѣснъкъ", Masculine, Inanimate);
pub const FOOD: Lex = lex("пищꙗ", Feminine, Inanimate);
pub const GOLD_COIN: Lex = lex("златикъ", Masculine, Inanimate);
pub const MONSTER: Lex = lex("бѣсъ", Masculine, Animate);
pub const TRAP: Lex = lex("сѣть", Feminine, Inanimate);
pub const DEFAULT_FRUIT: &str = "смокꙑ";

// ---------------------------------------------------------------------------
// Monsters — indexed like monster::MONSTERS (A..Z). Glyphs stay A–Z.
// ---------------------------------------------------------------------------

pub const MONSTER_LEX: [Phrase; 26] = [
    ph(None, lex("к҄итъ", Masculine, Animate)),
    ph(None, lex("пътица", Feminine, Animate)),
    ph(None, lex("кон҄ь", Masculine, Animate)),
    ph(None, lex("змии", Masculine, Animate)),
    ph(None, lex("вранъ", Masculine, Animate)),
    ph(None, lex("моуха", Feminine, Animate)),
    ph(None, lex("орьлъ", Masculine, Animate)),
    ph(None, lex("неприꙗзнь", Feminine, Animate)),
    ph(Some("стоуденъ"), lex("медвѣдь", Masculine, Animate)),
    ph(None, lex("скотъ", Masculine, Animate)),
    ph(None, lex("акридъ", Masculine, Animate)),
    ph(None, lex("тать", Masculine, Animate)),
    ph(None, lex("змиꙗ", Feminine, Animate)),
    ph(None, lex("доухъ", Masculine, Animate)),
    ph(None, lex("тоуръ", Masculine, Animate)),
    ph(None, lex("проказа", Feminine, Animate)),
    ph(None, lex("волъ", Masculine, Animate)),
    ph(Some("великъ"), lex("чрьвь", Masculine, Animate)),
    ph(None, lex("жаба", Feminine, Animate)),
    ph(None, lex("исполинъ", Masculine, Animate)),
    ph(Some("чрьнъ"), lex("еднорогъ", Masculine, Animate)),
    ph(None, lex("мрьтвьць", Masculine, Animate)),
    ph(None, lex("бѣсъ", Masculine, Animate)),
    ph(None, lex("хꙑщьникъ", Masculine, Animate)),
    ph(None, lex("влькъ", Masculine, Animate)),
    ph(None, lex("мрьтвьць", Masculine, Animate)),
];

// ---------------------------------------------------------------------------
// Weapons / armor — indexed like item::WEAPON_NAMES / ARMOR_NAMES.
// ---------------------------------------------------------------------------

pub const WEAPON_LEX: [Phrase; 9] = [
    ph(None, lex("палица", Feminine, Inanimate)),
    ph(Some("дльгъ"), lex("мечь", Masculine, Inanimate)),
    ph(Some("малъ"), lex("лѫкъ", Masculine, Inanimate)),
    ph(None, lex("стрѣла", Feminine, Inanimate)),
    ph(None, lex("ножь", Masculine, Inanimate)),
    ph(Some("великъ"), lex("мечь", Masculine, Inanimate)),
    ph(None, lex("дрьколь", Masculine, Inanimate)),
    ph(None, lex("камꙑ", Masculine, Inanimate)),
    ph(None, lex("копиѥ", Neuter, Inanimate)),
];

pub const ARMOR_LEX: [Phrase; 8] = [
    ph(Some("мѧкъкъ"), lex("одежда", Feminine, Inanimate)),
    ph(Some("тѧжькъ"), lex("одежда", Feminine, Inanimate)),
    ph(Some("крѣпъкъ"), lex("одежда", Feminine, Inanimate)),
    ph(Some("перьнатъ"), lex("одежда", Feminine, Inanimate)),
    ph(None, lex("пленица", Feminine, Inanimate)),
    ph(Some("троудьнъ"), lex("одежда", Feminine, Inanimate)),
    ph(Some("троудьнъ"), lex("одежда", Feminine, Inanimate)),
    ph(None, lex("щитъ", Masculine, Inanimate)),
];

// ---------------------------------------------------------------------------
// Traps — indexed like game::TRAP_NAMES (no articles; nominative base).
// ---------------------------------------------------------------------------

pub const TRAP_LEX: [Phrase; 8] = [
    ph(None, lex("пропасть", Feminine, Inanimate)),
    ph(Some("ѫзъкъ"), lex("осило", Neuter, Inanimate)),
    ph(Some("тихъ"), lex("ловъ", Masculine, Inanimate)),
    ph(Some("лютъ"), lex("мрѣжа", Feminine, Inanimate)),
    ph(None, lex("врьтьпъ", Masculine, Inanimate)),
    ph(Some("зълъ"), lex("ꙗма", Feminine, Inanimate)),
    ph(Some("ветъхъ"), lex("ровъ", Masculine, Inanimate)),
    ph(Some("таінъ"), lex("пропадь", Feminine, Inanimate)),
];

// ---------------------------------------------------------------------------
// Appearance vocabularies. Colors are adjective lemmas (agree with the item
// noun); stones/woods/metals are nouns used as "iz <Gen>" material phrases.
// ---------------------------------------------------------------------------

pub const COLOR_ADJ: [&str; 27] = [
    "бѣлъ",
    "чрьнъ",
    "чрьвл҄енъ",
    "син҄ь",
    "сѣръ",
    "зеленъ",
    "жлътъ",
    "пламѣнъ",
    "смѣдъ",
    "сѣдинавъ",
    "блѣдъ",
    "тьмьнъ",
    "златьнъ",
    "свѣтьлъ",
    "сладъкъ",
    "ꙗснъ",
    "авьнъ",
    "кꙑсѣлъ",
    "прѣсвѣтьлъ",
    "стоуденъ",
    "чистъ",
    "горькъ",
    "сланъ",
    "топлъ",
    "тинавъ",
    "несвѣтьлъ",
    "льгъкъ",
];

pub const STONE_LEX: [Lex; 26] = [
    lex("камꙑ", Masculine, Inanimate),
    lex("жоупелъ", Masculine, Inanimate),
    lex("осла", Feminine, Inanimate),
    lex("злато", Neuter, Inanimate),
    lex("сьребро", Neuter, Inanimate),
    lex("мѣдь", Feminine, Inanimate),
    lex("желѣзо", Neuter, Inanimate),
    lex("олово", Neuter, Inanimate),
    lex("роуда", Feminine, Inanimate),
    lex("воскъ", Masculine, Inanimate),
    lex("соль", Masculine, Inanimate),
    lex("пѣсъкъ", Masculine, Inanimate),
    lex("прахъ", Masculine, Inanimate),
    lex("пръсть", Feminine, Inanimate),
    lex("брьна", Feminine, Inanimate),
    lex("тина", Feminine, Inanimate),
    lex("кадило", Neuter, Inanimate),
    lex("тьмиꙗнъ", Masculine, Inanimate),
    lex("пьцьлъ", Masculine, Inanimate),
    lex("масло", Neuter, Inanimate),
    lex("мастъ", Masculine, Inanimate),
    lex("сѣраа", Feminine, Inanimate),
    lex("кость", Feminine, Inanimate),
    lex("рогъ", Masculine, Inanimate),
    lex("стѣна", Feminine, Inanimate),
    lex("акротомъ", Masculine, Inanimate),
];

pub const WOOD_LEX: [Lex; 33] = [
    lex("аблань", Feminine, Inanimate),
    lex("аблъко", Neuter, Inanimate),
    lex("бꙑльѥ", Neuter, Inanimate),
    lex("виноградъ", Masculine, Inanimate),
    lex("вльчьць", Masculine, Inanimate),
    lex("градъ", Masculine, Inanimate),
    lex("дрѣво", Neuter, Inanimate),
    lex("дѫбъ", Masculine, Inanimate),
    lex("зелиѥ", Neuter, Inanimate),
    lex("злакъ", Masculine, Inanimate),
    lex("лоза", Feminine, Inanimate),
    lex("лозиѥ", Neuter, Inanimate),
    lex("лѣсъ", Masculine, Inanimate),
    lex("маслина", Feminine, Inanimate),
    lex("овоще", Neuter, Inanimate),
    lex("рѣпиѥ", Neuter, Inanimate),
    lex("садъ", Masculine, Inanimate),
    lex("смокꙑ", Feminine, Inanimate),
    lex("соушило", Neuter, Inanimate),
    lex("тиса", Feminine, Inanimate),
    lex("трава", Feminine, Inanimate),
    lex("трьнъ", Masculine, Inanimate),
    lex("трьстьѥ", Neuter, Inanimate),
    lex("чрѣшьнꙗ", Feminine, Inanimate),
    lex("дрѧзга", Feminine, Inanimate),
    lex("дѫбрава", Feminine, Inanimate),
    lex("цвѣтъ", Masculine, Inanimate),
    lex("цвѣтьце", Masculine, Inanimate),
    lex("сѣмѧ", Neuter, Inanimate),
    lex("плодъ", Masculine, Inanimate),
    lex("сѣно", Neuter, Inanimate),
    lex("вѣтвь", Feminine, Inanimate),
    lex("сѫкъ", Masculine, Inanimate),
];

pub const METAL_LEX: [Lex; 22] = [
    lex("мѣдь", Feminine, Inanimate),
    lex("желѣзо", Neuter, Inanimate),
    lex("злато", Neuter, Inanimate),
    lex("сьребро", Neuter, Inanimate),
    lex("олово", Neuter, Inanimate),
    lex("роуда", Feminine, Inanimate),
    lex("воскъ", Masculine, Inanimate),
    lex("соль", Masculine, Inanimate),
    lex("жоупелъ", Masculine, Inanimate),
    lex("сѣраа", Feminine, Inanimate),
    lex("пьцьлъ", Masculine, Inanimate),
    lex("масло", Neuter, Inanimate),
    lex("мастъ", Masculine, Inanimate),
    lex("кадило", Neuter, Inanimate),
    lex("тьмиꙗнъ", Masculine, Inanimate),
    lex("кость", Feminine, Inanimate),
    lex("рогъ", Masculine, Inanimate),
    lex("прахъ", Masculine, Inanimate),
    lex("пѣсъкъ", Masculine, Inanimate),
    lex("пръсть", Feminine, Inanimate),
    lex("брьна", Feminine, Inanimate),
    lex("тина", Feminine, Inanimate),
];

/// OCS `отъ <Gen>` material phrase for stones, woods, and metals.
pub fn material_of(l: &Lex) -> String {
    format!("отъ {}", gen_sg(l))
}

/// Stick material: wood for staves, metal for wands.
pub fn stick_material_lex(is_staff: bool, index: usize) -> Lex {
    if is_staff {
        WOOD_LEX[index]
    } else {
        METAL_LEX[index]
    }
}

/// Decline a word we hold no metadata for (the user-editable fruit name):
/// dictionary lookup with ending-based fallback.
pub fn decl_guess(word: &str, case: Case, number: Number) -> String {
    if word
        .chars()
        .any(|ch| ('\u{0400}'..='\u{052f}').contains(&ch))
    {
        return ocs::noun(word, case, number)
            .map(|forms| forms.primary_text().to_owned())
            .unwrap_or_else(|_| word.to_owned());
    }
    word.to_owned()
}

/// Adverbial/predicative color ("glows red"): neuter Nom sg form.
pub fn color_adv(color: &str) -> String {
    let target = lex("слово", Neuter, Inanimate);
    adj_for(color, &target, Case::Nominative, Number::Singular)
}

/// Masculine nominative color agreeing with the shield headword.
pub fn color_masc_nom(color: &str) -> String {
    let target = lex("щитъ", Masculine, Inanimate);
    adj_for(color, &target, Case::Nominative, Number::Singular)
}

/// Instrumental neuter color.
pub fn color_ins_n(color: &str) -> String {
    let target = lex("слово", Neuter, Inanimate);
    adj_for(color, &target, Case::Instrumental, Number::Singular)
}

// ---------------------------------------------------------------------------
// Magic-effect names, always genitive after the class head noun
// Every form is produced by the crate at call time.
// ---------------------------------------------------------------------------

const SILA: Lex = lex("сила", Feminine, Inanimate);
const BRONJA: Lex = lex("одежда", Feminine, Inanimate);
const ORUZJE: Lex = lex("орѫжиѥ", Neuter, Inanimate);
const TROUBLE: Lex = lex("бѣда", Feminine, Inanimate);
const DREAM: Lex = lex("съниѥ", Neuter, Inanimate);
const POISON: Lex = lex("ꙗдъ", Masculine, Inanimate);
const SENSE: Lex = lex("чоувьство", Neuter, Inanimate);
const ELEVATION: Lex = lex("възнесениѥ", Neuter, Inanimate);
const SPEED: Lex = lex("скорость", Feminine, Inanimate);
const BLINDNESS: Lex = lex("слѣпота", Feminine, Inanimate);
const SHIELD: Lex = lex("щитъ", Masculine, Inanimate);
const SIGHT: Lex = lex("видъ", Masculine, Inanimate);
const BEAUTY: Lex = lex("красота", Feminine, Inanimate);
const SKILL: Lex = lex("хѫдожьствиѥ", Neuter, Inanimate);
const ATTACK: Lex = lex("сърѧщꙗ", Feminine, Inanimate);
const LIFE: Lex = lex("животъ", Masculine, Inanimate);
const SILENCE: Lex = lex("тишина", Feminine, Inanimate);
const LIGHT: Lex = lex("свѣтъ", Masculine, Inanimate);
const DARKNESS: Lex = lex("тьма", Feminine, Inanimate);
const LIGHTNING: Lex = lex("блискъ", Masculine, Inanimate);
const FIRE: Lex = lex("огнь", Masculine, Inanimate);
const FROST: Lex = lex("мразъ", Masculine, Inanimate);
const IMAGE: Lex = lex("образъ", Masculine, Inanimate);
const END: Lex = lex("коньчина", Feminine, Inanimate);
const CURSE: Lex = lex("клѧтва", Feminine, Inanimate);
const ANGER: Lex = lex("гнѣвъ", Masculine, Inanimate);
const FEAR: Lex = lex("страхъ", Masculine, Inanimate);
const DEED: Lex = lex("дѣло", Neuter, Inanimate);
const PATH: Lex = lex("пѫть", Feminine, Inanimate);

pub fn potion_effect_gen(which: usize) -> String {
    match which {
        0 => gen_sg(&TROUBLE),
        1 => gen_sg(&DREAM),
        2 => gen_sg(&POISON),
        3 => gen_sg(&SILA),
        4 => format!("{} {}", gen_sg(&SIGHT), gen_sg(&DARKNESS)),
        5 => gerund_gen("цѣлити"),
        6 => format!("{} {}", gen_sg(&SENSE), gen_pl(&MONSTER)),
        7 => format!("{} {}", gen_sg(&SENSE), gen_sg(&IMAGE)),
        8 => gen_sg(&ELEVATION),
        9 => format!("{} {}", gen_sg(&LIFE), gen_sg(&SILA)),
        10 => gen_sg(&SPEED),
        11 => format!("{} {}", gen_sg(&LIFE), gen_sg(&SILA)),
        12 => gen_sg(&BLINDNESS),
        _ => gen_sg(&ELEVATION),
    }
}

pub fn scroll_effect_gen(which: usize) -> String {
    match which {
        0 => format!("{} {}", gen_sg(&TROUBLE), gen_pl(&MONSTER)),
        1 => gen_sg(&IMAGE),
        2 => format!("{} {}", gen_sg(&SILA), gen_sg(&MONSTER)),
        3 => gen_sg(&DREAM),
        4 => format!("{} {}", gerund_nom("благословити"), gen_sg(&BRONJA)),
        5 => format!("{} {}", gen_sg(&SIGHT), gen_pl(&POTION)),
        6 => format!("{} {}", gen_sg(&SIGHT), gen_pl(&SCROLL)),
        7 => format!("{} {}", gen_sg(&SIGHT), gen_sg(&ORUZJE)),
        8 => format!("{} {}", gen_sg(&SIGHT), gen_sg(&BRONJA)),
        9 => format!(
            "{} {}, {} и {}",
            gen_sg(&SIGHT),
            gen_sg(&RING),
            gen_sg(&WAND),
            gen_sg(&STAFF)
        ),
        10 => format!("{} {}", gen_sg(&FEAR), gen_pl(&MONSTER)),
        11 => format!("{} {}", gen_sg(&SENSE), gen_sg(&FOOD)),
        12 => gen_sg(&PATH),
        13 => format!("{} {}", gerund_nom("благословити"), gen_sg(&ORUZJE)),
        14 => format!("{} {}", gen_sg(&DEED), gen_sg(&MONSTER)),
        15 => gen_sg(&CURSE),
        16 => format!("{} {}", gen_sg(&ANGER), gen_pl(&MONSTER)),
        _ => format!("{} {}", gen_sg(&SHIELD), gen_sg(&BRONJA)),
    }
}

pub fn ring_effect_gen(which: usize) -> String {
    match which {
        0 => gen_sg(&SHIELD),
        1 | 2 => gen_sg(&SILA),
        3 | 4 => gen_sg(&SIGHT),
        5 => gen_sg(&BEAUTY),
        6 => format!("{} {}", gen_sg(&ANGER), gen_pl(&MONSTER)),
        7 => gen_sg(&SKILL),
        8 => format!("{} {}", gen_sg(&SILA), gen_sg(&ATTACK)),
        9 => gen_sg(&LIFE),
        10 => gen_sg(&FOOD),
        11 => gen_sg(&PATH),
        12 => gen_sg(&SILENCE),
        _ => format!("{} {}", gen_sg(&SHIELD), gen_sg(&BRONJA)),
    }
}

pub fn stick_effect_gen(which: usize) -> String {
    match which {
        0 => gen_sg(&LIGHT),
        1 => gen_sg(&DARKNESS),
        2 => gen_sg(&LIGHTNING),
        3 => gen_sg(&FIRE),
        4 => gen_sg(&FROST),
        5 => gen_sg(&IMAGE),
        6 => gen_sg(&WEAPON_LEX[3].head),
        7 => format!("{} {}", gen_sg(&SPEED), gen_sg(&MONSTER)),
        8 => format!("{} {}", gen_sg(&BLINDNESS), gen_sg(&MONSTER)),
        9 => format!("{} {}", gen_sg(&SILA), gen_sg(&LIFE)),
        10 => interrogative("чьто", Case::Genitive).unwrap_or_else(|| "чьто".into()),
        11 => gen_sg(&PATH),
        12 => format!(
            "{} къ {}",
            gen_sg(&PATH),
            pers(
                Person::Second,
                Number::Singular,
                Gender::Masculine,
                Case::Dative,
                PronounStyle::Full
            )
        ), // teleport to (toward you)
        _ => gen_sg(&END),
    }
}

// ---------------------------------------------------------------------------
// speak(): the template-marker interpreter. Message literals carry only
// citation-form lemmas inside ⟨…⟩ markers; every surface form is produced
// here, at runtime, by the Old Church Slavonic engine. Marker grammar:
//   ⟨v1|v2|v3|v3p|vim:INF⟩            finite verb / imperative
//   ⟨lp:INF:m|f|n[:pl]⟩               bare l-participle
//   ⟨pp:INF:m|f|n[:CASE][:pl]⟩        past passive participle (inanimate agr)
//   ⟨n:LEMMA:CASE[:pl]⟩               registry noun, declined
//   ⟨a:LEMMA:NOUN:CASE[:pl]⟩          adjective/determiner agreeing with noun
//   ⟨ты:CASE[:f]⟩ ⟨онъ:CASE[:n]⟩ …   personal pronouns (clitic default,
//                                     :f = full form, :n = after-preposition)
//   ⟨ничьтоже:CASE⟩ ⟨чьто:CASE⟩        OCS closed classes
//   ⟨cav:ADJ⟩                          comparative adverb
// Unknown markers panic loudly in debug (a template bug must not ship).
// ---------------------------------------------------------------------------

fn reg(lemma: &str) -> Option<Lex> {
    static REGISTRY: OnceLock<HashMap<&'static str, Lex>> = OnceLock::new();
    let map = REGISTRY.get_or_init(|| {
        let mut m: HashMap<&'static str, Lex> = HashMap::new();
        let mut put = |l: Lex| {
            m.insert(l.lemma, l);
        };
        for p in MONSTER_LEX
            .iter()
            .chain(WEAPON_LEX.iter())
            .chain(ARMOR_LEX.iter())
            .chain(TRAP_LEX.iter())
        {
            put(p.head);
        }
        for l in STONE_LEX
            .iter()
            .chain(WOOD_LEX.iter())
            .chain(METAL_LEX.iter())
        {
            put(*l);
        }
        for l in [
            POTION,
            SCROLL,
            RING,
            WAND,
            STAFF,
            AMULET,
            FOOD_PORTION,
            FOOD,
            GOLD_COIN,
            MONSTER,
            TRAP,
            SILA,
            BRONJA,
            ORUZJE,
        ] {
            put(l);
        }
        for l in [
            lex("мѣхъ", Masculine, Inanimate),
            lex("мѣсто", Neuter, Inanimate),
            lex("землꙗ", Feminine, Inanimate),
            lex("тѣло", Neuter, Inanimate),
            lex("рамо", Neuter, Inanimate),
            lex("глава", Feminine, Inanimate),
            lex("око", Neuter, Inanimate),
            lex("оухо", Neuter, Inanimate),
            lex("рѫка", Feminine, Inanimate),
            lex("нога", Feminine, Inanimate),
            lex("шиꙗ", Feminine, Inanimate),
            lex("кожа", Feminine, Inanimate),
            lex("свѣтило", Neuter, Inanimate),
            lex("огнь", Feminine, Inanimate),
            lex("чрьта", Feminine, Inanimate),
            lex("тьма", Feminine, Inanimate),
            lex("тьма", Feminine, Inanimate),
            lex("прахъ", Masculine, Inanimate),
            lex("вода", Masculine, Inanimate),
            lex("чоувьство", Masculine, Inanimate),
            lex("чоувьство", Masculine, Inanimate),
            lex("огнь", Neuter, Inanimate),
            lex("радость", Masculine, Inanimate),
            lex("гласъ", Masculine, Inanimate),
            lex("рана", Masculine, Inanimate),
            lex("пѫть", Feminine, Inanimate),
            lex("ходъ", Masculine, Inanimate),
            lex("клѣть", Feminine, Inanimate),
            lex("вода", Feminine, Inanimate),
            lex("пламꙑ", Neuter, Inanimate),
            lex("дꙑмъ", Masculine, Inanimate),
            lex("облакъ", Masculine, Inanimate),
            lex("гласъ", Masculine, Inanimate),
            // The dungeon view is an image, not the parchment item represented
            // by SCROLL. Keeping those concepts separate avoids telling touch
            // players to tap a scroll when the map is meant.
            lex("образъ", Masculine, Inanimate),
            lex("образъ", Masculine, Inanimate),
            lex("писмѧ", Feminine, Inanimate),
            lex("мꙑшь", Feminine, Animate),
            lex("чародѣи", Masculine, Animate),
            lex("знамениѥ", Masculine, Inanimate),
            lex("гладъ", Masculine, Inanimate),
            lex("немощь", Feminine, Inanimate),
            lex("немощь", Masculine, Inanimate),
            lex("пищꙗ", Neuter, Inanimate),
            lex("чоувьство", Masculine, Inanimate),
            lex("бѣда", Feminine, Inanimate),
            lex("сила", Masculine, Inanimate),
            lex("знамениѥ", Masculine, Inanimate),
            lex("двьри", Masculine, Inanimate),
            lex("писмѧ", Masculine, Inanimate),
            lex("коньчина", Masculine, Inanimate),
            lex("мѣсто", Feminine, Inanimate),
            lex("волꙗ", Feminine, Inanimate),
            lex("волꙗ", Feminine, Inanimate),
            lex("заповѣдь", Feminine, Inanimate),
            lex("писмѧ", Masculine, Inanimate),
            lex("знамениѥ", Feminine, Inanimate),
            lex("бѣда", Feminine, Inanimate),
            lex("образъ", Neuter, Inanimate),
            lex("бѣда", Feminine, Inanimate),
            lex("тьма", Feminine, Inanimate),
            lex("слово", Neuter, Inanimate),
            lex("заповѣдь", Neuter, Inanimate),
            lex("волꙗ", Masculine, Inanimate),
            lex("образъ", Feminine, Inanimate),
            lex("чинъ", Masculine, Inanimate),
            lex("дѣло", Feminine, Inanimate),
            lex("коньчина", Masculine, Inanimate),
            lex("съмрьть", Feminine, Inanimate),
            lex("богъ", Masculine, Animate),
            lex("миръ", Masculine, Inanimate),
            lex("пещера", Feminine, Inanimate),
            lex("съмрьть", Feminine, Inanimate),
            lex("вещь", Feminine, Inanimate),
            lex("страна", Feminine, Inanimate),
            lex("пѫть", Masculine, Inanimate),
            lex("гробъ", Masculine, Inanimate),
            lex("дьнь", Masculine, Inanimate),
            lex("миръ", Masculine, Inanimate),
            lex("Климентъ", Masculine, Animate),
            lex("знамениѥ", Neuter, Inanimate),
            lex("слоужьба", Feminine, Inanimate),
            lex("бѣда", Feminine, Inanimate),
            lex("писмѧ", Neuter, Inanimate),
            lex("хвала", Neuter, Inanimate),
            lex("двьри", Feminine, Inanimate),
            lex("стѣна", Feminine, Inanimate),
            lex("побѣда", Feminine, Inanimate),
            lex("имѧ", Neuter, Inanimate),
            lex("доухъ", Masculine, Inanimate),
            lex("миръ", Neuter, Inanimate),
            lex("щитъ", Masculine, Inanimate),
            lex("образъ", Masculine, Inanimate),
            lex("чинъ", Masculine, Inanimate),
            lex("мразъ", Masculine, Inanimate),
            lex("носъ", Masculine, Inanimate),
            lex("сърѧщꙗ", Masculine, Inanimate),
            lex("рана", Masculine, Inanimate),
            lex("чоувьство", Feminine, Inanimate),
            lex("чоувьство", Neuter, Inanimate),
            lex("сънъ", Masculine, Inanimate),
            lex("гладъ", Feminine, Inanimate),
            lex("мꙑшьца", Feminine, Inanimate),
            lex("тѣло", Masculine, Inanimate),
            lex("вода", Feminine, Inanimate),
            lex("поустиньникъ", Masculine, Animate),
            lex("образъ", Feminine, Inanimate),
            lex("дѣло", Neuter, Inanimate),
            lex("риза", Masculine, Inanimate),
            lex("риза", Feminine, Inanimate),
            lex("гладъ", Masculine, Inanimate),
            lex("ꙗдъ", Masculine, Inanimate),
            lex("прахъ", Feminine, Inanimate),
            // Additional screen-text vocabulary used by main.rs and score.rs.
            lex("гласъ", Neuter, Inanimate),
            lex("сила", Feminine, Inanimate),
            lex("пѫть", Masculine, Inanimate),
            lex("пѫть", Masculine, Inanimate),
            lex("число", Neuter, Inanimate),
            lex("чинъ", Neuter, Inanimate),
            lex("камꙑ", Feminine, Inanimate),
            lex("писмѧ", Neuter, Inanimate),
            // pointer help: pinch-to-zoom and drag-to-pan
            lex("прьстъ", Masculine, Inanimate),
            // Verbal-noun nominalizations are declined like other neuters.
            lex("видъ", Neuter, Inanimate),
        ] {
            put(l);
        }
        // Canonical OCS lemmas carry the source noun's own agreement metadata.
        // Several reimagined modern concepts intentionally collapse onto one
        // historical headword, whose gender must remain consistent.
        for l in [
            lex("гладъ", Masculine, Inanimate),
            lex("чоувьство", Neuter, Inanimate),
            lex("рана", Feminine, Inanimate),
            lex("пѫть", Feminine, Inanimate),
            lex("страна", Feminine, Inanimate),
            lex("знамениѥ", Neuter, Inanimate),
            lex("хвала", Feminine, Inanimate),
            lex("число", Neuter, Inanimate),
            lex("бѣсъ", Masculine, Animate),
            lex("образъ", Masculine, Inanimate),
            lex("писмѧ", Neuter, Inanimate),
            lex("мразъ", Masculine, Inanimate),
            lex("дѣло", Neuter, Inanimate),
            lex("огнь", Masculine, Inanimate),
            lex("волꙗ", Feminine, Inanimate),
            lex("ꙗдъ", Masculine, Inanimate),
            lex("пищꙗ", Feminine, Inanimate),
            lex("миръ", Masculine, Inanimate),
            lex("заповѣдь", Feminine, Inanimate),
            lex("коньчина", Feminine, Inanimate),
            lex("кожа", Feminine, Inanimate),
            lex("гласъ", Masculine, Inanimate),
            lex("чрьта", Feminine, Inanimate),
            lex("тьма", Feminine, Inanimate),
            lex("сила", Feminine, Inanimate),
            lex("мꙑшь", Feminine, Animate),
            lex("мꙑшьца", Feminine, Inanimate),
            lex("немощь", Feminine, Inanimate),
            lex("носъ", Masculine, Inanimate),
            lex("облакъ", Masculine, Inanimate),
            lex("слоужьба", Feminine, Inanimate),
            lex("бѣда", Feminine, Inanimate),
            lex("видъ", Masculine, Inanimate),
            lex("риза", Feminine, Inanimate),
            lex("побѣда", Feminine, Inanimate),
            lex("слово", Neuter, Inanimate),
            lex("мѣсто", Neuter, Inanimate),
            lex("вещь", Feminine, Inanimate),
            lex("сѣть", Feminine, Inanimate),
            lex("прьстъ", Masculine, Inanimate),
            lex("рамо", Neuter, Inanimate),
            lex("прахъ", Masculine, Inanimate),
            lex("чинъ", Masculine, Inanimate),
            lex("камꙑ", Masculine, Inanimate),
            lex("щитъ", Masculine, Inanimate),
            lex("шиꙗ", Feminine, Inanimate),
            lex("радость", Feminine, Inanimate),
            lex("боꙗзнь", Feminine, Inanimate),
            lex("часъ", Masculine, Inanimate),
            lex("врѣмѧ", Neuter, Inanimate),
            lex("обавьникъ", Masculine, Animate),
            lex("оуспѣхъ", Masculine, Inanimate),
            lex("кратъ", Masculine, Inanimate),
            lex("благословениѥ", Neuter, Inanimate),
            lex("вода", Feminine, Inanimate),
            lex("доухъ", Masculine, Inanimate),
            lex("тѣло", Neuter, Inanimate),
        ] {
            put(l);
        }
        m
    });
    map.get(lemma).copied()
}

fn parse_case(code: &str) -> Option<Case> {
    Some(match code {
        "nom" => Case::Nominative,
        "acc" => Case::Accusative,
        "gen" => Case::Genitive,
        "loc" => Case::Locative,
        "dat" => Case::Dative,
        "ins" => Case::Instrumental,
        _ => return None,
    })
}

fn parse_gender(code: &str) -> Option<Gender> {
    Some(match code {
        "m" => Masculine,
        "f" => Feminine,
        "n" => Neuter,
        _ => return None,
    })
}

fn render_marker(body: &str) -> Option<String> {
    let parts: Vec<&str> = body.split(':').collect();
    let num = |p: &[&str]| {
        if p.contains(&"pl") {
            Number::Plural
        } else {
            Number::Singular
        }
    };
    let arg = |i: usize| parts.get(i).copied();
    Some(match *parts.first()? {
        "v1" => v1(arg(1)?),
        "v2" => v2(arg(1)?),
        "v3" => v3(arg(1)?),
        "v3p" => v3pl(arg(1)?),
        "vim" => vimp(arg(1)?),
        "cav" => comp_adv(arg(1)?),
        // Adverb of manner or predicative neuter.
        "adv" => adverbial_adjective(arg(1)?)?,
        // active present participle agreeing with a registry noun
        "ap" => {
            let noun = reg(arg(2)?)?;
            let lemma = ocs_verb_lemma(arg(1)?)?;
            let case = parse_case(arg(3)?)?;
            let number = num(&parts[4..]);
            ocs::present_active_participle(lemma)
                .and_then(|participle| participle.short(case, number, noun.gender, noun.animacy))
                .ok()?
                .into_primary_text()
        }
        // Auxiliary-less third-person perfect: the inflected l-participle.
        "vpf3" => lpart(arg(1)?, parse_gender(arg(2)?)?, Number::Singular),
        // The old hint is retained in template syntax for save/source
        // stability, but OCS resolves the source-listed stem itself.
        "v3h" => v3(arg(1)?),
        // declined comparative agreeing with a registry noun
        "cmp" => {
            let lemma = ocs_adjective_lemma(arg(1)?)?;
            ocs::comparative(lemma).ok()?.into_primary_text()
        }
        // OCS has no synthetic superlative paradigm in the source data. The
        // game uses a source-backed positive adjective in this ranking label.
        "sup" => {
            let noun = reg(arg(2)?)?;
            adj_for(arg(1)?, &noun, parse_case(arg(3)?)?, num(&parts[4..]))
        }
        "lp" => lpart(arg(1)?, parse_gender(arg(2)?)?, num(&parts[3..])),
        "pp" => {
            let l = Lex {
                lemma: "",
                gender: parse_gender(arg(2)?)?,
                animacy: Inanimate,
                indecl: false,
            };
            let case = match parts.get(3).filter(|c| **c != "pl") {
                Some(c) => parse_case(c)?,
                None => Case::Nominative,
            };
            ppart(arg(1)?, &l, case, num(&parts[3..]))
        }
        "n" => decl(&reg(arg(1)?)?, parse_case(arg(2)?)?, num(&parts[3..])),
        "a" => {
            let noun = reg(arg(2)?)?;
            let case = parse_case(arg(3)?)?;
            let n = num(&parts[4..]);
            determiner(arg(1)?, &noun, case, n).unwrap_or_else(|| adj_for(parts[1], &noun, case, n))
        }
        "ты" | "азъ" | "онъ" | "она" | "оно" | "мꙑ" | "вꙑ" | "они" => {
            let (person, number, gender) = match parts[0] {
                "азъ" => (Person::First, Number::Singular, Masculine),
                "ты" => (Person::Second, Number::Singular, Masculine),
                "онъ" => (Person::Third, Number::Singular, Masculine),
                "она" => (Person::Third, Number::Singular, Feminine),
                "оно" => (Person::Third, Number::Singular, Neuter),
                "мꙑ" => (Person::First, Number::Plural, Masculine),
                "вꙑ" => (Person::Second, Number::Plural, Masculine),
                _ => (Person::Third, Number::Plural, Masculine),
            };
            let case = parse_case(arg(1)?)?;
            let style = match parts.get(2) {
                Some(&"f") => PronounStyle::Full,
                Some(&"n") => PronounStyle::AfterPreposition,
                Some(_) => return None,
                None => PronounStyle::Clitic,
            };
            pers(person, number, gender, case, style)
        }
        "тъ" | "вьсѣкъ" | "кꙑи" | "вьсь" => {
            let case = parse_case(arg(1)?)?;
            let (gender, animacy) = match parts.get(2).copied() {
                Some("f") => (Feminine, Inanimate),
                Some("n") => (Neuter, Inanimate),
                Some("ma") => (Masculine, Animate),
                _ => (Masculine, Inanimate),
            };
            let n = num(&parts[2..]);
            determiner(
                parts[0],
                &Lex {
                    lemma: "",
                    gender,
                    animacy,
                    indecl: false,
                },
                case,
                n,
            )?
        }
        "ничьтоже" | "чьто" | "къто" | "никътоже" => {
            interrogative(parts[0], parse_case(arg(1)?)?)?
        }
        _ => return None,
    })
}

/// Return direct OCS source text unchanged.
pub fn church_slavonic_surface(text: &str) -> String {
    text.to_owned()
}

/// Render a message template: replaces every ⟨…⟩ marker with the
/// crate-produced surface form. Text outside markers passes through.
///
/// Malformed or unknown markers are passed through VERBATIM in release
/// builds (message text can embed user-typed labels and the fruit name,
/// so the renderer must never panic on player-reachable input); debug
/// builds assert loudly so template bugs are caught by the test suite.
pub fn speak(template: &str) -> String {
    if !template.contains('⟨') {
        return template.to_string();
    }
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('⟨') {
        out.push_str(&rest[..start]);
        let after = &rest[start + '⟨'.len_utf8()..];
        let Some(end) = after.find('⟩') else {
            debug_assert!(false, "speak: unterminated marker in {template:?}");
            out.push('⟨');
            rest = after;
            break;
        };
        let body = &after[..end];
        let (inner, upper) = match body.strip_suffix(":U") {
            Some(stripped) => (stripped, true),
            None => (body, false),
        };
        match render_marker(inner) {
            Some(rendered) if upper => {
                let mut chars = rendered.chars();
                if let Some(first) = chars.next() {
                    out.extend(first.to_uppercase());
                    out.push_str(chars.as_str());
                }
            }
            Some(rendered) => out.push_str(&rendered),
            None => {
                debug_assert!(false, "speak: bad marker ⟨{body}⟩ in {template:?}");
                out.push('⟨');
                out.push_str(body);
                out.push('⟩');
            }
        }
        rest = &after[end + '⟩'.len_utf8()..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declines_core_nouns() {
        // Fantasy roles are mapped onto source-backed medieval creatures.
        let bat = &MONSTER_LEX[1];
        assert_eq!(phrase(bat, Case::Nominative, Number::Singular), "пътица");
        assert_eq!(phrase(bat, Case::Accusative, Number::Singular), "пътицѫ");

        // Source-backed headwords exercise non-obvious dictionary stems.
        assert_eq!(decl(&RING, Case::Nominative, Number::Singular), "прьстꙑ");
        assert_eq!(decl(&RING, Case::Genitive, Number::Singular), "прьстене");
        assert_eq!(decl(&WAND, Case::Genitive, Number::Singular), "жьзла");
        assert_eq!(decl(&SCROLL, Case::Genitive, Number::Singular), "писмене");

        // The adjective and noun come from independent OCS paradigms.
        let ls = &WEAPON_LEX[1];
        assert_eq!(
            phrase(ls, Case::Nominative, Number::Singular),
            "дльгꙑи мечь"
        );
        assert_eq!(
            phrase(&MONSTER_LEX[4], Case::Instrumental, Number::Plural),
            "вранꙑ"
        );
    }

    #[test]
    fn counts_follow_numeral_government() {
        let potion = ph(None, POTION);
        assert_eq!(counted(1, &potion), "зелиѥ");
        assert_eq!(counted(3, &potion), "зелиꙗ");
        assert_eq!(counted(7, &potion), "зелии");
    }

    #[test]
    fn speech_helpers_produce_expected_forms() {
        assert_eq!(v2("напасти"), "нападеши");
        assert_eq!(v3("напасти"), "нападетъ");
        assert_eq!(v3pl("трѧсти"), "трѧсѫтъ");
        assert_eq!(vimp("стоꙗти"), "стои");
        assert_eq!(
            lpart("оубити", Gender::Feminine, Number::Singular),
            "оубила"
        );
        assert_eq!(
            pers(
                Person::Second,
                Number::Singular,
                Gender::Masculine,
                Case::Accusative,
                PronounStyle::Clitic
            ),
            "тѧ"
        );
        assert_eq!(
            pers(
                Person::Third,
                Number::Singular,
                Gender::Masculine,
                Case::Genitive,
                PronounStyle::AfterPreposition
            ),
            "него"
        );
        let torba = lex("мѣхъ", Masculine, Inanimate);
        assert_eq!(
            poss("твои", &torba, Case::Locative, Number::Singular),
            "твоѥмь"
        );
        assert_eq!(comp_adv("бꙑстръ"), "брьзо");
        assert_eq!(
            ppart(
                "оузьрѣти",
                &lex("жьзлъ", Neuter, Inanimate),
                Case::Nominative,
                Number::Singular
            ),
            "оузьрѣно"
        );
    }

    /// Release-only: player-reachable text must never panic the renderer
    /// (debug builds assert instead — run with `cargo test --release`).
    #[cfg(not(debug_assertions))]
    #[test]
    fn speak_passes_malformed_markers_through() {
        assert_eq!(speak("зъвано «⟨» коньчина"), "зъвано «⟨» коньчина");
        assert_eq!(speak("⟨несть:знамениѥ⟩"), "⟨несть:знамениѥ⟩");
        assert_eq!(speak("⟨n:несть:gen⟩"), "⟨n:несть:gen⟩");
    }

    #[test]
    fn speak_renders_markers() {
        assert_eq!(
            speak("⟨v2:оузьрѣти⟩ сѧ ⟨cav:крѣпъкъ⟩"),
            "оузьриши сѧ вельми"
        );
        assert_eq!(
            speak("⟨n:стрѣла:nom⟩ ⟨ты:acc⟩ ⟨lp:оубити:f⟩"),
            "стрѣла тѧ оубила"
        );
        assert_eq!(
            speak("въ ⟨a:твои:мѣхъ:loc⟩ ⟨n:мѣхъ:loc⟩ не ѥстъ ⟨n:мѣсто:gen⟩"),
            "въ твоѥмь мѣсѣ не ѥстъ мѣста"
        );
        assert_eq!(speak("мимо ⟨онъ:gen:n⟩"), "мимо него");
        assert_eq!(speak("⟨ничьтоже:gen⟩"), "ничесоже");
        assert_eq!(speak("то ѥстъ ⟨pp:оузьрѣти:n⟩"), "то ѥстъ оузьрѣно");
        assert_eq!(speak("безъ знамениꙗ"), "безъ знамениꙗ");
    }

    #[test]
    fn core_theme_cells_are_dictionary_backed_and_direct_surface_is_stable() {
        assert_eq!(decl(&MONSTER, Case::Genitive, Number::Singular), "бѣса");
        assert_eq!(decl(&AMULET, Case::Genitive, Number::Singular), "крьста");
        assert_eq!(decl(&ORUZJE, Case::Genitive, Number::Singular), "орѫжиꙗ");
        assert_eq!(decl(&FOOD, Case::Accusative, Number::Singular), "пищѭ");
        assert_eq!(
            decl(&GOLD_COIN, Case::Nominative, Number::Singular),
            "златикъ"
        );
        assert_eq!(
            decl(&GOLD_COIN, Case::Genitive, Number::Singular),
            "златика"
        );
        assert_eq!(
            decl(&GOLD_COIN, Case::Nominative, Number::Plural),
            "златици"
        );
        assert_eq!(
            decl(
                &reg("образъ").expect("registered map"),
                Case::Accusative,
                Number::Singular
            ),
            "образъ"
        );
        assert_eq!(
            decl(
                &lex("знамениѥ", Neuter, Inanimate),
                Case::Genitive,
                Number::Singular,
            ),
            "знамениꙗ"
        );
        assert_eq!(
            church_slavonic_surface("пити зелиѥ q /tmp/save FiraSlav"),
            "пити зелиѥ q /tmp/save FiraSlav"
        );
    }

    #[test]
    fn corrected_ui_vocabulary_is_present_in_the_pinned_dictionary() {
        assert_eq!(
            crate::help::STATUS_SIDEBAR_LABELS,
            ["Мѣсто", "Злато", "Съдравьѥ", "Сила", "Брънѩ", "Искоусъ"]
        );
        assert_eq!(
            crate::help::HUNGER_LABELS,
            ["", "Гладъ", "Слабость", "Немощь"]
        );
        for lemma in [
            "златикъ",
            "пищꙗ",
            "образъ",
            "мѣсто",
            "злато",
            "съдравьѥ",
            "сила",
            "брънѩ",
            "искоусъ",
            "гладъ",
            "слабость",
            "немощь",
            "пѫть",
            "брань",
            "вещь",
            "орѫжиѥ",
            "вѣсть",
            "чинъ",
            "заповѣдь",
            "дѣиство",
        ] {
            let identities = ocs::lookup(lemma, ocs::PartOfSpeech::Noun)
                .unwrap_or_else(|error| panic!("dictionary lookup failed for {lemma}: {error}"));
            assert!(!identities.is_empty(), "dictionary has no noun {lemma}");
        }
        for lemma in ["искати", "ити", "чьсти"] {
            let identities = ocs::lookup(lemma, ocs::PartOfSpeech::Verb)
                .unwrap_or_else(|error| panic!("dictionary lookup failed for {lemma}: {error}"));
            assert!(!identities.is_empty(), "dictionary has no verb {lemma}");
        }
    }

    #[test]
    fn effect_names_are_genitive() {
        assert_eq!(potion_effect_gen(5), "цѣлѥниѥ");
        assert_eq!(scroll_effect_gen(3), "съниꙗ");
        assert_eq!(ring_effect_gen(12), "тишинꙑ");
        assert_eq!(stick_effect_gen(2), "блиска");
    }

    #[test]
    fn all_effect_names_render_nonempty() {
        for i in 0..14 {
            assert!(!potion_effect_gen(i).trim().is_empty(), "potion {i}");
            assert!(!ring_effect_gen(i).trim().is_empty(), "ring {i}");
            assert!(!stick_effect_gen(i).trim().is_empty(), "stick {i}");
        }
        for i in 0..18 {
            assert!(!scroll_effect_gen(i).trim().is_empty(), "scroll {i}");
        }
    }

    #[test]
    fn every_player_template_marker_resolves_to_cyrillic_ocs() {
        let mut violations = Vec::new();
        for relative in ["src/game.rs", "src/help.rs", "src/main.rs", "src/score.rs"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
            let source = std::fs::read_to_string(&path).expect("read message source");
            let mut rest = source.as_str();
            while let Some(start) = rest.find('⟨') {
                let after = &rest[start + '⟨'.len_utf8()..];
                let Some(end) = after.find('⟩') else {
                    break;
                };
                let body = &after[..end];
                if body.contains(['\n', '\'', '"', '…']) {
                    rest = after;
                    continue;
                }
                let inner = body.strip_suffix(":U").unwrap_or(body);
                let Some(rendered) = render_marker(inner) else {
                    violations.push(format!("unresolved marker ⟨{body}⟩ in {}", path.display()));
                    rest = &after[end + '⟩'.len_utf8()..];
                    continue;
                };
                if rendered
                    .chars()
                    .any(|character| character.is_ascii_alphabetic())
                {
                    violations.push(format!(
                        "marker ⟨{body}⟩ rendered {rendered:?} in {}",
                        path.display()
                    ));
                }
                rest = &after[end + '⟩'.len_utf8()..];
            }
        }
        assert!(
            violations.is_empty(),
            "non-OCS template results:\n{}",
            violations.join("\n")
        );
    }

    #[test]
    fn player_facing_sources_contain_no_interslavic_latin_orthography() {
        let inherited_letters = [
            0x00e5, 0x010d, 0x0107, 0x0111, 0x011b, 0x0119, 0x013e, 0x0144, 0x022f, 0x0155, 0x015b,
            0x0161, 0x0165, 0x0173, 0x017a, 0x017e,
        ];
        let unaccented_legacy_words = [
            "Izhod",
            "modry",
            "dobro dosli",
            "jest",
            "mogti",
            "byti",
            "hoteti",
            "kako",
            "nyně",
            "dalje",
            "izsledovati",
            "igrac",
        ];
        for relative in [
            "src/game.rs",
            "src/help.rs",
            "src/main.rs",
            "src/save.rs",
            "src/score.rs",
        ] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
            let source = std::fs::read_to_string(&path).expect("read player-facing source");
            let offenders = source
                .char_indices()
                .filter(|(_, character)| inherited_letters.contains(&(*character as u32)))
                .collect::<Vec<_>>();
            assert!(
                offenders.is_empty(),
                "inherited Latin orthography remains in {}: {offenders:?}",
                path.display()
            );
            for word in unaccented_legacy_words {
                assert!(
                    !source.contains(word),
                    "inherited Latin word {word:?} remains in {}",
                    path.display()
                );
            }
        }
    }
}

#[cfg(test)]
mod corpus {
    //! Renders a representative corpus of every dynamic template family to
    //! `target/lang-corpus.txt` for the OCS dictionary gate. Pure generation
    //! always passes; the source-backed check itself runs outside Cargo.
    use super::*;
    use old_church_slavonic::Case::{
        Accusative as Acc, Genitive as Gen, Instrumental as Ins, Nominative as Nom,
    };
    use old_church_slavonic::Number::{Plural, Singular};

    fn append_pointer_help_corpus(out: &mut String) {
        out.push_str(&speak(crate::help::POINTER_HELP_HEADING));
        out.push_str(".\n");
        for line in crate::help::POINTER_HELP_LINES {
            let line = speak(line).replace("x:", "");
            out.push_str(&line);
            out.push('\n');
        }
        out.push_str(&speak(crate::help::HELP_COMMANDS_HEADING));
        out.push_str(".\n");
    }

    #[test]
    fn pointer_help_templates_are_in_the_language_gate_fragment() {
        let mut out = String::new();
        append_pointer_help_corpus(&mut out);

        assert!(out.contains(&speak(crate::help::POINTER_HELP_HEADING)));
        for line in crate::help::POINTER_HELP_LINES {
            assert!(out.contains(&speak(line).replace("x:", "")));
        }
        assert!(!out.contains(['⟨', '⟩']));
    }

    #[test]
    fn write_gate_corpus() {
        let mut out = String::new();
        for p in MONSTER_LEX.iter() {
            for case in [Nom, Acc, Gen, Ins] {
                out.push_str(&phrase(p, case, Singular));
                out.push(' ');
            }
            out.push('\n');
        }
        for p in WEAPON_LEX
            .iter()
            .chain(ARMOR_LEX.iter())
            .chain(TRAP_LEX.iter())
        {
            for case in [Nom, Acc, Gen] {
                out.push_str(&phrase(p, case, Singular));
                out.push(' ');
            }
            for n in [1u32, 3, 7] {
                out.push_str(&format!("{n} {} ", counted(n, p)));
            }
            out.push_str(".\n");
        }
        for i in 0..14 {
            out.push_str(&format!(
                "зелиѥ {}.\nпрьстꙑ {}.\nжьзлъ {}.\n",
                potion_effect_gen(i),
                ring_effect_gen(i),
                stick_effect_gen(i)
            ));
        }
        for i in 0..18 {
            out.push_str(&format!("писмѧ {}.\n", scroll_effect_gen(i)));
        }
        for c in COLOR_ADJ {
            let fire = lex("огнь", Gender::Masculine, Animacy::Inanimate);
            out.push_str(&format!(
                "{} зелиѥ, {} свѣтило, {} {}.\n",
                adj_for(c, &POTION, Nom, Singular),
                color_adv(c),
                adj_for(c, &fire, Nom, Plural),
                decl(&fire, Nom, Plural),
            ));
        }
        for l in STONE_LEX
            .iter()
            .chain(WOOD_LEX.iter())
            .chain(METAL_LEX.iter())
        {
            out.push_str(&format!("прьстꙑ {}. ", material_of(l)));
        }
        out.push('\n');
        // The `?` help screen: every entry template, rendered like the game
        // does, minus key labels and the non-language placeholders.
        append_pointer_help_corpus(&mut out);
        for entry in crate::help::HELP_ENTRIES {
            let mut line = speak(entry.description);
            for skip in ["<пѫть>", "<dir>", "<SHIFT>", "<CTRL>", "^["] {
                line = line.replace(skip, " ");
            }
            let line = line.replace(['\t', ':'], " ");
            let line = line.trim();
            if !line.is_empty() {
                out.push_str(line);
                out.push_str(".\n");
            }
            if let Some(label) = entry.action_label {
                out.push_str(&speak(label));
                out.push_str(".\n");
            }
        }
        for category in crate::help::CommandCategory::ALL {
            out.push_str(&speak(category.label()));
            out.push_str(".\n");
        }
        out.push_str(&speak(crate::help::COMMANDS_LABEL));
        out.push_str(".\n");
        out.push_str(&speak(crate::help::ACTIONS_LABEL));
        out.push_str(".\n");
        // Landscape status sidebar: the spelled-out labels and the hunger
        // states, so the gate verifies the words the sidebar actually prints.
        for label in crate::help::STATUS_SIDEBAR_LABELS {
            out.push_str(label);
            out.push_str(".\n");
        }
        for label in crate::help::HUNGER_LABELS {
            if !label.is_empty() {
                out.push_str(label);
                out.push_str(".\n");
            }
        }
        let out = church_slavonic_surface(&out);
        std::fs::create_dir_all(concat!(env!("CARGO_MANIFEST_DIR"), "/target")).ok();
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/target/lang-corpus.txt"),
            out,
        )
        .expect("write corpus");
    }
}
