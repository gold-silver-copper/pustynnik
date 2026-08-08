//! Old Church Slavonic game lexicon and conservative inflection helpers.
//!
//! The inherited template grammar still uses stable Latin lookup keys so the
//! Rogue simulation and saves remain compact. Curated vocabulary carries an
//! OCS citation form and is inflected by `old-church-slavonic`; unattested
//! fantasy names use the small, explicit fallback below. Remaining inherited
//! prose is projected into historical Cyrillic only at the presentation edge.

use interslavic::{
    Animacy, Case, Gender, Number, Person, PronounStyle, Tense, adj, comparative, l_participle,
    noun_with, passive_participle, personal_pronoun, pronoun, superlative as isv_superlative, verb,
    verb_forms,
};
use old_church_slavonic as ocs;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::OnceLock;

/// A declinable noun: dictionary lemma plus the metadata `noun_with` needs.
/// `indecl` marks loanwords that never change form (emu, zombi).
#[derive(Clone, Copy)]
pub struct Lex {
    /// Stable key used by inherited message templates.
    pub lemma: &'static str,
    /// Curated OCS citation form, when this is replacement vocabulary.
    pub ocs: Option<&'static str>,
    pub gender: Gender,
    pub animacy: Animacy,
    pub indecl: bool,
}

/// A noun phrase: optional agreeing adjective + head noun ("dȯlgy meč",
/// "gremųća zmija"). The adjective is stored as its Nom-sg-masc lemma.
#[derive(Clone, Copy)]
pub struct Phrase {
    pub adj: Option<&'static str>,
    pub head: Lex,
}

pub const fn lex(lemma: &'static str, gender: Gender, animacy: Animacy) -> Lex {
    Lex {
        lemma,
        ocs: None,
        gender,
        animacy,
        indecl: false,
    }
}
pub const fn lex_indecl(lemma: &'static str, gender: Gender, animacy: Animacy) -> Lex {
    Lex {
        lemma,
        ocs: None,
        gender,
        animacy,
        indecl: true,
    }
}
pub const fn ocs_lex(
    key: &'static str,
    citation: &'static str,
    gender: Gender,
    animacy: Animacy,
) -> Lex {
    Lex {
        lemma: key,
        ocs: Some(citation),
        gender,
        animacy,
        indecl: false,
    }
}
pub const fn ph(adj: Option<&'static str>, head: Lex) -> Phrase {
    Phrase { adj, head }
}

use Animacy::{Animate, Inanimate};
use Gender::{Feminine, Masculine, Neuter};

/// Some crate results pack byform alternatives into one slash-separated
/// string ("oči / očesa"); the game always uses the first variant.
fn first_variant(s: String) -> String {
    match s.split_once(" / ") {
        Some((first, _)) => first.trim().to_string(),
        None => s,
    }
}

fn ocs_case(case: Case) -> ocs::Case {
    match case {
        Case::Nom => ocs::Case::Nominative,
        Case::Acc => ocs::Case::Accusative,
        Case::Gen => ocs::Case::Genitive,
        Case::Loc => ocs::Case::Locative,
        Case::Dat => ocs::Case::Dative,
        Case::Ins => ocs::Case::Instrumental,
    }
}

fn ocs_number(number: Number) -> ocs::Number {
    match number {
        Number::Singular => ocs::Number::Singular,
        Number::Plural => ocs::Number::Plural,
    }
}

fn ocs_gender(gender: Gender) -> ocs::Gender {
    match gender {
        Gender::Masculine => ocs::Gender::Masculine,
        Gender::Feminine => ocs::Gender::Feminine,
        Gender::Neuter => ocs::Gender::Neuter,
    }
}

fn ocs_animacy(animacy: Animacy) -> ocs::Animacy {
    match animacy {
        Animacy::Animate => ocs::Animacy::Animate,
        Animacy::Inanimate => ocs::Animacy::Inanimate,
    }
}

fn ocs_person(person: Person) -> ocs::Person {
    match person {
        Person::First => ocs::Person::First,
        Person::Second => ocs::Person::Second,
        Person::Third => ocs::Person::Third,
    }
}

fn ocs_verb_lemma(key: &str) -> Option<&'static str> {
    Some(match key {
        "brati" => "брати",
        "byti" => "бꙑти",
        "běgti" => "бѣжати",
        "hotěti" => "хотѣти",
        "idti" => "ити",
        "imati" => "имѣти",
        "mogti" => "могти",
        "nositi" => "носити",
        "pisati" | "napisati" => "писати",
        "prositi" => "просити",
        "raniti" => "ранити",
        "slyšati" => "слꙑшати",
        "stajati" | "ostati" => "стоꙗти",
        "ubiti" | "ubivati" => "оубити",
        "umrěti" => "оумрѣти",
        "viděti" => "видѣти",
        "vråtiti" => "вратити",
        "znati" => "знати",
        "čuti" => "чюти",
        _ => return None,
    })
}

fn ocs_present(key: &str, person: Person, number: Number) -> Option<String> {
    let lemma = ocs_verb_lemma(key)?;
    ocs::verb(lemma, ocs_person(person), ocs_number(number))
        .ok()
        .map(|forms| forms.primary_text().to_owned())
}

fn trim_suffix<'a>(word: &'a str, suffix: &str) -> Option<&'a str> {
    word.strip_suffix(suffix)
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
            (Number::Singular, Case::Nom) => "ъ",
            (Number::Singular, Case::Acc) if l.animacy == Animate => "а",
            (Number::Singular, Case::Acc) => "ъ",
            (Number::Singular, Case::Gen) => "а",
            (Number::Singular, Case::Dat) => "у",
            (Number::Singular, Case::Ins) => "омь",
            (Number::Singular, Case::Loc) => "ѣ",
            (Number::Plural, Case::Nom) => "и",
            (Number::Plural, Case::Acc) if l.animacy == Animate => "ъ",
            (Number::Plural, Case::Acc) => "и",
            (Number::Plural, Case::Gen) => "ъ",
            (Number::Plural, Case::Dat) => "омъ",
            (Number::Plural, Case::Ins) => "ꙑ",
            (Number::Plural, Case::Loc) => "ѣхъ",
        };
        return format!("{stem}{ending}");
    }
    if let Some(stem) = trim_suffix(citation, "а") {
        let ending = match (number, case) {
            (Number::Singular, Case::Nom) => "а",
            (Number::Singular, Case::Acc) => "ѫ",
            (Number::Singular, Case::Gen) => "ꙑ",
            (Number::Singular, Case::Dat | Case::Loc) => "ѣ",
            (Number::Singular, Case::Ins) => "оѭ",
            (Number::Plural, Case::Nom | Case::Acc) => "ꙑ",
            (Number::Plural, Case::Gen) => "ъ",
            (Number::Plural, Case::Dat) => "амъ",
            (Number::Plural, Case::Ins) => "ами",
            (Number::Plural, Case::Loc) => "ахъ",
        };
        return format!("{stem}{ending}");
    }
    if let Some(stem) = trim_suffix(citation, "о") {
        let ending = match (number, case) {
            (Number::Singular, Case::Nom | Case::Acc) => "о",
            (Number::Singular, Case::Gen) => "а",
            (Number::Singular, Case::Dat) => "у",
            (Number::Singular, Case::Ins) => "омь",
            (Number::Singular, Case::Loc) => "ѣ",
            (Number::Plural, Case::Nom | Case::Acc) => "а",
            (Number::Plural, Case::Gen) => "ъ",
            (Number::Plural, Case::Dat) => "омъ",
            (Number::Plural, Case::Ins) => "ꙑ",
            (Number::Plural, Case::Loc) => "ѣхъ",
        };
        return format!("{stem}{ending}");
    }
    if let Some(stem) = trim_suffix(citation, "ѥ") {
        let ending = match (number, case) {
            (Number::Singular, Case::Nom | Case::Acc) => "ѥ",
            (Number::Singular, Case::Gen) => "ꙗ",
            (Number::Singular, Case::Dat) => "ю",
            (Number::Singular, Case::Ins) => "емь",
            (Number::Singular, Case::Loc) => "и",
            (Number::Plural, Case::Nom | Case::Acc) => "ꙗ",
            (Number::Plural, Case::Gen) => "ь",
            (Number::Plural, Case::Dat) => "емъ",
            (Number::Plural, Case::Ins) => "и",
            (Number::Plural, Case::Loc) => "ихъ",
        };
        return format!("{stem}{ending}");
    }
    citation.to_owned()
}

/// Decline a lexicon noun. Attested cells come from the OCS engine; legacy
/// entries retain the upstream Interslavic engine until individually curated.
pub fn decl(l: &Lex, case: Case, number: Number) -> String {
    if l.indecl {
        return l.ocs.unwrap_or(l.lemma).to_string();
    }
    if let Some(citation) = l.ocs {
        return ocs::noun(citation, ocs_case(case), ocs_number(number))
            .map(|forms| forms.primary_text().to_owned())
            .unwrap_or_else(|_| fallback_ocs_noun(l, citation, case, number));
    }
    first_variant(noun_with(l.lemma, case, number, l.gender, l.animacy))
}

fn ocs_adjective_lemma(key: &str) -> Option<&'static str> {
    Some(match key {
        "běly" => "бѣлъ",
        "črny" => "чрънъ",
        "črveny" => "чръвенъ",
        "modry" => "модръ",
        "sinji" => "синь",
        "zeleny" => "зеленъ",
        "žȯlty" => "жлътъ",
        "zlåty" => "златъ",
        "srěbrny" => "сребрьнъ",
        "jasny" => "ꙗснъ",
        "temny" => "тьмьнъ",
        "světly" => "свѣтьлъ",
        "leděny" => "студенъ",
        "dȯlgy" | "veliky" => "великъ",
        "kråtky" | "maly" => "малъ",
        "dvorųčny" => "дъвоерѫчьнъ",
        "kožany" => "кожанъ",
        "koljčny" => "кольчьнъ",
        "okovany" => "окованъ",
        "luskovy" => "чешоуинъ",
        "šinovy" | "pasovy" => "желѣзьнъ",
        "strělny" => "стрѣльнъ",
        "sȯnny" => "съпательнъ",
        "medvěďji" => "медвѣжь",
        "jadny" => "ꙗдовитъ",
        "rđavy" => "ръжавъ",
        "tajemny" => "таинъ",
        "gremųći" => "шипѧштъ",
        "čarovny" => "чародѣинъ",
        "bezopasny" => "безбѣдьнъ",
        "zly" => "зълъ",
        "slaby" => "слабъ",
        "siľny" => "сильнъ",
        "novy" => "новъ",
        "pravy" => "правъ",
        "lěvy" => "лѣвъ",
        "tvŕdy" => "твръдъ",
        "pråzdny" => "праздьнъ",
        "pȯlny" => "плънъ",
        _ => return None,
    })
}

fn fallback_ocs_adjective(citation: &str, l: &Lex, case: Case, number: Number) -> String {
    let Some(stem) = citation.strip_suffix('ъ') else {
        return citation.to_owned();
    };
    if number != Number::Singular {
        return match case {
            Case::Nom => format!("{stem}ии"),
            Case::Acc if l.animacy == Animate => format!("{stem}ꙑихъ"),
            Case::Acc => format!("{stem}ии"),
            Case::Gen | Case::Loc => format!("{stem}ꙑихъ"),
            Case::Dat => format!("{stem}ꙑимъ"),
            Case::Ins => format!("{stem}ꙑими"),
        };
    }
    match (l.gender, case) {
        (Masculine, Case::Nom) => format!("{stem}ꙑи"),
        (Masculine, Case::Acc) if l.animacy == Animate => format!("{stem}аго"),
        (Masculine, Case::Acc) => format!("{stem}ꙑи"),
        (Masculine, Case::Gen) => format!("{stem}аго"),
        (Masculine, Case::Dat) => format!("{stem}ому"),
        (Masculine, Case::Ins) => format!("{stem}ꙑимь"),
        (Masculine, Case::Loc) => format!("{stem}ѣмь"),
        (Feminine, Case::Nom) => format!("{stem}аꙗ"),
        (Feminine, Case::Acc) => format!("{stem}ѫѭ"),
        (Feminine, Case::Gen) => format!("{stem}ꙑѩ"),
        (Feminine, Case::Dat | Case::Loc) => format!("{stem}ѣи"),
        (Feminine, Case::Ins) => format!("{stem}оѭ"),
        (Neuter, Case::Nom | Case::Acc) => format!("{stem}оѥ"),
        (Neuter, Case::Gen) => format!("{stem}аго"),
        (Neuter, Case::Dat) => format!("{stem}ому"),
        (Neuter, Case::Ins) => format!("{stem}ꙑимь"),
        (Neuter, Case::Loc) => format!("{stem}ѣмь"),
    }
}

/// Decline an adjective to agree with a lexicon noun.
pub fn adj_for(a: &str, l: &Lex, case: Case, number: Number) -> String {
    if let Some(citation) = ocs_adjective_lemma(a) {
        return ocs::adjective(
            citation,
            ocs_case(case),
            ocs_number(number),
            ocs_gender(l.gender),
            ocs_animacy(l.animacy),
        )
        .map(|forms| forms.primary_text().to_owned())
        .unwrap_or_else(|_| fallback_ocs_adjective(citation, l, case, number));
    }
    first_variant(adj(a, case, number, l.gender, l.animacy))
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

/// Numeral government for a counted phrase in a syntactic slot. The crate
/// owns the government rules end to end (interslavic 0.13.0): the noun
/// form AND the agreement decision both come from `quantified_parts`, so
/// adjectives can never desynchronize from nouns.
pub fn counted_in(n: u64, p: &Phrase, case: Case) -> String {
    if p.head.ocs.is_some() {
        let (governed_case, governed_number) = if n % 10 == 1 && n % 100 != 11 {
            (case, Number::Singular)
        } else if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) {
            (Case::Gen, Number::Singular)
        } else {
            (Case::Gen, Number::Plural)
        };
        return phrase(p, governed_case, governed_number);
    }
    if p.head.indecl {
        return p.head.lemma.to_string();
    }
    let parts = interslavic::quantified_parts(n, p.head.lemma, case, p.head.gender, p.head.animacy);
    let noun = first_variant(parts.noun);
    match p.adj {
        Some(a) => format!("{} {}", adj_for(a, &p.head, parts.case, parts.number), noun),
        None => noun,
    }
}

/// Legacy nominative counting (kept for the corpus and existing callers).
pub fn counted(n: u32, p: &Phrase) -> String {
    counted_in(n as u64, p, Case::Nom)
}

/// Genitive singular of a verb's gerund ("lěčiti" → "lěčenja") — the
/// standard "X of <doing>" effect-name pattern. Gerunds are neuter.
/// Gerund nominative/accusative (used after "za" — for neuter nouns the
/// accusative equals this form, which is an official paradigm cell).
pub fn gerund_nom(infinitive: &str) -> String {
    first_variant(verb_forms(infinitive).gerund)
}

pub fn gerund_gen(infinitive: &str) -> String {
    let g = first_variant(verb_forms(infinitive).gerund);
    first_variant(noun_with(
        &g,
        Case::Gen,
        Number::Singular,
        Neuter,
        Inanimate,
    ))
}

fn gen_sg(l: &Lex) -> String {
    decl(l, Case::Gen, Number::Singular)
}
fn gen_pl(l: &Lex) -> String {
    decl(l, Case::Gen, Number::Plural)
}

// ---------------------------------------------------------------------------
// Speech helpers: the only source of inflected word forms in game text.
// Every form is produced by the `interslavic` crate at call time and
// memoized process-wide (message rendering never recomputes hot cells).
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

/// 2nd-person-singular present ("udarjaješ") — the narration voice.
pub fn v2(inf: &str) -> String {
    memo(1, inf, 0, || {
        if let Some(form) = ocs_present(inf, Person::Second, Number::Singular) {
            return form;
        }
        first_variant(verb(
            inf,
            Person::Second,
            Number::Singular,
            Gender::Masculine,
            Tense::Present,
        ))
    })
}

/// 3rd-person-singular present ("udarjaje").
pub fn v3(inf: &str) -> String {
    memo(1, inf, 1, || {
        if let Some(form) = ocs_present(inf, Person::Third, Number::Singular) {
            return form;
        }
        first_variant(verb(
            inf,
            Person::Third,
            Number::Singular,
            Gender::Masculine,
            Tense::Present,
        ))
    })
}

/// 3rd-person-plural present ("udarjajųt").
pub fn v3pl(inf: &str) -> String {
    memo(1, inf, 2, || {
        if let Some(form) = ocs_present(inf, Person::Third, Number::Plural) {
            return form;
        }
        first_variant(verb(
            inf,
            Person::Third,
            Number::Plural,
            Gender::Masculine,
            Tense::Present,
        ))
    })
}

/// 1st-person-singular present (wizard-mode voice).
pub fn v1(inf: &str) -> String {
    memo(1, inf, 3, || {
        if let Some(form) = ocs_present(inf, Person::First, Number::Singular) {
            return form;
        }
        first_variant(verb(
            inf,
            Person::First,
            Number::Singular,
            Gender::Masculine,
            Tense::Present,
        ))
    })
}

/// Imperative 2sg ("počivaj") — surface-ready since interslavic 0.11.0.
pub fn vimp(inf: &str) -> String {
    memo(1, inf, 4, || {
        if let Some(lemma) = ocs_verb_lemma(inf)
            && let Ok(forms) = ocs::imperative(lemma, ocs::Person::Second, ocs::Number::Singular)
        {
            return forms.primary_text().to_owned();
        }
        first_variant(
            verb_forms(inf)
                .imperative
                .first()
                .cloned()
                .unwrap_or_else(|| inf.to_string()),
        )
    })
}

/// Bare l-participle for fixed-gender past subjects ("strěla tę ubila").
pub fn lpart(inf: &str, gender: Gender, number: Number) -> String {
    let cell = 10 + gender as u8 * 2 + number as u8;
    memo(2, inf, cell, || {
        if let Some(lemma) = ocs_verb_lemma(inf)
            && let Ok(forms) = ocs::l_participle(lemma, ocs_gender(gender), ocs_number(number))
        {
            return forms.primary_text().to_owned();
        }
        first_variant(l_participle(inf, gender, number))
    })
}

/// Past passive participle agreeing with a lexicon noun ("osvětljena").
pub fn ppart(inf: &str, l: &Lex, case: Case, number: Number) -> String {
    let cell = 40 + case as u8 * 12 + number as u8 * 6 + l.gender as u8 * 2 + l.animacy as u8;
    memo(3, inf, cell, || {
        first_variant(
            passive_participle(inf, case, number, l.gender, l.animacy)
                .unwrap_or_else(|| inf.to_string()),
        )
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
    personal_pronoun(person, number, gender, case, style)
        .expect("template requests an unattested personal-pronoun cell")
}

/// Possessive / pronominal determiner agreeing with a lexicon noun
/// ("tvojej torbě": poss("tvoj", &TORBA, Loc, Sg)).
pub fn poss(lemma: &str, l: &Lex, case: Case, number: Number) -> String {
    let cell = 40 + case as u8 * 12 + number as u8 * 6 + l.gender as u8 * 2 + l.animacy as u8;
    memo(4, lemma, cell, || {
        pronoun(lemma, case, number, l.gender, l.animacy)
            .map(first_variant)
            .expect("template requests an undeclinable pronominal determiner")
    })
}

/// Comparative adverb ("bystrěje").
pub fn comp_adv(a: &str) -> String {
    memo(5, a, 0, || {
        comparative(a)
            .map(|(_, adv)| adv)
            .expect("template requests a comparative of a non-gradable adjective")
    })
}

// ---------------------------------------------------------------------------
// Item-class head nouns
// ---------------------------------------------------------------------------

pub const POTION: Lex = ocs_lex("napitȯk", "зелиѥ", Neuter, Inanimate);
pub const SCROLL: Lex = ocs_lex("svitȯk", "хартиꙗ", Feminine, Inanimate);
pub const RING: Lex = ocs_lex("pŕstenj", "пръстень", Masculine, Inanimate);
pub const WAND: Lex = ocs_lex("žezlo", "жезлъ", Masculine, Inanimate);
pub const STAFF: Lex = ocs_lex("posoh", "посохъ", Masculine, Inanimate);
pub const AMULET: Lex = ocs_lex("amulet", "крьстъ", Masculine, Inanimate);
pub const FOOD_PORTION: Lex = ocs_lex("porcija", "просфора", Feminine, Inanimate);
pub const FOOD_OF: Lex = ocs_lex("jeda", "трапеза", Feminine, Inanimate);
pub const GOLD_COIN: Lex = ocs_lex("zlåtnik", "златица", Feminine, Inanimate);
pub const MONSTER: Lex = ocs_lex("čudovišče", "бѣсъ", Masculine, Animate);
pub const TRAP: Lex = ocs_lex("pasť", "сѣть", Feminine, Inanimate);
pub const DEFAULT_FRUIT: &str = "смокъва";

// ---------------------------------------------------------------------------
// Monsters — indexed like monster::MONSTERS (A..Z). Glyphs stay A–Z.
// ---------------------------------------------------------------------------

pub const MONSTER_LEX: [Phrase; 26] = [
    ph(None, ocs_lex("akvator", "водьникъ", Masculine, Animate)),
    ph(None, ocs_lex("netopyŕ", "нетопꙑрь", Masculine, Animate)),
    ph(None, ocs_lex("kitovras", "китоврасъ", Masculine, Animate)),
    ph(None, ocs_lex("drakon", "змии", Masculine, Animate)),
    ph(None, ocs_lex("emu", "вранъ", Masculine, Animate)),
    ph(None, ocs_lex("muholovka", "мандрагора", Feminine, Animate)),
    ph(None, ocs_lex("inog", "грифъ", Masculine, Animate)),
    ph(None, ocs_lex("goblin", "бѣсъ", Masculine, Animate)),
    ph(
        Some("leděny"),
        ocs_lex("čudovišče", "бѣсъ", Masculine, Animate),
    ),
    ph(None, ocs_lex("žabervok", "левиатанъ", Masculine, Animate)),
    ph(None, ocs_lex("sokol", "соколъ", Masculine, Animate)),
    ph(None, ocs_lex("leprekon", "лихоимьць", Masculine, Animate)),
    ph(None, ocs_lex("meduza", "горгона", Feminine, Animate)),
    ph(None, ocs_lex("nimfa", "вила", Feminine, Animate)),
    ph(None, ocs_lex("ork", "обринъ", Masculine, Animate)),
    ph(None, ocs_lex("fantom", "привидѣниѥ", Neuter, Animate)),
    ph(None, ocs_lex("kvaga", "вълкодлакъ", Masculine, Animate)),
    ph(
        Some("gremųći"),
        ocs_lex("zmija", "аспидъ", Masculine, Animate),
    ),
    ph(None, ocs_lex("zmija", "змии", Masculine, Animate)),
    ph(None, ocs_lex("trolj", "исполинъ", Masculine, Animate)),
    ph(
        Some("črny"),
        ocs_lex("jednorog", "инорогъ", Masculine, Animate),
    ),
    ph(None, ocs_lex("vampir", "ѹпирь", Masculine, Animate)),
    ph(None, ocs_lex("prizrak", "навь", Feminine, Animate)),
    ph(None, ocs_lex("kserok", "оборотьникъ", Masculine, Animate)),
    ph(None, ocs_lex("jetij", "лѣшь", Masculine, Animate)),
    ph(None, ocs_lex("zombi", "мрьтвьць", Masculine, Animate)),
];

// ---------------------------------------------------------------------------
// Weapons / armor — indexed like item::WEAPON_NAMES / ARMOR_NAMES.
// ---------------------------------------------------------------------------

pub const WEAPON_LEX: [Phrase; 9] = [
    ph(None, ocs_lex("bulava", "палица", Feminine, Inanimate)),
    ph(Some("dȯlgy"), ocs_lex("meč", "мечь", Masculine, Inanimate)),
    ph(Some("kråtky"), ocs_lex("lųk", "лѫкъ", Masculine, Inanimate)),
    ph(None, ocs_lex("strěla", "стрѣла", Feminine, Inanimate)),
    ph(None, ocs_lex("kinžal", "ножь", Masculine, Inanimate)),
    ph(
        Some("dvorųčny"),
        ocs_lex("meč", "мечь", Masculine, Inanimate),
    ),
    ph(None, ocs_lex("drotik", "сѫлица", Feminine, Inanimate)),
    ph(None, ocs_lex("šuriken", "камень", Masculine, Inanimate)),
    ph(None, ocs_lex("kopje", "копиѥ", Neuter, Inanimate)),
];

pub const ARMOR_LEX: [Phrase; 8] = [
    ph(
        Some("kožany"),
        ocs_lex("brȯnja", "брънꙗ", Feminine, Inanimate),
    ),
    ph(
        Some("koljčny"),
        ocs_lex("brȯnja", "брънꙗ", Feminine, Inanimate),
    ),
    ph(
        Some("okovany"),
        ocs_lex("brȯnja", "брънꙗ", Feminine, Inanimate),
    ),
    ph(
        Some("luskovy"),
        ocs_lex("brȯnja", "брънꙗ", Feminine, Inanimate),
    ),
    ph(None, ocs_lex("koljčuga", "кольчоуга", Feminine, Inanimate)),
    ph(
        Some("šinovy"),
        ocs_lex("brȯnja", "брънꙗ", Feminine, Inanimate),
    ),
    ph(
        Some("pasovy"),
        ocs_lex("brȯnja", "брънꙗ", Feminine, Inanimate),
    ),
    ph(None, ocs_lex("pancyŕ", "панцирь", Masculine, Inanimate)),
];

// ---------------------------------------------------------------------------
// Traps — indexed like game::TRAP_NAMES (no articles; nominative base).
// ---------------------------------------------------------------------------

pub const TRAP_LEX: [Phrase; 8] = [
    ph(None, ocs_lex("laz", "пропасть", Feminine, Inanimate)),
    ph(
        Some("strělny"),
        ocs_lex("pasť", "сѣть", Feminine, Inanimate),
    ),
    ph(Some("sȯnny"), ocs_lex("pasť", "сѣть", Feminine, Inanimate)),
    ph(
        Some("medvěďji"),
        ocs_lex("pasť", "сѣть", Feminine, Inanimate),
    ),
    ph(None, ocs_lex("teleportny", "врътьпъ", Masculine, Inanimate)),
    ph(Some("jadny"), ocs_lex("pasť", "сѣть", Feminine, Inanimate)),
    ph(Some("rđavy"), ocs_lex("pasť", "сѣть", Feminine, Inanimate)),
    ph(
        Some("tajemny"),
        ocs_lex("pasť", "сѣть", Feminine, Inanimate),
    ),
];

// ---------------------------------------------------------------------------
// Appearance vocabularies. Colors are adjective lemmas (agree with the item
// noun); stones/woods/metals are nouns used as "iz <Gen>" material phrases.
// ---------------------------------------------------------------------------

pub const COLOR_ADJ: [&str; 27] = [
    "běly",
    "črny",
    "črveny",
    "modry",
    "sinji",
    "zeleny",
    "žȯlty",
    "oranževy",
    "koričnevy",
    "sěry",
    "rozovy",
    "fioletovy",
    "zlåty",
    "srěbrny",
    "medovy",
    "jasny",
    "turkysovy",
    "višnjevy",
    "bagrovy",
    "akvamarinovy",
    "smaragdovy",
    "rubinovy",
    "lazurny",
    "mlěčny",
    "pepelny",
    "temny",
    "světly",
];

pub const STONE_LEX: [Lex; 26] = [
    ocs_lex("agat", "агатъ", Masculine, Inanimate),
    ocs_lex("ametist", "аметистъ", Masculine, Inanimate),
    ocs_lex("almaz", "анѳраксъ", Masculine, Inanimate),
    ocs_lex("smaragd", "смарагдъ", Masculine, Inanimate),
    ocs_lex("granit", "гранитъ", Masculine, Inanimate),
    ocs_lex("kremenj", "кристаллъ", Masculine, Inanimate),
    ocs_lex("koral", "коралъ", Masculine, Inanimate),
    ocs_lex("kvarc", "бисеръ", Masculine, Inanimate),
    ocs_lex("malahit", "малахитъ", Masculine, Inanimate),
    ocs_lex("oniks", "онихъ", Masculine, Inanimate),
    ocs_lex("opal", "опалъ", Masculine, Inanimate),
    ocs_lex("perla", "маргаритъ", Masculine, Inanimate),
    ocs_lex("rubin", "роубинъ", Masculine, Inanimate),
    ocs_lex("safir", "сапфиръ", Masculine, Inanimate),
    ocs_lex("topaz", "топазъ", Masculine, Inanimate),
    ocs_lex("cirkon", "иакинѳъ", Masculine, Inanimate),
    ocs_lex("obsidian", "обсидианъ", Masculine, Inanimate),
    ocs_lex("beril", "вириллъ", Masculine, Inanimate),
    ocs_lex("jaspis", "иасписъ", Masculine, Inanimate),
    ocs_lex("jantaŕ", "ѥлектръ", Masculine, Inanimate),
    ocs_lex("kriptonit", "хрисолиѳъ", Masculine, Inanimate),
    ocs_lex("turmalin", "сардии", Masculine, Inanimate),
    ocs_lex("granat", "сардионихъ", Masculine, Inanimate),
    ocs_lex("akvamarin", "аквамаринъ", Masculine, Inanimate),
    ocs_lex("lazurit", "лазоурь", Masculine, Inanimate),
    ocs_lex("nefrit", "нефритъ", Masculine, Inanimate),
];

pub const WOOD_LEX: [Lex; 33] = [
    ocs_lex("brěza", "береза", Feminine, Inanimate),
    ocs_lex("dųb", "дѫбъ", Masculine, Inanimate),
    ocs_lex("lipa", "липа", Feminine, Inanimate),
    ocs_lex("buk", "боукъ", Masculine, Inanimate),
    ocs_lex("vŕba", "връба", Feminine, Inanimate),
    ocs_lex("jela", "ѥль", Feminine, Inanimate),
    ocs_lex("oljha", "ольха", Feminine, Inanimate),
    ocs_lex("jalovec", "арчевина", Feminine, Inanimate),
    ocs_lex("osika", "осина", Feminine, Inanimate),
    ocs_lex("grab", "грабъ", Masculine, Inanimate),
    ocs_lex("lěska", "лѣщина", Feminine, Inanimate),
    ocs_lex("klen", "кленъ", Masculine, Inanimate),
    ocs_lex("sosna", "сосна", Feminine, Inanimate),
    ocs_lex("topolja", "тополь", Masculine, Inanimate),
    ocs_lex("smrěk", "смерчь", Masculine, Inanimate),
    ocs_lex("drěn", "дрѣнъ", Masculine, Inanimate),
    ocs_lex("višnja", "вишнꙗ", Feminine, Inanimate),
    ocs_lex("vęz", "брѣстъ", Masculine, Inanimate),
    ocs_lex("boliglåv", "смоковьница", Feminine, Inanimate),
    ocs_lex("bambus", "маслина", Feminine, Inanimate),
    ocs_lex("orěh", "орѣхъ", Masculine, Inanimate),
    ocs_lex("kedr", "кедръ", Masculine, Inanimate),
    ocs_lex("kiparis", "кипарисъ", Masculine, Inanimate),
    ocs_lex("mahagon", "сикомора", Feminine, Inanimate),
    ocs_lex("sekvoja", "ꙗворъ", Masculine, Inanimate),
    ocs_lex("eukaliptus", "платанъ", Masculine, Inanimate),
    ocs_lex("tis", "тисъ", Masculine, Inanimate),
    ocs_lex("rębina", "рѧбина", Feminine, Inanimate),
    ocs_lex("listvenica", "ꙗблонь", Feminine, Inanimate),
    ocs_lex("banian", "трънъ", Masculine, Inanimate),
    ocs_lex("cesmina", "лоза", Feminine, Inanimate),
    ocs_lex("pekan", "палма", Feminine, Inanimate),
    ocs_lex("abonos", "абоносъ", Masculine, Inanimate),
];

pub const METAL_LEX: [Lex; 22] = [
    ocs_lex("aluminij", "мѣдь", Feminine, Inanimate),
    ocs_lex("berylij", "бронза", Feminine, Inanimate),
    ocs_lex("bronza", "латоунь", Feminine, Inanimate),
    ocs_lex("měď", "ковъ", Masculine, Inanimate),
    ocs_lex("mosędź", "злато", Neuter, Inanimate),
    ocs_lex("elektrum", "ѥлектръ", Masculine, Inanimate),
    ocs_lex("zlåto", "злато", Neuter, Inanimate),
    ocs_lex("želězo", "желѣзо", Neuter, Inanimate),
    ocs_lex("olovo", "олово", Neuter, Inanimate),
    ocs_lex("magnezij", "ртоуть", Feminine, Inanimate),
    ocs_lex("rtųť", "ртоуть", Feminine, Inanimate),
    ocs_lex("nikelj", "сребро", Neuter, Inanimate),
    ocs_lex("platina", "коситеръ", Masculine, Inanimate),
    ocs_lex("čelik", "оцѣль", Feminine, Inanimate),
    ocs_lex("srěbro", "сребро", Neuter, Inanimate),
    ocs_lex("silicij", "стъкло", Neuter, Inanimate),
    ocs_lex("titan", "камень", Masculine, Inanimate),
    ocs_lex("volfram", "мраморъ", Masculine, Inanimate),
    ocs_lex("cink", "глина", Feminine, Inanimate),
    ocs_lex("kosť", "кость", Feminine, Inanimate),
    ocs_lex("kositer", "рогъ", Masculine, Inanimate),
    ocs_lex("iridij", "хроусталь", Masculine, Inanimate),
];

/// "iz <Gen>" material phrase for stones/woods/metals ("žezlo iz kedra").
pub fn material_of(l: &Lex) -> String {
    format!("iz {}", gen_sg(l))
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
        return ocs::noun(word, ocs_case(case), ocs_number(number))
            .map(|forms| forms.primary_text().to_owned())
            .unwrap_or_else(|_| word.to_owned());
    }
    first_variant(interslavic::noun(word, case, number))
}

/// Genitive of "food" for "porcija jedy".
pub fn food_gen() -> String {
    gen_sg(&FOOD_OF)
}

/// Adverbial/predicative color ("glows red"): neuter Nom sg form.
pub fn color_adv(color: &str) -> String {
    first_variant(adj(
        color,
        Case::Nom,
        Number::Singular,
        Gender::Neuter,
        Animacy::Inanimate,
    ))
}

/// Masculine Nom color agreeing with "ščit".
pub fn color_masc_nom(color: &str) -> String {
    first_variant(adj(
        color,
        Case::Nom,
        Number::Singular,
        Gender::Masculine,
        Animacy::Inanimate,
    ))
}

/// Instrumental neuter color agreeing with "světlom".
pub fn color_ins_n(color: &str) -> String {
    first_variant(adj(
        color,
        Case::Ins,
        Number::Singular,
        Gender::Neuter,
        Animacy::Inanimate,
    ))
}

// ---------------------------------------------------------------------------
// Magic-effect names, always genitive after the class head noun
// ("napitȯk lěčenja"). Every form is produced by the crate at call time.
// ---------------------------------------------------------------------------

const SILA: Lex = ocs_lex("sila", "сила", Feminine, Inanimate);
const BRONJA: Lex = ocs_lex("brȯnja", "брънꙗ", Feminine, Inanimate);
const ORUZJE: Lex = ocs_lex("orųžje", "орѫжиѥ", Neuter, Inanimate);

pub fn potion_effect_gen(which: usize) -> String {
    match which {
        0 => gen_sg(&lex("smęteńje", Neuter, Inanimate)), // confusion
        1 => gen_sg(&lex("halucinacija", Feminine, Inanimate)), // hallucination
        2 => gen_sg(&lex("jad", Masculine, Inanimate)),   // poison
        3 => gen_sg(&SILA),                               // gain strength
        4 => format!("{} nevidimogo", gerund_gen("viděti")), // see invisible
        5 => gerund_gen("lěčiti"),                        // healing
        6 => format!(
            "{} {}",
            gen_sg(&lex("čuťje", Neuter, Inanimate)),
            gen_pl(&MONSTER)
        ), // monster detection
        7 => format!(
            "{} {}",
            gen_sg(&lex("čuťje", Neuter, Inanimate)),
            gen_pl(&lex("čar", Masculine, Inanimate))
        ), // magic detection
        8 => gen_sg(&lex("povyšeńje", Neuter, Inanimate)), // raise level (project)
        9 => format!("velikogo {}", gerund_gen("lěčiti")), // extra healing
        10 => gen_sg(&lex("pospěh", Masculine, Inanimate)), // haste self
        11 => format!(
            "{} {}",
            gen_sg(&lex("obnovjeńje", Neuter, Inanimate)),
            gen_sg(&SILA)
        ), // restore strength
        12 => gen_sg(&lex("slěpota", Feminine, Inanimate)), // blindness (project)
        _ => gen_sg(&lex("levitacija", Feminine, Inanimate)), // levitation (generated)
    }
}

pub fn scroll_effect_gen(which: usize) -> String {
    match which {
        0 => format!(
            "{} {}",
            gen_sg(&lex("smęteńje", Neuter, Inanimate)),
            gen_pl(&MONSTER)
        ), // monster confusion
        1 => format!("čarovnoj {}", gen_sg(&lex("karta", Feminine, Inanimate))), // magic mapping
        2 => format!("za {} {}", gerund_nom("dŕžati"), gen_sg(&MONSTER)),        // hold monster
        3 => gen_sg(&lex("sȯn", Masculine, Inanimate)),                          // sleep
        4 => format!("za {} {}", gerund_nom("očarovati"), gen_sg(&BRONJA)),      // enchant armor
        5 => format!("za {} {}", gerund_nom("opoznati"), gen_pl(&POTION)),       // identify potion
        6 => format!("za {} {}", gerund_nom("opoznati"), gen_pl(&SCROLL)),       // identify scroll
        7 => format!("za {} {}", gerund_nom("opoznati"), gen_sg(&ORUZJE)),       // identify weapon
        8 => format!("za {} {}", gerund_nom("opoznati"), gen_sg(&BRONJA)),       // identify armor
        9 => format!(
            "za {} {}, {} ili {}",
            gerund_nom("opoznati"),
            gen_sg(&RING),
            gen_sg(&WAND),
            gen_sg(&STAFF)
        ), // identify ring, wand or staff
        10 => format!("za {} {}", gerund_nom("strašiti"), gen_pl(&MONSTER)),     // scare monster
        11 => format!(
            "{} {}",
            gen_sg(&lex("čuťje", Neuter, Inanimate)),
            gen_sg(&FOOD_OF)
        ), // food detection
        12 => gen_sg(&lex("teleportacija", Feminine, Inanimate)),                // teleportation
        13 => format!("za {} {}", gerund_nom("očarovati"), gen_sg(&ORUZJE)),     // enchant weapon
        14 => format!("za {} {}", gerund_nom("sȯzdati"), gen_sg(&MONSTER)),      // create monster
        15 => "protiv proklęťju".to_string(),                                    // remove curse
        16 => format!("za {} {}", gerund_nom("gněvati"), gen_pl(&MONSTER)), // aggravate monsters
        _ => format!(
            "{} {}",
            gen_sg(&lex("ohråna", Feminine, Inanimate)),
            gen_sg(&BRONJA)
        ), // protect armor
    }
}

pub fn ring_effect_gen(which: usize) -> String {
    match which {
        0 => gen_sg(&lex("ohråna", Feminine, Inanimate)), // protection
        1 => gen_sg(&SILA),                               // add strength
        2 => format!("za {} {}", gerund_nom("poddŕžati"), gen_sg(&SILA)), // sustain strength
        3 => gen_sg(&lex("iskańje", Neuter, Inanimate)),  // searching
        4 => format!("{} nevidimogo", gerund_gen("viděti")), // see invisible
        5 => gen_sg(&lex("ukrašeńje", Neuter, Inanimate)), // adornment
        6 => format!("za {} {}", gerund_nom("gněvati"), gen_pl(&MONSTER)), // aggravate monster
        7 => gen_sg(&lex("lovkosť", Feminine, Inanimate)), // dexterity (generated)
        8 => format!(
            "{} {}",
            gen_sg(&SILA),
            gen_sg(&lex("udar", Masculine, Inanimate))
        ), // increase damage
        9 => gen_sg(&lex("regeneracija", Feminine, Inanimate)), // regeneration (generated)
        10 => format!("pomalogo {}", gen_sg(&lex("travjeńje", Neuter, Inanimate))), // slow digestion
        11 => gen_sg(&lex("teleportacija", Feminine, Inanimate)),                   // teleportation
        12 => gen_sg(&lex("tišina", Feminine, Inanimate)),                          // stealth
        _ => format!(
            "{} {}",
            gen_sg(&lex("ohråna", Feminine, Inanimate)),
            gen_sg(&BRONJA)
        ), // maintain armor
    }
}

pub fn stick_effect_gen(which: usize) -> String {
    match which {
        0 => gen_sg(&lex("světlo", Neuter, Inanimate)), // light
        1 => gen_sg(&lex("nevidimosť", Feminine, Inanimate)), // invisibility (derived)
        2 => gen_sg(&lex("mȯlnja", Feminine, Inanimate)), // lightning
        3 => gen_sg(&lex("ogȯnj", Masculine, Inanimate)), // fire
        4 => gen_sg(&lex("hlåd", Masculine, Inanimate)), // cold
        5 => gen_sg(&lex("prěobražeńje", Neuter, Inanimate)), // polymorph
        6 => format!("čarovnoj {}", gen_sg(&lex("strěla", Feminine, Inanimate))), // magic missile
        7 => format!(
            "{} {}",
            gen_sg(&lex("uskorjeńje", Neuter, Inanimate)),
            gen_sg(&MONSTER)
        ), // haste monster
        8 => format!(
            "{} {}",
            gen_sg(&lex("zamedljeńje", Neuter, Inanimate)),
            gen_sg(&MONSTER)
        ), // slow monster
        9 => format!(
            "za {} {}",
            gerund_nom("odbirati"),
            gen_sg(&lex("žiťje", Neuter, Inanimate))
        ), // drain life
        10 => "ničego".to_string(),                     // nothing (pronoun gen)
        11 => format!(
            "{} prȯč",
            gen_sg(&lex("teleportacija", Feminine, Inanimate))
        ), // teleport away
        12 => format!(
            "{} k {}",
            gen_sg(&lex("teleportacija", Feminine, Inanimate)),
            pers(
                Person::Second,
                Number::Singular,
                Gender::Masculine,
                Case::Dat,
                PronounStyle::Full
            )
        ), // teleport to (toward you)
        _ => gen_sg(&lex("anulacija", Feminine, Inanimate)), // cancellation
    }
}

// ---------------------------------------------------------------------------
// speak(): the template-marker interpreter. Message literals carry only
// citation-form lemmas inside ⟨…⟩ markers; every surface form is produced
// here, at runtime, by the interslavic crate. Marker grammar:
//   ⟨v1|v2|v3|v3p|vim:INF⟩            finite verb / imperative
//   ⟨lp:INF:m|f|n[:pl]⟩               bare l-participle
//   ⟨pp:INF:m|f|n[:CASE][:pl]⟩        past passive participle (inanimate agr)
//   ⟨n:LEMMA:CASE[:pl]⟩               registry noun, declined
//   ⟨a:LEMMA:NOUN:CASE[:pl]⟩          adjective/determiner agreeing with noun
//   ⟨ty:CASE[:f]⟩ ⟨on:CASE[:n]⟩ …     personal pronouns (clitic default,
//                                     :f = full form, :n = after-preposition)
//   ⟨ničto:CASE⟩ ⟨čto:CASE⟩ ⟨kto:CASE⟩ pronoun() closed classes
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
            FOOD_OF,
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
            ocs_lex("torba", "мѣхъ", Masculine, Inanimate),
            ocs_lex("město", "мѣсто", Neuter, Inanimate),
            ocs_lex("zemja", "землꙗ", Feminine, Inanimate),
            ocs_lex("tělo", "тѣло", Neuter, Inanimate),
            lex("ramę", Neuter, Inanimate),
            ocs_lex("glåva", "глава", Feminine, Inanimate),
            ocs_lex("oko", "око", Neuter, Inanimate),
            ocs_lex("uho", "оухо", Neuter, Inanimate),
            ocs_lex("rųka", "рѫка", Feminine, Inanimate),
            ocs_lex("noga", "нога", Feminine, Inanimate),
            lex("šija", Feminine, Inanimate),
            lex("koža", Feminine, Inanimate),
            ocs_lex("světlo", "свѣтило", Neuter, Inanimate),
            lex("iskra", Feminine, Inanimate),
            lex("linija", Feminine, Inanimate),
            ocs_lex("ťma", "тьма", Feminine, Inanimate),
            lex("mgla", Feminine, Inanimate),
            ocs_lex("pråh", "прахъ", Masculine, Inanimate),
            lex("sok", Masculine, Inanimate),
            lex("vkųs", Masculine, Inanimate),
            lex("zapah", Masculine, Inanimate),
            lex("teplo", Neuter, Inanimate),
            lex("směh", Masculine, Inanimate),
            lex("krik", Masculine, Inanimate),
            lex("bolj", Masculine, Inanimate),
            ocs_lex("pųť", "пѫть", Feminine, Inanimate),
            ocs_lex("prohod", "ходъ", Masculine, Inanimate),
            ocs_lex("komnata", "клѣть", Feminine, Inanimate),
            ocs_lex("voda", "вода", Feminine, Inanimate),
            ocs_lex("plåmenj", "пламꙑ", Neuter, Inanimate),
            ocs_lex("dym", "дꙑмъ", Masculine, Inanimate),
            lex("oblåk", Masculine, Inanimate),
            lex("zvųk", Masculine, Inanimate),
            ocs_lex("karta", "хартиꙗ", Feminine, Inanimate),
            lex("ekran", Masculine, Inanimate),
            lex("tipkovnica", Feminine, Inanimate),
            lex("myš", Feminine, Animate),
            lex("parola", Feminine, Inanimate),
            ocs_lex("čarovnik", "чародѣи", Masculine, Animate),
            lex("čar", Masculine, Inanimate),
            ocs_lex("glåd", "гладъ", Masculine, Inanimate),
            lex("slabosť", Feminine, Inanimate),
            lex("nedostatȯk", Masculine, Inanimate),
            lex("jedeńje", Neuter, Inanimate),
            lex("ukųs", Masculine, Inanimate),
            lex("utrata", Feminine, Inanimate),
            lex("naboj", Masculine, Inanimate),
            lex("znak", Masculine, Inanimate),
            lex("zamȯk", Masculine, Inanimate),
            lex("fajl", Masculine, Inanimate),
            lex("rezultat", Masculine, Inanimate),
            lex("pozicija", Feminine, Inanimate),
            lex("opcija", Feminine, Inanimate),
            lex("možnosť", Feminine, Inanimate),
            lex("komanda", Feminine, Inanimate),
            lex("spis", Masculine, Inanimate),
            lex("knopka", Feminine, Inanimate),
            lex("cělj", Feminine, Inanimate),
            lex("opasnosť", Feminine, Inanimate),
            lex("odkryťje", Neuter, Inanimate),
            lex("škoda", Feminine, Inanimate),
            lex("tajna", Feminine, Inanimate),
            lex("potvŕđeńje", Neuter, Inanimate),
            lex("nastavjeńje", Neuter, Inanimate),
            lex("strånica", Feminine, Inanimate),
            lex("izbor", Masculine, Inanimate),
            lex("verzija", Feminine, Inanimate),
            lex("režim", Masculine, Inanimate),
            lex("igra", Feminine, Inanimate),
            lex("konec", Masculine, Inanimate),
            ocs_lex("smŕť", "съмръть", Feminine, Inanimate),
            ocs_lex("bog", "богъ", Masculine, Animate),
            lex("vsemir", Masculine, Inanimate),
            ocs_lex("temnica", "пещера", Feminine, Inanimate),
            lex("pohibel", Feminine, Inanimate),
            ocs_lex("prědmet", "вещь", Feminine, Inanimate),
            lex("stråna", Feminine, Inanimate),
            lex("směr", Masculine, Inanimate),
            ocs_lex("grob", "гробъ", Masculine, Inanimate),
            ocs_lex("denj", "дьнь", Masculine, Inanimate),
            ocs_lex("svět", "миръ", Masculine, Inanimate),
            ocs_lex("Jendor", "Климентъ", Masculine, Animate),
            ocs_lex("signal", "знамениѥ", Neuter, Inanimate),
            lex("obsluga", Feminine, Inanimate),
            lex("prěškoda", Feminine, Inanimate),
            lex("sȯhranjeńje", Neuter, Inanimate),
            lex("čestitańje", Neuter, Inanimate),
            ocs_lex("dvėri", "двьри", Feminine, Inanimate),
            ocs_lex("stěna", "стѣна", Feminine, Inanimate),
            lex("poběda", Feminine, Inanimate),
            lex("imę", Neuter, Inanimate),
            lex("vȯzduh", Masculine, Inanimate),
            lex("jedinstvo", Neuter, Inanimate),
            lex("ščit", Masculine, Inanimate),
            lex("poględ", Masculine, Inanimate),
            lex("stųpenj", Masculine, Inanimate),
            lex("hlåd", Masculine, Inanimate),
            lex("nos", Masculine, Inanimate),
            lex("udar", Masculine, Inanimate),
            lex("ubod", Masculine, Inanimate),
            lex("blizkosť", Feminine, Inanimate),
            lex("čuťje", Neuter, Inanimate),
            lex("sȯn", Masculine, Inanimate),
            lex("žęđa", Feminine, Inanimate),
            lex("myšca", Feminine, Inanimate),
            lex("želųdȯk", Masculine, Inanimate),
            lex("struja", Feminine, Inanimate),
            ocs_lex("mŕzavec", "пустыньникъ", Masculine, Animate),
            lex("prěględka", Feminine, Inanimate),
            lex("stvorjeńje", Neuter, Inanimate),
            lex("plašč", Masculine, Inanimate),
            lex("zavěsa", Feminine, Inanimate),
            lex("apetit", Masculine, Inanimate),
            lex("jad", Masculine, Inanimate),
            lex("rđa", Feminine, Inanimate),
            // main.rs / score.rs screen text (metadata: slovowiki official-isv.csv)
            lex("sȯobčeńje", Neuter, Inanimate),
            lex("moć", Feminine, Inanimate),
            lex("běg", Masculine, Inanimate),
            lex("povråt", Masculine, Inanimate),
            lex("čislo", Neuter, Inanimate),
            lex("stańje", Neuter, Inanimate),
            lex("skala", Feminine, Inanimate),
            lex("shrånjeńje", Neuter, Inanimate),
            // landscape status sidebar: the full words the stacked row
            // abbreviates as Zdr / Izk (LANDSCAPE_LAYOUT_PROMPT.md §4)
            lex("zdråvje", Neuter, Inanimate),
            lex("izkušeńje", Neuter, Inanimate),
            // pointer help: pinch-to-zoom and drag-to-pan
            lex("pŕst", Masculine, Inanimate),
            // gerund nominalizations (systematic neuter -ńje, not separate
            // dictionary headwords; declined like any -je neuter)
            lex("opoznańje", Neuter, Inanimate),
        ] {
            put(l);
        }
        m
    });
    map.get(lemma).copied()
}

fn parse_case(code: &str) -> Option<Case> {
    Some(match code {
        "nom" => Case::Nom,
        "acc" => Case::Acc,
        "gen" => Case::Gen,
        "loc" => Case::Loc,
        "dat" => Case::Dat,
        "ins" => Case::Ins,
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
        "cav" => comparative(arg(1)?).map(|(_, adv)| adv)?,
        // adverb of manner / predicative neuter ("tako kosmično")
        "adv" => first_variant(adj(arg(1)?, Case::Nom, Number::Singular, Neuter, Inanimate)),
        // active present participle agreeing with a registry noun
        "ap" => {
            let noun = reg(arg(2)?)?;
            first_variant(interslavic::active_participle(
                arg(1)?,
                parse_case(arg(3)?)?,
                num(&parts[4..]),
                noun.gender,
                noun.animacy,
            )?)
        }
        // 3sg perfect, auxiliary-less (the standard drops the 3rd-person
        // auxiliary): structured accessor from interslavic 0.11.0.
        "vpf3" => {
            interslavic::perfect_parts(
                arg(1)?,
                Person::Third,
                Number::Singular,
                parse_gender(arg(2)?)?,
            )
            .participle
        }
        // 3sg present with an explicit dictionary present-stem hint
        // ("stajati (staje)") for lemmas where blind conjugation misfires
        "v3h" => first_variant(interslavic::verb_with_present_hint(
            arg(1)?,
            &format!("({})", arg(2)?),
            Person::Third,
            Number::Singular,
            Gender::Masculine,
            Tense::Present,
        )),
        // declined comparative agreeing with a registry noun
        "cmp" => {
            let base = comparative(arg(1)?).map(|(a, _)| a)?;
            let noun = reg(arg(2)?)?;
            first_variant(adj(
                &base,
                parse_case(arg(3)?)?,
                num(&parts[4..]),
                noun.gender,
                noun.animacy,
            ))
        }
        // declined superlative agreeing with a registry noun
        "sup" => {
            let base = isv_superlative(arg(1)?).map(|(a, _)| a)?;
            let noun = reg(arg(2)?)?;
            first_variant(adj(
                &base,
                parse_case(arg(3)?)?,
                num(&parts[4..]),
                noun.gender,
                noun.animacy,
            ))
        }
        "lp" => lpart(arg(1)?, parse_gender(arg(2)?)?, num(&parts[3..])),
        "pp" => {
            let l = Lex {
                lemma: "",
                ocs: None,
                gender: parse_gender(arg(2)?)?,
                animacy: Inanimate,
                indecl: false,
            };
            let case = match parts.get(3).filter(|c| **c != "pl") {
                Some(c) => parse_case(c)?,
                None => Case::Nom,
            };
            ppart(arg(1)?, &l, case, num(&parts[3..]))
        }
        "n" => decl(&reg(arg(1)?)?, parse_case(arg(2)?)?, num(&parts[3..])),
        "a" => {
            let noun = reg(arg(2)?)?;
            let case = parse_case(arg(3)?)?;
            let n = num(&parts[4..]);
            interslavic::pronoun(arg(1)?, case, n, noun.gender, noun.animacy)
                .map(first_variant)
                .unwrap_or_else(|| adj_for(parts[1], &noun, case, n))
        }
        "ty" | "ja" | "on" | "ona" | "ono" | "my" | "vy" | "oni" => {
            let (person, number, gender) = match parts[0] {
                "ja" => (Person::First, Number::Singular, Masculine),
                "ty" => (Person::Second, Number::Singular, Masculine),
                "on" => (Person::Third, Number::Singular, Masculine),
                "ona" => (Person::Third, Number::Singular, Feminine),
                "ono" => (Person::Third, Number::Singular, Neuter),
                "my" => (Person::First, Number::Plural, Masculine),
                "vy" => (Person::Second, Number::Plural, Masculine),
                _ => (Person::Third, Number::Plural, Masculine),
            };
            let case = parse_case(arg(1)?)?;
            let style = match parts.get(2) {
                Some(&"f") => PronounStyle::Full,
                Some(&"n") => PronounStyle::AfterPreposition,
                Some(_) => return None,
                None => PronounStyle::Clitic,
            };
            personal_pronoun(person, number, gender, case, style)
                .or_else(|| personal_pronoun(person, number, gender, case, PronounStyle::Full))?
        }
        "toj" | "taky" | "nikaky" | "ktory" | "veś" => {
            let case = parse_case(arg(1)?)?;
            let (gender, animacy) = match parts.get(2).copied() {
                Some("f") => (Feminine, Inanimate),
                Some("n") => (Neuter, Inanimate),
                Some("ma") => (Masculine, Animate),
                _ => (Masculine, Inanimate),
            };
            let n = num(&parts[2..]);
            interslavic::pronoun(parts[0], case, n, gender, animacy).map(first_variant)?
        }
        "ničto" | "čto" | "kto" | "nikto" => interslavic::pronoun(
            parts[0],
            parse_case(arg(1)?)?,
            Number::Singular,
            Masculine,
            Animacy::Animate,
        )
        .map(first_variant)?,
        _ => return None,
    })
}

/// Project inherited Latin-script UI prose into historical Cyrillic while
/// leaving command keys, quoted option names, paths, URLs, and font family
/// names untouched. This intentionally maps one scalar to one scalar so the
/// classic 80-column geometry cannot drift.
pub fn church_slavonic_surface(text: &str) -> String {
    text.split_inclusive(char::is_whitespace)
        .map(|token| {
            let word = token.trim_end_matches(char::is_whitespace);
            let whitespace = &token[word.len()..];
            let letters = word.chars().filter(char::is_ascii_alphabetic).count()
                + word
                    .chars()
                    .filter(|ch| {
                        matches!(
                            ch,
                            'å' | 'č'
                                | 'ć'
                                | 'đ'
                                | 'ě'
                                | 'ę'
                                | 'ľ'
                                | 'ń'
                                | 'ȯ'
                                | 'ŕ'
                                | 'ś'
                                | 'š'
                                | 'ť'
                                | 'ų'
                                | 'ź'
                                | 'ž'
                        )
                    })
                    .count();
            let preserve = letters <= 1
                || word.contains('/')
                || word.contains('\\')
                || word.contains('~')
                || word.contains('"')
                || word.contains("http")
                || FontChoiceNames::is_name(word.trim_matches(|ch: char| !ch.is_alphabetic()));
            let rendered = if preserve {
                word.to_owned()
            } else {
                word.chars().map(church_slavonic_char).collect()
            };
            format!("{rendered}{whitespace}")
        })
        .collect()
}

struct FontChoiceNames;

impl FontChoiceNames {
    fn is_name(word: &str) -> bool {
        matches!(
            word,
            "Acathist"
                | "Cathisma"
                | "Fedorovsk"
                | "FiraSlav"
                | "Indiction"
                | "Menaion"
                | "Monomakh"
                | "Oglavie"
                | "Pochaevsk"
                | "Pomorsky"
                | "Ponomar"
                | "Shafarik"
                | "Triodion"
                | "Vertograd"
                | "Vilnius"
                | "Voskresensky"
        )
    }
}

fn church_slavonic_char(ch: char) -> char {
    match ch {
        'a' | 'å' => 'а',
        'A' | 'Å' => 'А',
        'b' => 'б',
        'B' => 'Б',
        'c' => 'ц',
        'C' => 'Ц',
        'č' | 'ć' => 'ч',
        'Č' | 'Ć' => 'Ч',
        'd' => 'д',
        'D' => 'Д',
        'đ' => 'ж',
        'Đ' => 'Ж',
        'e' => 'е',
        'E' => 'Е',
        'ě' => 'ѣ',
        'Ě' => 'Ѣ',
        'ę' => 'ѧ',
        'Ę' => 'Ѧ',
        'f' => 'ф',
        'F' => 'Ф',
        'g' => 'г',
        'G' => 'Г',
        'h' => 'х',
        'H' => 'Х',
        'i' => 'и',
        'I' => 'И',
        'j' => 'и',
        'J' => 'И',
        'k' | 'q' => 'к',
        'K' | 'Q' => 'К',
        'l' | 'ľ' => 'л',
        'L' | 'Ľ' => 'Л',
        'm' => 'м',
        'M' => 'М',
        'n' | 'ń' => 'н',
        'N' | 'Ń' => 'Н',
        'o' => 'о',
        'O' => 'О',
        'ȯ' => 'ъ',
        'p' => 'п',
        'P' => 'П',
        'r' | 'ŕ' => 'р',
        'R' | 'Ŕ' => 'Р',
        's' | 'ś' => 'с',
        'S' | 'Ś' => 'С',
        'š' => 'ш',
        'Š' => 'Ш',
        't' | 'ť' => 'т',
        'T' | 'Ť' => 'Т',
        'u' => 'у',
        'U' => 'У',
        'ų' => 'ѫ',
        'Ų' => 'Ѫ',
        'v' | 'w' => 'в',
        'V' | 'W' => 'В',
        'x' => 'ѯ',
        'X' => 'Ѯ',
        'y' => 'ꙑ',
        'Y' => 'Ꙑ',
        'z' | 'ź' => 'з',
        'Z' | 'Ź' => 'З',
        'ž' => 'ж',
        'Ž' => 'Ж',
        other => other,
    }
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
    use interslavic::{Case, Number};

    #[test]
    fn declines_core_nouns() {
        // bat: masc animate → Acc sg = Gen sg
        let bat = &MONSTER_LEX[1];
        assert_eq!(phrase(bat, Case::Nom, Number::Singular), "нетопꙑрь");
        assert_eq!(phrase(bat, Case::Acc, Number::Singular), "нетопꙑрь");
        // sword phrase agrees
        let ls = &WEAPON_LEX[1];
        assert_eq!(phrase(ls, Case::Nom, Number::Singular), "великꙑи мечь");
        // animate asp
        let rs = &MONSTER_LEX[17];
        assert_eq!(phrase(rs, Case::Acc, Number::Singular), "шипѧштаѥго аспида");
        assert_eq!(phrase(&MONSTER_LEX[4], Case::Ins, Number::Plural), "вранꙑ");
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
        use interslavic::{Person, PronounStyle};
        assert_eq!(v2("udarjati"), "udarjaješ");
        assert_eq!(v3("udarjati"), "udarjaje");
        assert_eq!(v3pl("tancevati"), "tancujųt");
        assert_eq!(vimp("počivati"), "počivaj");
        assert_eq!(lpart("ubiti", Gender::Feminine, Number::Singular), "оубила");
        assert_eq!(
            pers(
                Person::Second,
                Number::Singular,
                Gender::Masculine,
                Case::Acc,
                PronounStyle::Clitic
            ),
            "tę"
        );
        assert_eq!(
            pers(
                Person::Third,
                Number::Singular,
                Gender::Masculine,
                Case::Gen,
                PronounStyle::AfterPreposition
            ),
            "njego"
        );
        let torba = lex("torba", Feminine, Inanimate);
        assert_eq!(poss("tvoj", &torba, Case::Loc, Number::Singular), "tvojej");
        assert_eq!(comp_adv("bystry"), "bystrěje");
        assert_eq!(
            ppart(
                "opoznati",
                &lex("žezlo", Neuter, Inanimate),
                Case::Nom,
                Number::Singular
            ),
            "opoznano"
        );
    }

    /// Release-only: player-reachable text must never panic the renderer
    /// (debug builds assert instead — run with `cargo test --release`).
    #[cfg(not(debug_assertions))]
    #[test]
    fn speak_passes_malformed_markers_through() {
        assert_eq!(speak("nazvano «⟨» konec"), "nazvano «⟨» konec");
        assert_eq!(speak("⟨totally:bogus⟩ text"), "⟨totally:bogus⟩ text");
        assert_eq!(speak("⟨n:neregistrovany:gen⟩"), "⟨n:neregistrovany:gen⟩");
    }

    #[test]
    fn speak_renders_markers() {
        assert_eq!(speak("⟨v2:čuti⟩ sę ⟨cav:siľny⟩"), "čuješ sę siľněje");
        assert_eq!(
            speak("⟨n:strěla:nom⟩ ⟨ty:acc⟩ ⟨lp:ubiti:f⟩"),
            "стрѣла tę оубила"
        );
        assert_eq!(
            speak("v ⟨a:tvoj:torba:loc⟩ ⟨n:torba:loc⟩ ne jest ⟨n:město:gen⟩"),
            "v tvojem мѣсѣ ne jest мѣста"
        );
        assert_eq!(speak("mimo ⟨on:gen:n⟩"), "mimo njego");
        assert_eq!(speak("⟨ničto:gen⟩"), "ničego");
        assert_eq!(speak("to jest ⟨pp:opoznati:n⟩"), "to jest opoznano");
        assert_eq!(speak("bez markera"), "bez markera");
    }

    #[test]
    fn core_theme_cells_are_dictionary_backed_and_surface_projection_is_stable() {
        assert_eq!(decl(&MONSTER, Case::Gen, Number::Singular), "бѣса");
        assert_eq!(decl(&AMULET, Case::Gen, Number::Singular), "крьста");
        assert_eq!(decl(&ORUZJE, Case::Gen, Number::Singular), "орѫжиꙗ");
        assert_eq!(
            decl(
                &ocs_lex("signal", "знамениѥ", Neuter, Inanimate),
                Case::Gen,
                Number::Singular,
            ),
            "знамениꙗ"
        );
        assert_eq!(
            church_slavonic_surface("piti napitȯk q /tmp/save FiraSlav"),
            "пити напитък q /tmp/save FiraSlav"
        );
    }

    #[test]
    fn effect_names_are_genitive() {
        assert_eq!(potion_effect_gen(5), "lěčeńja");
        assert_eq!(scroll_effect_gen(3), "sna");
        assert_eq!(ring_effect_gen(12), "tišiny");
        assert_eq!(stick_effect_gen(2), "mȯlnje");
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

    /// Regenerates game-lexicon.tsv (the slovowiki check-text project
    /// lexicon) from these tables so the two can never drift. Run
    /// `cargo test regenerate_project_lexicon` after editing the lexicon.
    #[test]
    fn regenerate_project_lexicon() {
        fn g(l: &Lex) -> (&'static str, &'static str) {
            let g = match l.gender {
                Gender::Masculine => "m",
                Gender::Feminine => "f",
                Gender::Neuter => "n",
            };
            let a = match l.animacy {
                Animacy::Animate => "anim",
                Animacy::Inanimate => "inanim",
            };
            (g, a)
        }
        fn noun_into(rows: &mut Vec<String>, l: &Lex, gloss: &str) {
            let (ge, an) = g(l);
            rows.push(format!("{}\tnoun\t{}\t{}\t{}", l.lemma, ge, an, gloss));
        }
        fn adj_into(rows: &mut Vec<String>, a: &str, _gloss: &str) {
            // Attributive adjectives get a neutral gloss so the consistency
            // checker never maps a noun concept onto them.
            rows.push(format!("{a}\tadj\t\t\tattributive"));
        }
        let mut rows: Vec<String> = Vec::new();
        for (p, gl) in MONSTER_LEX.iter().zip([
            "aquator",
            "bat",
            "centaur",
            "dragon",
            "emu",
            "venus flytrap",
            "griffin",
            "hobgoblin",
            "ice monster",
            "jabberwock",
            "kestrel",
            "leprechaun",
            "medusa",
            "nymph",
            "orc",
            "phantom",
            "quagga",
            "rattlesnake",
            "snake",
            "troll",
            "black unicorn",
            "vampire",
            "wraith",
            "xeroc",
            "yeti",
            "zombie",
        ]) {
            noun_into(&mut rows, &p.head, gl);
            if let Some(a) = p.adj {
                adj_into(&mut rows, a, gl);
            }
        }
        for (p, gl) in WEAPON_LEX.iter().zip([
            "mace",
            "long sword",
            "short bow",
            "arrow",
            "dagger",
            "two handed sword",
            "dart",
            "shuriken",
            "spear",
        ]) {
            noun_into(&mut rows, &p.head, gl);
            if let Some(a) = p.adj {
                adj_into(&mut rows, a, gl);
            }
        }
        for (p, gl) in ARMOR_LEX.iter().zip([
            "leather armor",
            "ringmail",
            "studded armor",
            "scalemail",
            "chainmail",
            "splintmail",
            "bandedmail",
            "platemail",
        ]) {
            noun_into(&mut rows, &p.head, gl);
            if let Some(a) = p.adj {
                adj_into(&mut rows, a, gl);
            }
        }
        for (p, gl) in TRAP_LEX.iter().zip([
            "trapdoor",
            "arrow trap",
            "sleeping gas trap",
            "bear trap",
            "teleport trap",
            "poison dart trap",
            "rust trap",
            "mysterious trap",
        ]) {
            noun_into(&mut rows, &p.head, gl);
            if let Some(a) = p.adj {
                adj_into(&mut rows, a, gl);
            }
        }
        for a in COLOR_ADJ {
            adj_into(&mut rows, a, "color");
        }
        for l in STONE_LEX.iter() {
            noun_into(&mut rows, l, "stone");
        }
        for l in WOOD_LEX.iter() {
            noun_into(&mut rows, l, "wood");
        }
        for l in METAL_LEX.iter() {
            noun_into(&mut rows, l, "metal");
        }
        for (l, gl) in [
            (&POTION, "potion"),
            (&SCROLL, "scroll"),
            (&RING, "ring"),
            (&WAND, "wand"),
            (&STAFF, "staff"),
            (&AMULET, "amulet"),
            (&FOOD_PORTION, "portion"),
            (&FOOD_OF, "food"),
            (&GOLD_COIN, "gold piece"),
            (&MONSTER, "monster"),
            (&TRAP, "trap"),
        ] {
            noun_into(&mut rows, l, gl);
        }
        noun_into(&mut rows, &lex(DEFAULT_FRUIT, Feminine, Inanimate), "fruit");
        // effect nouns that are project-grade (not verified official)
        noun_into(
            &mut rows,
            &lex("povyšeńje", Neuter, Inanimate),
            "raise level",
        );
        noun_into(&mut rows, &lex("slěpota", Feminine, Inanimate), "blindness");
        noun_into(
            &mut rows,
            &lex("levitacija", Feminine, Inanimate),
            "levitation",
        );
        noun_into(
            &mut rows,
            &lex("teleportacija", Feminine, Inanimate),
            "teleportation",
        );
        noun_into(&mut rows, &lex("lovkosť", Feminine, Inanimate), "dexterity");
        noun_into(
            &mut rows,
            &lex("regeneracija", Feminine, Inanimate),
            "regeneration",
        );
        noun_into(
            &mut rows,
            &lex("nevidimosť", Feminine, Inanimate),
            "invisibility",
        );
        noun_into(&mut rows, &lex("pohibel", Feminine, Inanimate), "doom");
        noun_into(&mut rows, &lex("Jendor", Masculine, Inanimate), "Yendor");
        noun_into(
            &mut rows,
            &lex("suspend", Masculine, Inanimate),
            "the suspend command",
        );
        // Help-screen vocabulary (the corpus renders HELP_ENTRIES): two
        // deliberate technical loans. (The vzęti gerund was reworded away:
        // its oblique cases are absent from the official forms index and the
        // loader rejects a project row shadowing an official form.)
        noun_into(
            &mut rows,
            &lex("escape", Masculine, Inanimate),
            "the Escape key",
        );
        noun_into(
            &mut rows,
            &lex("shell", Masculine, Inanimate),
            "command shell",
        );
        rows.push("mråviti\tverb\t\t\ttingle".to_string());
        // Merge duplicate lemmas (shared head nouns like brȯnja), joining
        // glosses — the check-text loader rejects duplicate rows.
        let mut merged: std::collections::BTreeMap<String, (String, Vec<String>)> =
            std::collections::BTreeMap::new();
        for row in rows {
            let mut cols = row.splitn(5, '\t');
            let lemma = cols.next().unwrap().to_string();
            let mid: String = {
                let pos = cols.next().unwrap();
                let ge = cols.next().unwrap();
                let an = cols.next().unwrap();
                format!("{pos}\t{ge}\t{an}")
            };
            let gloss = cols.next().unwrap().to_string();
            let e = merged.entry(lemma).or_insert_with(|| (mid, Vec::new()));
            if !e.1.contains(&gloss) {
                e.1.push(gloss);
            }
        }
        let body = merged
            .iter()
            .map(|(lemma, (mid, glosses))| format!("{lemma}\t{mid}\t{}", glosses.join(", ")))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        // Golden-file semantics: regenerate on drift, but FAIL so the
        // change must be reviewed and committed (a silently-rewritten
        // lexicon would bypass CI).
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/game-lexicon.tsv");
        let existing = std::fs::read_to_string(path).unwrap_or_default();
        if existing != body {
            std::fs::write(path, &body).expect("write game-lexicon.tsv");
            panic!(
                "game-lexicon.tsv was out of date and has been regenerated — \
                 review and commit the updated file, then re-run the tests"
            );
        }
    }
}

#[cfg(test)]
mod corpus {
    //! Renders a representative corpus of every dynamic template family to
    //! `target/lang-corpus.txt` for the slovowiki check-text gate
    //! (scripts/check_lang.sh). Pure generation — always passes; the gate
    //! itself runs outside cargo.
    use super::*;
    use interslavic::Case::*;
    use interslavic::Number::{Plural, Singular};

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
                "napitȯk {}.\npŕstenj {}.\nžezlo {}.\n",
                potion_effect_gen(i),
                ring_effect_gen(i),
                stick_effect_gen(i)
            ));
        }
        for i in 0..18 {
            out.push_str(&format!("svitȯk {}.\n", scroll_effect_gen(i)));
        }
        for c in COLOR_ADJ {
            out.push_str(&format!(
                "{} napitȯk, {} světlo, {} iskry.\n",
                adj_for(c, &POTION, Nom, Singular),
                color_adv(c),
                adj_for(
                    c,
                    &lex("iskra", Gender::Feminine, Animacy::Inanimate),
                    Nom,
                    Plural
                )
            ));
        }
        for l in STONE_LEX
            .iter()
            .chain(WOOD_LEX.iter())
            .chain(METAL_LEX.iter())
        {
            out.push_str(&format!("pŕstenj {}. ", material_of(l)));
        }
        out.push('\n');
        // The `?` help screen: every entry template, rendered like the game
        // does, minus key labels and the non-language placeholders.
        append_pointer_help_corpus(&mut out);
        for entry in crate::help::HELP_ENTRIES {
            let mut line = speak(entry.description);
            for skip in ["<dir>", "<SHIFT>", "<CTRL>", "^["] {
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
        std::fs::create_dir_all(concat!(env!("CARGO_MANIFEST_DIR"), "/target")).ok();
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/target/lang-corpus.txt"),
            out,
        )
        .expect("write corpus");
    }
}
