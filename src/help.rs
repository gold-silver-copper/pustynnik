//! The `?` help screen entries, shared with the language-gate corpus and the
//! pointer command catalog. Help text, catalog categories, and contextual
//! action labels deliberately live in one table so a new printable command
//! cannot silently become unreachable by pointer.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommandCategory {
    Explore,
    Combat,
    Items,
    Equipment,
    Information,
    System,
}

impl CommandCategory {
    pub const ALL: [Self; 6] = [
        Self::Explore,
        Self::Combat,
        Self::Items,
        Self::Equipment,
        Self::Information,
        Self::System,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Explore => "Пѫть",
            Self::Combat => "Брань",
            Self::Items => "Вещи",
            Self::Equipment => "Орѫжиѥ и брънѩ",
            Self::Information => "Вѣсти",
            Self::System => "Чинъ",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActionImportance {
    Utility,
    Fallback,
    Contextual,
    Urgent,
}

pub const COMMANDS_LABEL: &str = "Заповѣди…";
pub const ACTIONS_LABEL: &str = "Дѣиства";
pub const TRAVEL_ACTION_LABEL: &str = "Ити тамо";
pub const EXPLORE_TOWARD_ACTION_LABEL: &str = "Искати тамо";

/// Full-word OCS status labels for the landscape sidebar, in row order. The
/// stacked 80-column row uses abbreviations of this same set.
pub const STATUS_SIDEBAR_LABELS: &[&str] =
    &["Мѣсто", "Злато", "Съдравьѥ", "Сила", "Брънѩ", "Искоусъ"];

/// Hunger states, shared by the stacked status row and the sidebar.
pub const HUNGER_LABELS: &[&str] = &["", "Гладъ", "Слабость", "Немощь"];

/// Introductory pointer guidance rendered before the complete keyboard command
/// list in the `?` help screen. These are templates, not command entries:
/// gestures must not masquerade as keyboard commands in `HELP_ENTRIES`.
pub const POINTER_HELP_HEADING: &str = "⟨n:дѣло:nom:U⟩ безъ ⟨n:писмѧ:gen⟩";
pub const POINTER_HELP_LINES: &[&str] = &[
    "Достоꙗти веселити безъ ⟨n:писмѧ:gen⟩: ⟨vim:ѩти⟩ ⟨n:образъ:acc⟩ или ⟨vim:приѩти⟩ ⟨n:мꙑшь:acc⟩.",
    "⟨vim:ѩти:U⟩ @ или чинъ за ⟨n:сила:acc:pl⟩.",
    "⟨vim:ѩти:U⟩ ⟨n:образъ:acc⟩ за ⟨n:сила:acc:pl⟩ ⟨n:мѣсто:gen⟩.",
    "⟨vim:ѩти:U⟩ ѥдинъ ѥдинъ за ⟨n:сила:acc:pl⟩, не за ити.",
    "⟨pp:възѧти:f:nom:U⟩ ⟨n:мѣсто:nom⟩ ѥстъ ⟨pp:сътворити:f⟩.",
    "⟨n:писмѧ:nom:U⟩ ⟨v3:оузьрѣти⟩ ⟨a:подобьнъ:сила:acc:pl⟩ ⟨n:сила:acc:pl⟩ и не ⟨v3:оузьрѣти⟩ ⟨n:тьма:acc:pl⟩.",
    "⟨vim:възѧти:U⟩ ⟨n:сила:acc⟩; ⟨vim:нести⟩ пѫть и ⟨vim:оставити⟩: ⟨n:сила:nom⟩ не ѥстъ ⟨pp:възѧти:f⟩.",
    "⟨vim:ѩти:U⟩ ⟨pp:оузьрѣти:f:acc⟩ ⟨n:знамениѥ:acc⟩ за ⟨n:вещь:acc⟩ или ⟨n:пѫть:acc⟩.",
    "⟨vim:ѩти:U⟩ ⟨pp:оузьрѣти:f:acc⟩ ⟨n:знамениѥ:acc⟩ за ⟨n:слово:acc⟩ или ⟨n:заповѣдь:acc⟩.",
    "⟨vim:ѩти:U⟩ ← за пѫть; Пѫть → за ⟨a:новъ:писмѧ:acc⟩ ⟨n:писмѧ:acc⟩.",
    "⟨vim:ѩти:U⟩ пѫть, да ⟨v2:осѣсти⟩ ⟨n:писмѧ:acc⟩; Изити: ⟨v2:преити⟩ сѧ или ⟨v2:осѣсти⟩ ⟨n:писмѧ:acc⟩.",
    "Заповѣди… ⟨v3:оузьрѣти⟩ ⟨вьсь:acc:f:pl⟩ ⟨n:заповѣдь:acc:pl⟩.",
    "Ѥгда дѣло ⟨v3:зъвати⟩ ⟨n:пѫть:acc⟩, ⟨vim:ѩти⟩ ⟨n:образъ:acc⟩.",
    "Ити тамо: ⟨v2:ити⟩ до ⟨a:извѣстъ:мѣсто:gen⟩ ⟨n:мѣсто:gen⟩.",
    "Искати тамо: ⟨v2:ити⟩ къ ⟨a:страньнъ:мѣсто:dat⟩ ⟨n:мѣсто:dat⟩.",
    "Дѣло ⟨v3:ити⟩ мъногъ мѣсто къ ⟨a:страньнъ:мѣсто:dat⟩ ⟨n:мѣсто:dat⟩, мъногъ достоꙗти.",
    "Въ ⟨n:сила:loc:pl⟩ @ ⟨vim:възѧти⟩ искати.",
    "x: ⟨v2:оузьрѣти⟩ самъ.",
    "Съ ⟨n:мꙑшь:ins⟩ ⟨vim:ѩти⟩ ⟨n:образъ:acc⟩ дъва за ити или оузьрѣти.",
    "Безъ ⟨n:мꙑшь:gen⟩ ⟨vim:възѧти⟩ Ити тамо или Искати тамо.",
    "Не достоꙗти ѩти дъва.",
    "Съ ⟨n:прьстъ:ins:pl⟩ ⟨v2:възнести⟩ ⟨n:образъ:acc⟩.",
    "⟨v2:ити:U⟩ ⟨pp:възнести:m:acc⟩ ⟨n:образъ:acc⟩ ⟨n:прьстъ:ins⟩.",
    "Самъ ⟨v2:ити⟩ ѥдинъ по ⟨a:извѣстъ:образъ:loc⟩ ⟨a:благъ:образъ:loc⟩ ⟨n:образъ:loc⟩.",
    "⟨v2:ити:U⟩ ⟨a:извѣстъ:сѣть:acc:pl⟩ ⟨n:сѣть:acc:pl⟩.",
    "⟨v2:оставити:U⟩ при ⟨a:новъ:заповѣдь:loc⟩ ⟨n:заповѣдь:loc⟩, ⟨n:бѣда:loc⟩, ⟨n:образъ:loc⟩ или ⟨n:гласъ:loc⟩.",
    "⟨v2:оставити:U⟩ такожде при ⟨n:бѣда:loc⟩ или ⟨a:новъ:чинъ:loc⟩ ⟨n:чинъ:loc⟩.",
    "⟨v2:оставити:U⟩ такожде, ѥгда дѣло ⟨v3:стоꙗти⟩ ⟨n:волꙗ:acc⟩ или не достоꙗти ити пѫть.",
];
pub const HELP_COMMANDS_HEADING: &str = "⟨n:заповѣдь:nom:pl:U⟩";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpEntry {
    pub command: char,
    pub description: &'static str,
    pub print: bool,
    pub category: CommandCategory,
    pub action_label: Option<&'static str>,
    pub action_priority: Option<u8>,
    pub action_importance: Option<ActionImportance>,
}

impl HelpEntry {
    const fn new(
        command: char,
        description: &'static str,
        print: bool,
        category: CommandCategory,
    ) -> Self {
        Self {
            command,
            description,
            print,
            category,
            action_label: None,
            action_priority: None,
            action_importance: None,
        }
    }

    const fn action(
        command: char,
        description: &'static str,
        category: CommandCategory,
        action_label: &'static str,
        action_priority: u8,
        action_importance: ActionImportance,
    ) -> Self {
        Self {
            command,
            description,
            print: true,
            category,
            action_label: Some(action_label),
            action_priority: Some(action_priority),
            action_importance: Some(action_importance),
        }
    }
}

use ActionImportance::{Contextual, Fallback, Urgent, Utility};
use CommandCategory::{Combat, Equipment, Explore, Information, Items, System};

pub const HELP_ENTRIES: &[HelpEntry] = &[
    HelpEntry::new('?', "\tоузьрѣти помощь", true, Information),
    HelpEntry::new('/', "\tоузьрѣти знамениѥ", true, Information),
    HelpEntry::new('h', "\tлѣво", true, Explore),
    HelpEntry::new('j', "\tдолоу", true, Explore),
    HelpEntry::new('k', "\tгорѣ", true, Explore),
    HelpEntry::new('l', "\tдесно", true, Explore),
    HelpEntry::new('y', "\tгорѣ и лѣво", true, Explore),
    HelpEntry::new('u', "\tгорѣ и десно", true, Explore),
    HelpEntry::new('b', "\tдолоу и лѣво", true, Explore),
    HelpEntry::new('n', "\tдолоу и десно", true, Explore),
    HelpEntry::new('H', "\tити лѣво", false, Explore),
    HelpEntry::new('J', "\tити долоу", false, Explore),
    HelpEntry::new('K', "\tити горѣ", false, Explore),
    HelpEntry::new('L', "\tити десно", false, Explore),
    HelpEntry::new('Y', "\tити горѣ и лѣво", false, Explore),
    HelpEntry::new('U', "\tити горѣ и десно", false, Explore),
    HelpEntry::new('B', "\tити долоу и лѣво", false, Explore),
    HelpEntry::new('N', "\tити долоу и десно", false, Explore),
    HelpEntry::new('\u{8}', "\tити лѣво до ⟨n:сѣть:gen⟩", false, Explore),
    HelpEntry::new('\u{a}', "\tити долоу до ⟨n:сѣть:gen⟩", false, Explore),
    HelpEntry::new('\u{b}', "\tити горѣ до ⟨n:сѣть:gen⟩", false, Explore),
    HelpEntry::new('\u{c}', "\tити десно до ⟨n:сѣть:gen⟩", false, Explore),
    HelpEntry::new(
        '\u{19}',
        "\tити горѣ и лѣво до ⟨n:сѣть:gen⟩",
        false,
        Explore,
    ),
    HelpEntry::new(
        '\u{15}',
        "\tити горѣ и десно до ⟨n:сѣть:gen⟩",
        false,
        Explore,
    ),
    HelpEntry::new(
        '\u{2}',
        "\tити долоу и лѣво до ⟨n:сѣть:gen⟩",
        false,
        Explore,
    ),
    HelpEntry::new(
        '\u{e}',
        "\tити долоу и десно до ⟨n:сѣть:gen⟩",
        false,
        Explore,
    ),
    HelpEntry::new(
        '\0',
        "\t<SHIFT><dir>: ити въ ⟨тъ:acc:f⟩ ⟨n:страна:acc⟩",
        true,
        Explore,
    ),
    HelpEntry::new('\0', "\t<CTRL><dir>: ити до ⟨n:сѣть:gen⟩", true, Explore),
    HelpEntry::action('x', "\tискати", Explore, "искати", 85, Contextual),
    HelpEntry::action(
        'f',
        "<пѫть>\tнапасти сѧ до ⟨n:съмрьть:gen⟩ или скорость до ⟨n:съмрьть:gen⟩",
        Combat,
        "напасти сѧ <пѫть>",
        100,
        Urgent,
    ),
    HelpEntry::action(
        't',
        "<пѫть>\tотѧти чьто",
        Combat,
        "отѧти <пѫть>",
        45,
        Contextual,
    ),
    HelpEntry::action(
        'm',
        "<пѫть>\tити и ⟨ничьтоже:gen⟩ не възѧти",
        Explore,
        "ити <пѫть> и ⟨ничьтоже:gen⟩ не възѧти",
        35,
        Contextual,
    ),
    HelpEntry::action(
        'z',
        "<пѫть>\tприѩти жьзлъ",
        Combat,
        "приѩти жьзлъ <пѫть>",
        40,
        Contextual,
    ),
    HelpEntry::action(
        '^',
        "<пѫть>\tоузьрѣти видъ ⟨n:сѣть:gen⟩",
        Explore,
        "оузьрѣти сѣть <пѫть>",
        30,
        Contextual,
    ),
    HelpEntry::action(
        's',
        "\tоузьрѣти ⟨n:сѣть:acc:pl⟩",
        Explore,
        "оузьрѣти",
        20,
        Utility,
    ),
    HelpEntry::action('>', "\tити долоу", Explore, "долоу", 90, Urgent),
    HelpEntry::action('<', "\tити мѣсто", Explore, "мѣсто", 100, Urgent),
    HelpEntry::action('.', "\tстоꙗти ѥдинъ пѫть", Explore, "стоꙗти", 10, Utility),
    HelpEntry::action(',', "\tвъзѧти чьто", Explore, "възѧти", 95, Urgent),
    HelpEntry::action(
        'i',
        "\tоузьрѣти ⟨n:мѣхъ:acc⟩",
        Items,
        "⟨n:мѣхъ:acc⟩",
        30,
        Fallback,
    ),
    HelpEntry::new('I', "\tоузьрѣти ѥдинъ вещь", true, Information),
    HelpEntry::action('q', "\tпити зелиѥ", Items, "пити", 60, Contextual),
    HelpEntry::action('r', "\tчьсти писмѧ", Items, "чьсти", 55, Contextual),
    HelpEntry::action(
        'e',
        "\tпожрѣти ⟨n:пищꙗ:acc⟩",
        Items,
        "пожрѣти",
        50,
        Contextual,
    ),
    HelpEntry::action('w', "\tподъѩти орѫжиѥ", Equipment, "орѫжиѥ", 35, Contextual),
    HelpEntry::action(
        'W',
        "\tнести ⟨n:одежда:acc⟩",
        Equipment,
        "⟨n:одежда:acc⟩",
        35,
        Contextual,
    ),
    HelpEntry::action(
        'T',
        "\tотѧти ⟨n:одежда:acc⟩",
        Equipment,
        "отѧти ⟨n:одежда:acc⟩",
        45,
        Contextual,
    ),
    HelpEntry::action('P', "\tнести прьстꙑ", Equipment, "прьстꙑ", 35, Contextual),
    HelpEntry::action(
        'R',
        "\tотѧти прьстꙑ",
        Equipment,
        "отѧти прьстꙑ",
        45,
        Contextual,
    ),
    HelpEntry::action('d', "\tоставити вещь", Items, "оставити", 25, Contextual),
    HelpEntry::action('c', "\tзъвати вещь", Items, "зъвати", 20, Contextual),
    HelpEntry::new(
        'a',
        "\tоставити ⟨a:малъ:заповѣдь:acc⟩ ⟨n:заповѣдь:acc⟩",
        true,
        System,
    ),
    HelpEntry::action(
        ')',
        "\tоузьрѣти орѫжиѥ въ ⟨n:рѫка:loc⟩",
        Information,
        "орѫжиѥ",
        15,
        Fallback,
    ),
    HelpEntry::action(
        ']',
        "\tоузьрѣти ⟨n:одежда:acc⟩",
        Information,
        "⟨n:одежда:acc⟩",
        14,
        Fallback,
    ),
    HelpEntry::action(
        '=',
        "\tоузьрѣти ⟨n:прьстꙑ:acc:pl⟩",
        Information,
        "⟨n:прьстꙑ:acc:pl⟩",
        13,
        Fallback,
    ),
    HelpEntry::action(
        '@',
        "\tоузьрѣти ⟨a:твои:чинъ:acc⟩ ⟨n:чинъ:acc⟩",
        Information,
        "⟨n:чинъ:acc⟩",
        12,
        Fallback,
    ),
    HelpEntry::new(
        'D',
        "\tоузьрѣти, чьто оуже ⟨v2:оузьрѣти⟩",
        true,
        Information,
    ),
    HelpEntry::new('o', "\tоузьрѣти/измѣнити ⟨n:волꙗ:acc:pl⟩", true, System),
    HelpEntry::new('\u{12}', "\tвъзнести образъ", true, System),
    HelpEntry::new(
        '\u{10}',
        "\tоставити ⟨a:малъ:гласъ:acc⟩ ⟨n:гласъ:acc⟩",
        true,
        Information,
    ),
    HelpEntry::new(
        '\u{1b}',
        "\tоставити ⟨n:заповѣдь:acc⟩, ^[ ѥстъ знамениѥ изити",
        true,
        System,
    ),
    HelpEntry::new('S', "\tоставити ⟨n:дѣло:acc⟩", true, System),
    HelpEntry::new('Q', "\tизити", true, System),
    HelpEntry::new('!', "\tраздѣлити заповѣдь", true, System),
    HelpEntry::action(
        'F',
        "<пѫть>\tнапасти сѧ ѥгда къто не ⟨v3:оумьрѣти⟩",
        Combat,
        "напасти сѧ до ⟨n:съмрьть:gen⟩ <пѫть>",
        99,
        Urgent,
    ),
    HelpEntry::new(
        'v',
        "\tоузьрѣти ⟨n:образъ:acc⟩, образъ, число ⟨n:пещера:gen⟩",
        true,
        Information,
    ),
];
