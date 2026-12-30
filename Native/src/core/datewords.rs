//! Quick add in the interface language: "zajtra", "morgen", "next friday" in
//! 24 languages besides English, for dates ("pozajtra", "o 3 dni",
//! "24. decembra") and repeats ("každý pondelok", "alle 2 Wochen").
//!
//! Each language is a small word list. The English phrases keep working in
//! every language; these are tried after them.

use super::model::{Frequency, RecurrenceRule, Unit};
use chrono::{Datelike, Duration, Months, NaiveDate, Weekday};
use regex::{Captures, Regex};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::LazyLock;

/// One language's words. Every text is a regular-expression alternation
/// (`"dnes|dneska"`), matched without regard to case. An empty text means
/// the language has no such word.
pub struct Lexicon {
    pub code: &'static str,
    /// Words stand apart with spaces, so they match only as whole words.
    /// Japanese, Chinese and Korean attach words to each other.
    pub spaced: bool,
    pub today: &'static str,
    pub tomorrow: &'static str,
    pub after_tomorrow: &'static str,
    pub yesterday: &'static str,
    /// Monday first.
    pub weekdays: [&'static str; 7],
    /// Words that may come before a weekday and mean nothing more: "v", "am".
    pub on: &'static str,
    /// Before a weekday: the next one, not today's. "budúci", "nächsten".
    pub next: &'static str,
    /// The same after a weekday: "lundi prochain".
    pub next_after: &'static str,
    /// "next Monday" means Monday of next week (来週の月曜日), not the
    /// coming Monday.
    pub next_is_next_week: bool,
    pub next_week: &'static str,
    pub next_month: &'static str,
    pub next_year: &'static str,
    /// "in 3 days": `{n}` is the number and `{u}` the unit.
    pub in_n: &'static str,
    /// Hours, days, weeks, months, years.
    pub units: [&'static str; 5],
    /// January first.
    pub months: [&'static str; 12],
    /// A day of a month: `{d}` is the day, `{m}` the month's name and `{mn}`
    /// its number.
    pub date: &'static str,
    /// "every 3 days": `{n}` and `{u}`.
    pub every_n: &'static str,
    /// Units in `every_n`, when they differ from `units`.
    pub every_units: Option<[&'static str; 5]>,
    /// "every Monday": `{wd}`.
    pub every_weekday: &'static str,
    pub workdays: &'static str,
    pub hourly: &'static str,
    pub daily: &'static str,
    pub weekly: &'static str,
    pub monthly: &'static str,
    pub yearly: &'static str,
}

const NO_UNITS: Option<[&str; 5]> = None;

pub static LEXICONS: &[Lexicon] = &[
    Lexicon {
        code: "sk",
        spaced: true,
        today: "dnes|dneska",
        tomorrow: "zajtra",
        after_tomorrow: "pozajtra",
        yesterday: "včera",
        weekdays: [
            "pondelok|pondelka",
            "utorok|utorka",
            "streda|stredu|stredy",
            "štvrtok|štvrtka",
            "piatok|piatka",
            "sobota|sobotu|soboty",
            "nedeľa|nedeľu|nedele",
        ],
        on: "v|vo|na|tento|túto|toto",
        next: "budúci|budúcu|budúca|budúce|ďalší|ďalšiu|na budúci|na budúcu",
        next_after: "",
        next_is_next_week: false,
        next_week: "budúci týždeň|na budúci týždeň|o týždeň",
        next_month: "budúci mesiac|na budúci mesiac|o mesiac",
        next_year: "budúci rok|na budúci rok|o rok",
        in_n: r"(?:o|za)\s+{n}\s+{u}",
        units: [
            "hodín|hodiny|hodinu|hodina",
            "dní|dni|deň|dňa",
            "týždňov|týždne|týždeň|týždňa",
            "mesiacov|mesiace|mesiac|mesiaca",
            "rokov|roky|rok|roka",
        ],
        months: [
            "január|januára",
            "február|februára",
            "marec|marca",
            "apríl|apríla",
            "máj|mája",
            "jún|júna",
            "júl|júla",
            "august|augusta",
            "september|septembra",
            "október|októbra",
            "november|novembra",
            "december|decembra",
        ],
        date: r"{d}\.?\s*{m}",
        every_n: r"každ\w*\s+{n}\.?\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"každ\w*\s+{wd}",
        workdays: "každý pracovný deň|v pracovné dni|cez pracovné dni|pracovné dni",
        hourly: "každú hodinu",
        daily: "denne|každý deň|každodenne",
        weekly: "týždenne|každý týždeň",
        monthly: "mesačne|každý mesiac",
        yearly: "ročne|každý rok",
    },
    Lexicon {
        code: "cs",
        spaced: true,
        today: "dnes|dneska",
        tomorrow: "zítra",
        after_tomorrow: "pozítří",
        yesterday: "včera",
        weekdays: [
            "pondělí",
            "úterý",
            "středa|středu|středy",
            "čtvrtek|čtvrtka",
            "pátek|pátku",
            "sobota|sobotu|soboty",
            "neděle|neděli",
        ],
        on: "v|ve|na|tento|tuto|toto",
        next: "příští|další|na příští",
        next_after: "",
        next_is_next_week: false,
        next_week: "příští týden|na příští týden|za týden",
        next_month: "příští měsíc|za měsíc",
        next_year: "příští rok|za rok",
        in_n: r"za\s+{n}\s+{u}",
        units: [
            "hodin|hodiny|hodinu|hodina",
            "dní|dnů|dny|den",
            "týdnů|týdny|týden",
            "měsíců|měsíce|měsíc",
            "let|roky|rok",
        ],
        months: [
            "leden|ledna",
            "únor|února",
            "březen|března",
            "duben|dubna",
            "květen|května",
            "červen|června",
            "červenec|července",
            "srpen|srpna",
            "září",
            "říjen|října",
            "listopad|listopadu",
            "prosinec|prosince",
        ],
        date: r"{d}\.?\s*{m}",
        every_n: r"každ\w*\s+{n}\.?\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"každ\w*\s+{wd}",
        workdays: "každý pracovní den|v pracovní dny|pracovní dny",
        hourly: "každou hodinu",
        daily: "denně|každý den|každodenně",
        weekly: "týdně|každý týden",
        monthly: "měsíčně|každý měsíc",
        yearly: "ročně|každý rok",
    },
    Lexicon {
        code: "pl",
        spaced: true,
        today: "dzisiaj|dziś",
        tomorrow: "jutro",
        after_tomorrow: "pojutrze",
        yesterday: "wczoraj",
        weekdays: [
            "poniedziałek|poniedziałki",
            "wtorek|wtorki",
            "środa|środę|środy",
            "czwartek|czwartki",
            "piątek|piątki",
            "sobota|sobotę|soboty",
            "niedziela|niedzielę|niedziele",
        ],
        on: "w|we|ten|tę",
        next: "w przyszły|w przyszłą|przyszły|przyszłą|w następny|w następną|następny|następną",
        next_after: "",
        next_is_next_week: false,
        next_week: "w przyszłym tygodniu|przyszły tydzień|za tydzień",
        next_month: "w przyszłym miesiącu|przyszły miesiąc|za miesiąc",
        next_year: "w przyszłym roku|przyszły rok|za rok",
        in_n: r"za\s+{n}\s+{u}",
        units: [
            "godzin|godziny|godzinę|godzina",
            "dni|dzień",
            "tygodni|tygodnie|tydzień",
            "miesięcy|miesiące|miesiąc",
            "lat|lata|rok",
        ],
        months: [
            "styczeń|stycznia",
            "luty|lutego",
            "marzec|marca",
            "kwiecień|kwietnia",
            "maj|maja",
            "czerwiec|czerwca",
            "lipiec|lipca",
            "sierpień|sierpnia",
            "wrzesień|września",
            "październik|października",
            "listopad|listopada",
            "grudzień|grudnia",
        ],
        date: r"{d}\.?\s*{m}",
        every_n: r"co\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"(?:w każdy|w każdą|każdy|każdą|co)\s+{wd}",
        workdays: "w dni robocze|w dni powszednie|każdego dnia roboczego|dni robocze",
        hourly: "co godzinę",
        daily: "codziennie|co dzień|każdego dnia",
        weekly: "co tydzień|co tydzien|cotygodniowo|każdego tygodnia",
        monthly: "co miesiąc|comiesięcznie|każdego miesiąca",
        yearly: "co rok|corocznie|każdego roku",
    },
    Lexicon {
        code: "ru",
        spaced: true,
        today: "сегодня",
        tomorrow: "завтра",
        after_tomorrow: "послезавтра",
        yesterday: "вчера",
        weekdays: [
            "понедельник|понедельникам",
            "вторник|вторникам",
            "среда|среду|средам",
            "четверг|четвергам",
            "пятница|пятницу|пятницам",
            "суббота|субботу|субботам",
            "воскресенье|воскресеньям",
        ],
        on: "в|во|эту|этот|это",
        next: "в следующий|в следующую|в следующее|следующий|следующую|следующее",
        next_after: "",
        next_is_next_week: false,
        next_week: "на следующей неделе|на будущей неделе|следующая неделя|через неделю",
        next_month: "в следующем месяце|в будущем месяце|через месяц",
        next_year: "в следующем году|в будущем году|через год",
        in_n: r"через\s+{n}\s+{u}",
        units: [
            "часов|часа|час",
            "дней|дня|день",
            "недель|недели|неделю",
            "месяцев|месяца|месяц",
            "лет|года|год",
        ],
        months: [
            "январь|января",
            "февраль|февраля",
            "март|марта",
            "апрель|апреля",
            "май|мая",
            "июнь|июня",
            "июль|июля",
            "август|августа",
            "сентябрь|сентября",
            "октябрь|октября",
            "ноябрь|ноября",
            "декабрь|декабря",
        ],
        date: r"{d}\s*{m}",
        every_n: r"(?:кажд\w*|раз в)\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"(?:каждый|каждую|каждое|по)\s+{wd}",
        workdays: "по будням|в будни|по рабочим дням|каждый будний день|каждый рабочий день",
        hourly: "ежечасно|каждый час",
        daily: "ежедневно|каждый день",
        weekly: "еженедельно|каждую неделю",
        monthly: "ежемесячно|каждый месяц",
        yearly: "ежегодно|каждый год",
    },
    Lexicon {
        code: "uk",
        spaced: true,
        today: "сьогодні",
        tomorrow: "завтра",
        after_tomorrow: "післязавтра",
        yesterday: "вчора|учора",
        weekdays: [
            "понеділок|понеділка|понеділкам",
            "вівторок|вівторка|вівторкам",
            "середа|середу|середи|середам",
            "четвер|четверга|четвергам",
            "п['’ʼ]ятниця|п['’ʼ]ятницю|п['’ʼ]ятниці|п['’ʼ]ятницям",
            "субота|суботу|суботи|суботам",
            "неділя|неділю|неділі|неділям",
        ],
        on: "в|у|во|цей|цю|це",
        next: "наступного|наступної|наступний|наступну|в наступний|у наступну|в наступну",
        next_after: "",
        next_is_next_week: false,
        next_week: "наступного тижня|на наступному тижні|за тиждень",
        next_month: "наступного місяця|за місяць",
        next_year: "наступного року|за рік",
        in_n: r"(?:через|за)\s+{n}\s+{u}",
        units: [
            "годин|години|годину|година",
            "днів|дні|день",
            "тижнів|тижні|тиждень",
            "місяців|місяці|місяць",
            "років|роки|рік",
        ],
        months: [
            "січень|січня",
            "лютий|лютого",
            "березень|березня",
            "квітень|квітня",
            "травень|травня",
            "червень|червня",
            "липень|липня",
            "серпень|серпня",
            "вересень|вересня",
            "жовтень|жовтня",
            "листопад|листопада",
            "грудень|грудня",
        ],
        date: r"{d}\s*{m}",
        every_n: r"кожн\w*\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"(?:кожного|кожної|кожен|кожну|по)\s+{wd}",
        workdays: "по буднях|у будні|в будні|робочими днями|кожного робочого дня|щобудня",
        hourly: "щогодини|кожну годину|кожної години",
        daily: "щодня|щоденно|кожен день|кожного дня",
        weekly: "щотижня|щотижнево|кожного тижня|кожен тиждень",
        monthly: "щомісяця|щомісячно|кожного місяця|кожен місяць",
        yearly: "щороку|щорічно|кожного року|кожен рік",
    },
    Lexicon {
        code: "de",
        spaced: true,
        today: "heute",
        tomorrow: "morgen",
        after_tomorrow: "übermorgen",
        yesterday: "gestern",
        weekdays: [
            "montag",
            "dienstag",
            "mittwoch",
            "donnerstag",
            "freitag",
            "samstag|sonnabend",
            "sonntag",
        ],
        on: "am|an|diesen|diesem",
        next: "nächsten|nächster|nächstem|kommenden|kommender|kommendem",
        next_after: "",
        next_is_next_week: false,
        next_week: "nächste woche|kommende woche|in einer woche",
        next_month: "nächsten monat|nächster monat|kommenden monat|in einem monat",
        next_year: "nächstes jahr|kommendes jahr|in einem jahr",
        in_n: r"in\s+{n}\s+{u}",
        units: [
            "stunden|stunde|std",
            "tagen|tage|tag",
            "wochen|woche",
            "monaten|monate|monat",
            "jahren|jahre|jahr",
        ],
        months: [
            "januar|jänner",
            "februar|feber",
            "märz",
            "april",
            "mai",
            "juni",
            "juli",
            "august",
            "september",
            "oktober",
            "november",
            "dezember",
        ],
        date: r"{d}\.?\s*{m}",
        every_n: r"alle\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"(?:jeden|jedem|immer)\s+{wd}",
        workdays: "werktags|an werktagen|jeden werktag|wochentags",
        hourly: "stündlich|jede stunde",
        daily: "täglich|jeden tag",
        weekly: "wöchentlich|jede woche",
        monthly: "monatlich|jeden monat",
        yearly: "jährlich|jedes jahr",
    },
    Lexicon {
        code: "nl",
        spaced: true,
        today: "vandaag",
        tomorrow: "morgen",
        after_tomorrow: "overmorgen",
        yesterday: "gisteren",
        weekdays: [
            "maandag",
            "dinsdag",
            "woensdag",
            "donderdag",
            "vrijdag",
            "zaterdag",
            "zondag",
        ],
        on: "op|deze",
        next: "volgende|komende|aanstaande",
        next_after: "",
        next_is_next_week: false,
        next_week: "volgende week|komende week",
        next_month: "volgende maand|komende maand",
        next_year: "volgend jaar|komend jaar",
        in_n: r"(?:over|binnen)\s+{n}\s+{u}",
        units: [
            "uren|uur",
            "dagen|dag",
            "weken|week",
            "maanden|maand",
            "jaren|jaar",
        ],
        months: [
            "januari",
            "februari",
            "maart",
            "april",
            "mei",
            "juni",
            "juli",
            "augustus",
            "september",
            "oktober",
            "november",
            "december",
        ],
        date: r"{d}\s+{m}",
        every_n: r"(?:elke|iedere|om de)\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"(?:elke|iedere)\s+{wd}",
        workdays: "elke werkdag|op werkdagen|doordeweeks|werkdagen",
        hourly: "elk uur|ieder uur",
        daily: "dagelijks|elke dag|iedere dag",
        weekly: "wekelijks|elke week|iedere week",
        monthly: "maandelijks|elke maand|iedere maand",
        yearly: "jaarlijks|elk jaar|ieder jaar",
    },
    Lexicon {
        code: "sv",
        spaced: true,
        today: "idag|i dag",
        tomorrow: "imorgon|i morgon",
        after_tomorrow: "i övermorgon|övermorgon",
        yesterday: "igår|i går",
        weekdays: [
            "måndag", "tisdag", "onsdag", "torsdag", "fredag", "lördag", "söndag",
        ],
        on: "på|nu på",
        next: "nästa|kommande",
        next_after: "",
        next_is_next_week: false,
        next_week: "nästa vecka",
        next_month: "nästa månad",
        next_year: "nästa år",
        in_n: r"om\s+{n}\s+{u}",
        units: [
            "timmar|timme",
            "dagar|dag",
            "veckor|vecka",
            "månader|månad",
            "år",
        ],
        months: [
            "januari",
            "februari",
            "mars",
            "april",
            "maj",
            "juni",
            "juli",
            "augusti",
            "september",
            "oktober",
            "november",
            "december",
        ],
        date: r"{d}\s+{m}",
        every_n: r"var\s+{n}(?::[ae])?\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"(?:varje|alla)\s+{wd}(?:ar)?",
        workdays: "varje vardag|på vardagar|vardagar",
        hourly: "varje timme",
        daily: "dagligen|varje dag",
        weekly: "varje vecka|veckovis",
        monthly: "varje månad|månadsvis",
        yearly: "varje år|årligen",
    },
    Lexicon {
        code: "es",
        spaced: true,
        today: "hoy",
        tomorrow: "mañana",
        after_tomorrow: "pasado mañana",
        yesterday: "ayer",
        weekdays: [
            "lunes",
            "martes",
            "miércoles|miercoles",
            "jueves",
            "viernes",
            "sábado|sabado",
            "domingo",
        ],
        on: "el|este",
        next: "el próximo|el proximo|próximo|proximo|el siguiente",
        next_after: "que viene",
        next_is_next_week: false,
        next_week: "la próxima semana|la semana que viene|próxima semana|la proxima semana",
        next_month: "el próximo mes|el mes que viene|próximo mes",
        next_year: "el próximo año|el año que viene|próximo año",
        in_n: r"(?:en|dentro de)\s+{n}\s+{u}",
        units: [
            "horas|hora",
            "días|dias|día|dia",
            "semanas|semana",
            "meses|mes",
            "años|año",
        ],
        months: [
            "enero",
            "febrero",
            "marzo",
            "abril",
            "mayo",
            "junio",
            "julio",
            "agosto",
            "septiembre|setiembre",
            "octubre",
            "noviembre",
            "diciembre",
        ],
        date: r"{d}\s+(?:de\s+)?{m}",
        every_n: r"cada\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"(?:cada|todos los)\s+{wd}",
        workdays: "cada día laborable|días laborables|dias laborables|entre semana",
        hourly: "cada hora",
        daily: "diariamente|cada día|cada dia|todos los días|todos los dias",
        weekly: "semanalmente|cada semana|todas las semanas",
        monthly: "mensualmente|cada mes|todos los meses",
        yearly: "anualmente|cada año|todos los años",
    },
    Lexicon {
        code: "pt-BR",
        spaced: true,
        today: "hoje",
        tomorrow: "amanhã|amanha",
        after_tomorrow: "depois de amanhã|depois de amanha",
        yesterday: "ontem",
        weekdays: [
            "segunda-feira|segunda",
            "terça-feira|terça|terca",
            "quarta-feira|quarta",
            "quinta-feira|quinta",
            "sexta-feira|sexta",
            "sábado|sabado",
            "domingo",
        ],
        on: "na|no|nesta|neste",
        next: "na próxima|no próximo|próxima|próximo|proxima|proximo",
        next_after: "que vem",
        next_is_next_week: false,
        next_week: "semana que vem|próxima semana|proxima semana",
        next_month: "mês que vem|mes que vem|próximo mês",
        next_year: "ano que vem|próximo ano",
        in_n: r"(?:em|daqui a)\s+{n}\s+{u}",
        units: [
            "horas|hora",
            "dias|dia",
            "semanas|semana",
            "meses|mês|mes",
            "anos|ano",
        ],
        months: [
            "janeiro",
            "fevereiro",
            "março|marco",
            "abril",
            "maio",
            "junho",
            "julho",
            "agosto",
            "setembro",
            "outubro",
            "novembro",
            "dezembro",
        ],
        date: r"{d}\s+(?:de\s+)?{m}",
        every_n: r"(?:a\s+)?cada\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"(?:todas as|todos os|toda|todo|cada)\s+{wd}s?",
        workdays: "todo dia útil|em dias úteis|dias úteis|dias uteis",
        hourly: "a cada hora|toda hora",
        daily: "diariamente|todo dia|todos os dias",
        weekly: "semanalmente|toda semana|todas as semanas",
        monthly: "mensalmente|todo mês|todo mes|todos os meses",
        yearly: "anualmente|todo ano|todos os anos",
    },
    Lexicon {
        code: "fr",
        spaced: true,
        today: "aujourd['’]hui",
        tomorrow: "demain",
        after_tomorrow: "après-demain|après demain|apres-demain",
        yesterday: "hier",
        weekdays: [
            "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
        ],
        on: "le|ce",
        next: "",
        next_after: "prochain",
        next_is_next_week: false,
        next_week: "la semaine prochaine|semaine prochaine|dans une semaine",
        next_month: "le mois prochain|mois prochain|dans un mois",
        next_year: "l['’]année prochaine|année prochaine|dans un an",
        in_n: r"dans\s+{n}\s+{u}",
        units: [
            "heures|heure",
            "jours|jour",
            "semaines|semaine",
            "mois",
            "années|année|ans|an",
        ],
        months: [
            "janvier",
            "février|fevrier",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août|aout",
            "septembre",
            "octobre",
            "novembre",
            "décembre|decembre",
        ],
        date: r"{d}(?:er)?\s+{m}",
        every_n: r"(?:tous|toutes) les\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"(?:tous les|chaque)\s+{wd}s?",
        workdays: "chaque jour ouvré|les jours ouvrés|jours ouvrés|jours ouvrables|en semaine",
        hourly: "toutes les heures|chaque heure",
        daily: "tous les jours|chaque jour|quotidiennement",
        weekly: "chaque semaine|toutes les semaines|hebdomadaire",
        monthly: "chaque mois|tous les mois|mensuellement",
        yearly: "chaque année|tous les ans|annuellement",
    },
    Lexicon {
        code: "it",
        spaced: true,
        today: "oggi",
        tomorrow: "domani",
        after_tomorrow: "dopodomani",
        yesterday: "ieri",
        weekdays: [
            "lunedì|lunedi",
            "martedì|martedi",
            "mercoledì|mercoledi",
            "giovedì|giovedi",
            "venerdì|venerdi",
            "sabato",
            "domenica",
        ],
        on: "il|la|questo|questa",
        next: "il prossimo|la prossima|prossimo|prossima",
        next_after: "prossimo|prossima",
        next_is_next_week: false,
        next_week: "la prossima settimana|prossima settimana|settimana prossima",
        next_month: "il prossimo mese|prossimo mese|mese prossimo",
        next_year: "l['’]anno prossimo|il prossimo anno|anno prossimo|prossimo anno",
        in_n: r"(?:tra|fra)\s+{n}\s+{u}",
        units: [
            "ore|ora",
            "giorni|giorno",
            "settimane|settimana",
            "mesi|mese",
            "anni|anno",
        ],
        months: [
            "gennaio",
            "febbraio",
            "marzo",
            "aprile",
            "maggio",
            "giugno",
            "luglio",
            "agosto",
            "settembre",
            "ottobre",
            "novembre",
            "dicembre",
        ],
        date: r"{d}\s+{m}",
        every_n: r"ogni\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"ogni\s+{wd}",
        workdays: "ogni giorno feriale|nei giorni feriali|giorni feriali|giorni lavorativi",
        hourly: "ogni ora",
        daily: "ogni giorno|tutti i giorni|quotidianamente",
        weekly: "ogni settimana|settimanalmente",
        monthly: "ogni mese|mensilmente",
        yearly: "ogni anno|annualmente",
    },
    Lexicon {
        code: "ro",
        spaced: true,
        today: "astăzi|astazi|azi",
        tomorrow: "mâine|maine",
        after_tomorrow: "poimâine|poimaine",
        yesterday: "ieri",
        weekdays: [
            "lunea|luni",
            "marțea|marți|marti|marţi",
            "miercurea|miercuri",
            "joia|joi",
            "vinerea|vineri",
            "sâmbăta|sâmbătă|sambata",
            "duminica|duminică",
        ],
        on: "pe|în|in",
        next: "",
        next_after: "viitoare|viitor|următoare|urmatoare",
        next_is_next_week: false,
        next_week: "săptămâna viitoare|saptamana viitoare",
        next_month: "luna viitoare",
        next_year: "anul viitor",
        in_n: r"(?:în|in|peste)\s+{n}\s+{u}",
        units: [
            "ore|oră|ora",
            "zile|zi",
            "săptămâni|săptămână|saptamani|saptamana",
            "luni|lună|luna",
            "ani|an",
        ],
        months: [
            "ianuarie",
            "februarie",
            "martie",
            "aprilie",
            "mai",
            "iunie",
            "iulie",
            "august",
            "septembrie",
            "octombrie",
            "noiembrie",
            "decembrie",
        ],
        date: r"{d}\s+{m}",
        every_n: r"(?:la\s+)?fiecare\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"(?:în fiecare|in fiecare|fiecare)\s+{wd}",
        workdays: "în fiecare zi lucrătoare|în zilele lucrătoare|zilele lucrătoare|zile lucrătoare",
        hourly: "în fiecare oră|la fiecare oră|fiecare oră",
        daily: "zilnic|în fiecare zi|in fiecare zi|fiecare zi",
        weekly: "săptămânal|saptamanal|în fiecare săptămână|fiecare săptămână",
        monthly: "lunar|în fiecare lună|fiecare lună",
        yearly: "anual|în fiecare an|fiecare an",
    },
    Lexicon {
        code: "hu",
        spaced: true,
        today: "ma",
        tomorrow: "holnap",
        after_tomorrow: "holnapután",
        yesterday: "tegnap",
        weekdays: [
            "hétfőn|hétfő",
            "kedden|kedd",
            "szerdán|szerda",
            "csütörtökön|csütörtök",
            "pénteken|péntek",
            "szombaton|szombat",
            "vasárnap",
        ],
        on: "",
        next: "jövő|következő|a jövő",
        next_after: "",
        next_is_next_week: false,
        next_week: "jövő héten|a jövő héten|jövő hét|egy hét múlva",
        next_month: "jövő hónapban|jövő hónap|egy hónap múlva",
        next_year: "jövőre|jövő évben|jövő év",
        in_n: r"{n}\s+{u}\s+múlva",
        units: ["óra", "nap", "hét", "hónap", "év"],
        months: [
            "január",
            "február",
            "március",
            "április",
            "május",
            "június",
            "július",
            "augusztus",
            "szeptember",
            "október",
            "november",
            "december",
        ],
        date: r"{m}\s+{d}\.?(?:-?(?:án|én|jén|ján|ei|ai|i))?",
        every_n: r"(?:minden\s+)?{n}\s*{u}",
        every_units: Some([
            "óránként",
            "naponta|naponként",
            "hetente|hetenként",
            "havonta|havonként",
            "évente|évenként",
        ]),
        every_weekday: r"minden\s+{wd}",
        workdays: "minden munkanap|munkanapokon|hétköznaponként|hétköznap",
        hourly: "óránként|minden órában",
        daily: "naponta|naponként|minden nap|mindennap",
        weekly: "hetente|hetenként|minden héten",
        monthly: "havonta|havonként|minden hónapban",
        yearly: "évente|évenként|minden évben",
    },
    Lexicon {
        code: "tr",
        spaced: true,
        today: "bugün",
        tomorrow: "yarın|yarin",
        after_tomorrow: "öbür gün|ertesi gün",
        yesterday: "dün",
        weekdays: [
            "pazartesi",
            "salı|sali",
            "çarşamba|carsamba",
            "perşembe|persembe",
            "cuma",
            "cumartesi",
            "pazar",
        ],
        on: "bu",
        next: "gelecek|önümüzdeki|haftaya",
        next_after: "",
        next_is_next_week: false,
        next_week: "gelecek hafta|önümüzdeki hafta",
        next_month: "gelecek ay|önümüzdeki ay",
        next_year: "gelecek yıl|önümüzdeki yıl|seneye",
        in_n: r"{n}\s+{u}\s+sonra",
        units: ["saat", "gün", "hafta", "ay", "yıl|sene"],
        months: [
            "ocak", "şubat", "mart", "nisan", "mayıs", "haziran", "temmuz", "ağustos", "eylül",
            "ekim", "kasım", "aralık",
        ],
        date: r"{d}\s+{m}",
        every_n: r"her\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"her\s+{wd}",
        workdays: "her iş günü|iş günleri|hafta içi",
        hourly: "her saat|saatlik",
        daily: "her gün|hergün|günlük",
        weekly: "her hafta|haftalık",
        monthly: "her ay|aylık",
        yearly: "her yıl|her sene|yıllık",
    },
    Lexicon {
        code: "id",
        spaced: true,
        today: "hari ini",
        tomorrow: "besok",
        after_tomorrow: "lusa",
        yesterday: "kemarin",
        weekdays: [
            "senin",
            "selasa",
            "rabu",
            "kamis",
            "jumat|jum'at",
            "sabtu",
            "minggu",
        ],
        on: "hari|pada hari|pada",
        next: "",
        next_after: "depan",
        next_is_next_week: false,
        next_week: "minggu depan|pekan depan",
        next_month: "bulan depan",
        next_year: "tahun depan",
        in_n: r"dalam\s+{n}\s+{u}(?:\s+lagi)?",
        units: ["jam", "hari", "minggu|pekan", "bulan", "tahun"],
        months: [
            "januari",
            "februari",
            "maret",
            "april",
            "mei",
            "juni",
            "juli",
            "agustus",
            "september",
            "oktober",
            "november",
            "desember",
        ],
        date: r"{d}\s+{m}",
        every_n: r"(?:setiap|tiap)\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"(?:setiap|tiap)\s+hari\s+{wd}",
        workdays: "setiap hari kerja|hari kerja",
        hourly: "setiap jam|tiap jam",
        daily: "setiap hari|tiap hari|harian",
        weekly: "setiap minggu|tiap minggu|setiap pekan|mingguan",
        monthly: "setiap bulan|tiap bulan|bulanan",
        yearly: "setiap tahun|tiap tahun|tahunan",
    },
    Lexicon {
        code: "vi",
        spaced: true,
        today: "hôm nay",
        tomorrow: "ngày mai",
        after_tomorrow: "ngày kia|ngày mốt",
        yesterday: "hôm qua",
        weekdays: [
            "thứ hai|thứ 2",
            "thứ ba|thứ 3",
            "thứ tư|thứ 4",
            "thứ năm|thứ 5",
            "thứ sáu|thứ 6",
            "thứ bảy|thứ 7",
            "chủ nhật",
        ],
        on: "vào",
        next: "",
        next_after: "tuần sau|tuần tới|tới",
        next_is_next_week: false,
        next_week: "tuần sau|tuần tới",
        next_month: "tháng sau|tháng tới",
        next_year: "năm sau|năm tới|sang năm",
        in_n: r"(?:trong|sau)\s+{n}\s+{u}(?:\s+nữa)?",
        units: ["giờ|tiếng", "ngày", "tuần", "tháng", "năm"],
        months: [
            "tháng một|tháng giêng|tháng 1",
            "tháng hai|tháng 2",
            "tháng ba|tháng 3",
            "tháng tư|tháng 4",
            "tháng năm|tháng 5",
            "tháng sáu|tháng 6",
            "tháng bảy|tháng 7",
            "tháng tám|tháng 8",
            "tháng chín|tháng 9",
            // "tháng mười" alone would also match the start of November.
            "tháng 10",
            "tháng mười một|tháng 11",
            "tháng mười hai|tháng chạp|tháng 12",
        ],
        date: r"(?:ngày\s+)?{d}\s+{m}",
        every_n: r"(?:mỗi|cứ)\s+{n}\s+{u}(?:\s+một lần)?",
        every_units: NO_UNITS,
        every_weekday: r"(?:mỗi|hàng|các)\s+{wd}",
        workdays: "mỗi ngày làm việc|các ngày làm việc|ngày làm việc|ngày thường",
        hourly: "mỗi giờ|hàng giờ",
        daily: "hàng ngày|hằng ngày|mỗi ngày",
        weekly: "hàng tuần|hằng tuần|mỗi tuần",
        monthly: "hàng tháng|hằng tháng|mỗi tháng",
        yearly: "hàng năm|hằng năm|mỗi năm",
    },
    Lexicon {
        code: "he",
        spaced: true,
        today: "היום",
        tomorrow: "ל?מחר",
        after_tomorrow: "ל?מחרתיים",
        yesterday: "אתמול",
        weekdays: [
            "ב?יום שני",
            "ב?יום שלישי",
            "ב?יום רביעי",
            "ב?יום חמישי",
            "ב?יום שישי",
            "ב?שבת",
            "ב?יום ראשון",
        ],
        on: "",
        next: "",
        next_after: "הבא|הקרוב|הבאה|הקרובה",
        next_is_next_week: false,
        next_week: "בשבוע הבא|שבוע הבא|בעוד שבוע",
        next_month: "בחודש הבא|חודש הבא|בעוד חודש",
        next_year: "בשנה הבאה|שנה הבאה|בעוד שנה",
        in_n: r"בעוד\s+{n}\s+{u}",
        units: [
            "שעות|שעה",
            "ימים|יום",
            "שבועות|שבוע",
            "חודשים|חודש",
            "שנים|שנה",
        ],
        months: [
            "ינואר",
            "פברואר",
            "מרץ|מרס",
            "אפריל",
            "מאי",
            "יוני",
            "יולי",
            "אוגוסט",
            "ספטמבר",
            "אוקטובר",
            "נובמבר",
            "דצמבר",
        ],
        date: r"{d}\s+[בל]?{m}",
        every_n: r"כל\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"(?:כל|מדי)\s+{wd}",
        workdays: "בימי חול|ימי חול|בימי עבודה|כל יום חול",
        hourly: "כל שעה",
        daily: "כל יום|מדי יום|יומי",
        weekly: "כל שבוע|מדי שבוע|שבועי",
        monthly: "כל חודש|מדי חודש|חודשי",
        yearly: "כל שנה|מדי שנה|שנתי",
    },
    Lexicon {
        code: "ar",
        spaced: true,
        today: "اليوم",
        tomorrow: "غدًا|غداً|غدا|بكرة",
        after_tomorrow: "بعد الغد|بعد غد",
        yesterday: "أمس|امس|البارحة",
        weekdays: [
            "الإثنين|الاثنين",
            "الثلاثاء",
            "الأربعاء|الاربعاء",
            "الخميس",
            "الجمعة",
            "السبت",
            "الأحد|الاحد",
        ],
        on: "يوم|في|في يوم",
        next: "",
        next_after: "القادم|المقبل",
        next_is_next_week: false,
        next_week: "الأسبوع القادم|الاسبوع القادم|الأسبوع المقبل|الاسبوع المقبل",
        next_month: "الشهر القادم|الشهر المقبل",
        next_year: "السنة القادمة|العام القادم|العام المقبل|السنة المقبلة",
        in_n: r"(?:بعد|خلال)\s+{n}\s+{u}",
        units: [
            "ساعات|ساعة",
            "أيام|ايام|يوم",
            "أسابيع|اسابيع|أسبوع|اسبوع",
            "أشهر|اشهر|شهور|شهر",
            "سنوات|سنة|أعوام|عام",
        ],
        months: [
            "يناير|كانون الثاني",
            "فبراير|شباط",
            "مارس|آذار",
            "أبريل|ابريل|نيسان",
            "مايو|أيار",
            "يونيو|حزيران",
            "يوليو|تموز",
            "أغسطس|اغسطس|آب",
            "سبتمبر|أيلول",
            "أكتوبر|اكتوبر|تشرين الأول",
            "نوفمبر|تشرين الثاني",
            "ديسمبر|كانون الأول",
        ],
        date: r"{d}\s+{m}",
        every_n: r"كل\s+{n}\s+{u}",
        every_units: NO_UNITS,
        every_weekday: r"كل\s+(?:يوم\s+)?{wd}",
        workdays: "كل يوم عمل|أيام العمل|ايام العمل",
        hourly: "كل ساعة",
        daily: "يوميًا|يومياً|يوميا|كل يوم",
        weekly: "أسبوعيًا|أسبوعياً|أسبوعيا|اسبوعيا|كل أسبوع|كل اسبوع",
        monthly: "شهريًا|شهرياً|شهريا|كل شهر",
        yearly: "سنويًا|سنوياً|سنويا|كل سنة|كل عام",
    },
    Lexicon {
        code: "hi",
        spaced: true,
        today: "आज",
        tomorrow: "कल",
        after_tomorrow: "परसों",
        yesterday: "",
        weekdays: [
            "सोमवार(?:\\s+को)?",
            "मंगलवार(?:\\s+को)?",
            "बुधवार(?:\\s+को)?",
            "गुरुवार(?:\\s+को)?|बृहस्पतिवार(?:\\s+को)?",
            "शुक्रवार(?:\\s+को)?",
            "शनिवार(?:\\s+को)?",
            "रविवार(?:\\s+को)?|इतवार(?:\\s+को)?",
        ],
        on: "",
        next: "अगले|अगला|अगली",
        next_after: "",
        next_is_next_week: false,
        next_week: "अगले हफ़्ते|अगले हफ्ते|अगले सप्ताह",
        next_month: "अगले महीने|अगले माह",
        next_year: "अगले साल|अगले वर्ष",
        in_n: r"{n}\s+{u}\s+(?:में|बाद)",
        units: [
            "घंटे|घंटा|घंटों",
            "दिन|दिनों",
            "हफ़्ते|हफ्ते|सप्ताह|हफ़्तों|हफ्तों",
            "महीने|महीना|महीनों|माह",
            "साल|वर्ष|सालों",
        ],
        months: [
            "जनवरी",
            "फ़रवरी|फरवरी",
            "मार्च",
            "अप्रैल",
            "मई",
            "जून",
            "जुलाई",
            "अगस्त",
            "सितंबर|सितम्बर",
            "अक्टूबर|अक्तूबर",
            "नवंबर|नवम्बर",
            "दिसंबर|दिसम्बर",
        ],
        date: r"{d}\s+{m}",
        every_n: r"हर\s+{n}\s+{u}(?:\s+में)?",
        every_units: NO_UNITS,
        every_weekday: r"हर\s+{wd}",
        workdays: "हर कार्यदिवस|कार्यदिवसों में|कार्यदिवस",
        hourly: "हर घंटे",
        daily: "रोज़ाना|रोजाना|रोज़|रोज|हर दिन|प्रतिदिन",
        weekly: "हर हफ़्ते|हर हफ्ते|हर सप्ताह|साप्ताहिक",
        monthly: "हर महीने|हर माह|मासिक",
        yearly: "हर साल|हर वर्ष|वार्षिक",
    },
    Lexicon {
        code: "ja",
        spaced: false,
        today: "今日|きょう|本日",
        tomorrow: "明日|あした|あす",
        after_tomorrow: "明後日|あさって",
        yesterday: "昨日|きのう",
        weekdays: [
            "月曜日|月曜",
            "火曜日|火曜",
            "水曜日|水曜",
            "木曜日|木曜",
            "金曜日|金曜",
            "土曜日|土曜",
            "日曜日|日曜",
        ],
        on: "今週の?",
        next: "来週の?",
        next_after: "",
        next_is_next_week: true,
        next_week: "来週",
        next_month: "来月",
        next_year: "来年",
        in_n: r"{n}\s*{u}後",
        units: ["時間", "日", "週間|週", "ヶ月|か月|カ月|ヵ月", "年"],
        months: ["", "", "", "", "", "", "", "", "", "", "", ""],
        date: r"{mn}月{d}日",
        every_n: r"{n}\s*{u}(?:ごと|おき|毎)",
        every_units: NO_UNITS,
        every_weekday: r"毎週\s*{wd}",
        workdays: "毎平日|平日",
        hourly: "毎時|1時間ごと",
        daily: "毎日",
        weekly: "毎週",
        monthly: "毎月",
        yearly: "毎年",
    },
    Lexicon {
        code: "zh-CN",
        spaced: false,
        today: "今天|今日",
        tomorrow: "明天|明日",
        after_tomorrow: "后天",
        yesterday: "昨天",
        weekdays: [
            "周一|星期一|礼拜一",
            "周二|星期二|礼拜二",
            "周三|星期三|礼拜三",
            "周四|星期四|礼拜四",
            "周五|星期五|礼拜五",
            "周六|星期六|礼拜六",
            "周日|周天|星期日|星期天|礼拜日|礼拜天",
        ],
        on: "这个?|本",
        next: "下个?",
        next_after: "",
        next_is_next_week: true,
        next_week: "下周|下星期|下个星期|下礼拜",
        next_month: "下个月|下月",
        next_year: "明年",
        in_n: r"{n}\s*{u}(?:以?后|之后)",
        units: ["个?小时", "天", "周|个?星期|个?礼拜", "个月", "年"],
        months: ["", "", "", "", "", "", "", "", "", "", "", ""],
        date: r"{mn}月{d}[日号]",
        every_n: r"每隔?\s*{n}\s*{u}",
        every_units: NO_UNITS,
        every_weekday: r"每个?{wd}",
        workdays: "每个工作日|工作日",
        hourly: "每小时|每个小时",
        daily: "每天|每日",
        weekly: "每周|每星期|每个星期",
        monthly: "每个月|每月",
        yearly: "每年",
    },
    Lexicon {
        code: "zh-TW",
        spaced: false,
        today: "今天|今日",
        tomorrow: "明天|明日",
        after_tomorrow: "後天",
        yesterday: "昨天",
        weekdays: [
            "週一|周一|星期一|禮拜一",
            "週二|周二|星期二|禮拜二",
            "週三|周三|星期三|禮拜三",
            "週四|周四|星期四|禮拜四",
            "週五|周五|星期五|禮拜五",
            "週六|周六|星期六|禮拜六",
            "週日|周日|週天|星期日|星期天|禮拜日|禮拜天",
        ],
        on: "這個?|本",
        next: "下個?",
        next_after: "",
        next_is_next_week: true,
        next_week: "下週|下周|下星期|下個星期|下禮拜",
        next_month: "下個月|下月",
        next_year: "明年",
        in_n: r"{n}\s*{u}(?:以?後|之後)",
        units: ["個?小時", "天", "週|周|個?星期|個?禮拜", "個月", "年"],
        months: ["", "", "", "", "", "", "", "", "", "", "", ""],
        date: r"{mn}月{d}[日號]",
        every_n: r"每隔?\s*{n}\s*{u}",
        every_units: NO_UNITS,
        every_weekday: r"每個?{wd}",
        workdays: "每個工作日|工作日|平日",
        hourly: "每小時|每個小時",
        daily: "每天|每日",
        weekly: "每週|每周|每星期|每個星期",
        monthly: "每個月|每月",
        yearly: "每年",
    },
    Lexicon {
        code: "ko",
        spaced: false,
        today: "오늘",
        tomorrow: "내일",
        after_tomorrow: "내일모레|모레",
        yesterday: "어제",
        weekdays: [
            "월요일",
            "화요일",
            "수요일",
            "목요일",
            "금요일",
            "토요일",
            "일요일",
        ],
        on: "이번\\s*주\\s*",
        next: "다음\\s*주\\s*|담주\\s*",
        next_after: "",
        next_is_next_week: true,
        next_week: "다음\\s*주|담주",
        next_month: "다음\\s*달",
        next_year: "내년",
        in_n: r"{n}\s*{u}\s*(?:후|뒤)",
        units: ["시간", "일", "주일|주", "개월|달", "년"],
        months: ["", "", "", "", "", "", "", "", "", "", "", ""],
        date: r"{mn}월\s*{d}일",
        every_n: r"{n}\s*{u}\s*마다",
        every_units: NO_UNITS,
        every_weekday: r"매주\s*{wd}",
        workdays: "매\\s*평일|평일|주중",
        hourly: "매\\s*시간",
        daily: "매일",
        weekly: "매주",
        monthly: "매월|매달",
        yearly: "매년",
    },
];

/// One language's words, ready to match.
struct Compiled {
    lex: &'static Lexicon,
    words: Option<Regex>,
    weekday: Regex,
    next_period: Option<Regex>,
    in_n: Option<Regex>,
    date: Option<Regex>,
    every_n: Option<Regex>,
    every_weekday: Option<Regex>,
    repeat_words: Option<Regex>,
}

fn named(name: &str, alternation: &str) -> Option<String> {
    (!alternation.is_empty()).then(|| format!("(?P<{name}>{alternation})"))
}

fn group(names: &[(&str, &str)]) -> String {
    let parts: Vec<String> = names.iter().filter_map(|(n, a)| named(n, a)).collect();
    format!("(?:{})", parts.join("|"))
}

fn weekday_group(lex: &Lexicon) -> String {
    let names = ["w0", "w1", "w2", "w3", "w4", "w5", "w6"];
    group(&names.iter().copied().zip(lex.weekdays).collect::<Vec<_>>())
}

fn unit_group(units: &[&'static str; 5]) -> String {
    let names = ["u0", "u1", "u2", "u3", "u4"];
    group(&names.iter().copied().zip(*units).collect::<Vec<_>>())
}

impl Compiled {
    fn new(lex: &'static Lexicon) -> Compiled {
        // Whole words where words have spaces; anywhere where they do not.
        let (b, gap) = if lex.spaced {
            (r"\b", r"\s+")
        } else {
            ("", r"\s*")
        };
        let build = |body: String| -> Option<Regex> {
            if body.is_empty() || body == "(?:)" {
                return None;
            }
            Regex::new(&format!("(?i){b}(?:{body}){b}")).ok()
        };
        let template = |t: &str| t.replace(r"\s+", gap);
        let num = r"(?P<n>\d{1,3})";
        let words = build(group(&[
            ("after", lex.after_tomorrow),
            ("tomorrow", lex.tomorrow),
            ("today", lex.today),
            ("yesterday", lex.yesterday),
        ]));
        let mut weekday = String::new();
        if !lex.next.is_empty() {
            weekday += &format!("(?P<next>{}){gap}", lex.next);
            if !lex.on.is_empty() {
                weekday = format!("(?:{weekday}|(?:{}){gap})?", lex.on);
            } else {
                weekday = format!("(?:{weekday})?");
            }
        } else if !lex.on.is_empty() {
            weekday += &format!("(?:(?:{}){gap})?", lex.on);
        }
        weekday += &weekday_group(lex);
        if !lex.next_after.is_empty() {
            weekday += &format!("(?:{gap}(?P<next_after>{}))?", lex.next_after);
        }
        let weekday = build(weekday).expect("weekday pattern");
        let next_period = build(group(&[
            ("week", lex.next_week),
            ("month", lex.next_month),
            ("year", lex.next_year),
        ]));
        let in_n = build(
            template(lex.in_n)
                .replace("{n}", num)
                .replace("{u}", &unit_group(&lex.units)),
        );
        let months = [
            "m0", "m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8", "m9", "m10", "m11",
        ];
        let month_group = group(&months.iter().copied().zip(lex.months).collect::<Vec<_>>());
        let date = build(
            template(lex.date)
                .replace("{d}", r"(?P<d>\d{1,2})")
                .replace("{mn}", r"(?P<mn>\d{1,2})")
                .replace("{m}", &month_group),
        );
        let every_units = lex.every_units.as_ref().unwrap_or(&lex.units);
        let every_n = build(
            template(lex.every_n)
                .replace("{n}", num)
                .replace("{u}", &unit_group(every_units)),
        );
        let every_weekday = build(template(lex.every_weekday).replace("{wd}", &weekday_group(lex)));
        let repeat_words = build(group(&[
            ("workdays", lex.workdays),
            ("hourly", lex.hourly),
            ("daily", lex.daily),
            ("weekly", lex.weekly),
            ("monthly", lex.monthly),
            ("yearly", lex.yearly),
        ]));
        Compiled {
            lex,
            words,
            weekday,
            next_period,
            in_n,
            date,
            every_n,
            every_weekday,
            repeat_words,
        }
    }
}

static COMPILED: LazyLock<HashMap<&'static str, Compiled>> = LazyLock::new(|| {
    LEXICONS
        .iter()
        .map(|lex| (lex.code, Compiled::new(lex)))
        .collect()
});

pub fn lexicon(code: &str) -> Option<&'static Lexicon> {
    LEXICONS.iter().find(|l| l.code == code)
}

/// A number in any script: "3", "٣", "३", "３".
fn number(text: &str) -> Option<u32> {
    let mut out: u32 = 0;
    for c in text.chars() {
        let digit = c.to_digit(10).or_else(|| {
            let c = c as u32;
            [0x0660, 0x06F0, 0x0966, 0xFF10]
                .iter()
                .find(|&&zero| (zero..zero + 10).contains(&c))
                .map(|zero| c - zero)
        })?;
        out = out.checked_mul(10)?.checked_add(digit)?;
    }
    Some(out)
}

fn which(c: &Captures, prefix: &str, count: usize) -> Option<usize> {
    (0..count).find(|i| c.name(&format!("{prefix}{i}")).is_some())
}

/// Monday first, as the lexicons list them.
fn weekday_of(index: usize) -> Weekday {
    [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ][index]
}

fn upcoming(today: NaiveDate, target: Weekday, skip_today: bool) -> NaiveDate {
    let mut add = (target.num_days_from_monday() as i64
        - today.weekday().num_days_from_monday() as i64)
        .rem_euclid(7);
    if add == 0 && skip_today {
        add = 7;
    }
    today + Duration::days(add)
}

/// The day a month and day mean: this year's, or next year's once it is past.
fn forward(today: NaiveDate, month: u32, day: u32) -> Option<NaiveDate> {
    let this = NaiveDate::from_ymd_opt(today.year(), month, day)?;
    if this >= today {
        Some(this)
    } else {
        NaiveDate::from_ymd_opt(today.year() + 1, month, day)
    }
}

/// Of several matches, the one that starts first, and the longest of those.
fn earliest<T>(
    found: impl IntoIterator<Item = Option<(Range<usize>, T)>>,
) -> Option<(Range<usize>, T)> {
    found
        .into_iter()
        .flatten()
        .min_by_key(|(r, _)| (r.start, std::cmp::Reverse(r.end)))
}

/// The first date phrase in `text` in the language `code`: where it is and
/// the day it means.
pub fn find_date(text: &str, today: NaiveDate, code: &str) -> Option<(Range<usize>, NaiveDate)> {
    let c = COMPILED.get(code)?;
    let words = c.words.as_ref().and_then(|re| {
        let m = re.captures(text)?;
        let day = if m.name("after").is_some() {
            today + Duration::days(2)
        } else if m.name("tomorrow").is_some() {
            today + Duration::days(1)
        } else if m.name("yesterday").is_some() {
            today - Duration::days(1)
        } else {
            today
        };
        Some((m.get(0)?.range(), day))
    });
    let weekday = c.weekday.captures(text).and_then(|m| {
        let target = weekday_of(which(&m, "w", 7)?);
        let next = m.name("next").is_some() || m.name("next_after").is_some();
        let day = if next && c.lex.next_is_next_week {
            let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
            monday + Duration::days(7 + target.num_days_from_monday() as i64)
        } else {
            upcoming(today, target, next)
        };
        Some((m.get(0)?.range(), day))
    });
    let period = c.next_period.as_ref().and_then(|re| {
        let m = re.captures(text)?;
        let day = if m.name("week").is_some() {
            today + Duration::days(7)
        } else if m.name("month").is_some() {
            today.checked_add_months(Months::new(1))?
        } else {
            today.checked_add_months(Months::new(12))?
        };
        Some((m.get(0)?.range(), day))
    });
    let in_n = c.in_n.as_ref().and_then(|re| {
        let m = re.captures(text)?;
        let n = number(m.name("n")?.as_str())?;
        let day = match which(&m, "u", 5)? {
            // Hours: whichever day that lands on is for the caller's time.
            0 => today,
            1 => today.checked_add_signed(Duration::days(n as i64))?,
            2 => today.checked_add_signed(Duration::weeks(n as i64))?,
            3 => today.checked_add_months(Months::new(n))?,
            _ => today.checked_add_months(Months::new(n.checked_mul(12)?))?,
        };
        Some((m.get(0)?.range(), day))
    });
    let date = c.date.as_ref().and_then(|re| {
        let m = re.captures(text)?;
        let day = number(m.name("d")?.as_str())?;
        let month = match m.name("mn") {
            Some(mn) => number(mn.as_str())?,
            None => which(&m, "m", 12)? as u32 + 1,
        };
        Some((m.get(0)?.range(), forward(today, month, day)?))
    });
    earliest([words, weekday, period, in_n, date])
}

/// The first repeat phrase in `text` in the language `code`: where it is and
/// the rule it means.
pub fn find_repeat(text: &str, code: &str) -> Option<(Range<usize>, RecurrenceRule)> {
    let c = COMPILED.get(code)?;
    let simple = |frequency| RecurrenceRule {
        frequency,
        interval: (frequency != Frequency::Weekdays).then_some(1),
        ..Default::default()
    };
    let words = c.repeat_words.as_ref().and_then(|re| {
        let m = re.captures(text)?;
        let rule = if m.name("workdays").is_some() {
            simple(Frequency::Weekdays)
        } else if m.name("hourly").is_some() {
            simple(Frequency::Hourly)
        } else if m.name("daily").is_some() {
            simple(Frequency::Daily)
        } else if m.name("weekly").is_some() {
            simple(Frequency::Weekly)
        } else if m.name("monthly").is_some() {
            simple(Frequency::Monthly)
        } else {
            simple(Frequency::Yearly)
        };
        Some((m.get(0)?.range(), rule))
    });
    let every_n = c.every_n.as_ref().and_then(|re| {
        let m = re.captures(text)?;
        let n = number(m.name("n")?.as_str()).filter(|n| *n > 0)?;
        let unit = [
            Unit::Hours,
            Unit::Days,
            Unit::Weeks,
            Unit::Months,
            Unit::Years,
        ][which(&m, "u", 5)?];
        Some((
            m.get(0)?.range(),
            RecurrenceRule {
                frequency: Frequency::Custom,
                interval: Some(n),
                custom_unit: Some(unit),
                ..Default::default()
            },
        ))
    });
    let every_weekday = c.every_weekday.as_ref().and_then(|re| {
        let m = re.captures(text)?;
        let day = weekday_of(which(&m, "w", 7)?).num_days_from_sunday() as u8;
        Some((
            m.get(0)?.range(),
            RecurrenceRule {
                frequency: Frequency::Weekly,
                days_of_week: vec![day],
                ..Default::default()
            },
        ))
    });
    earliest([words, every_n, every_weekday])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Monday 7 December 2026.
    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 7).unwrap()
    }
    fn day(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d)
            .filter(|d| *d >= today())
            .unwrap_or_else(|| NaiveDate::from_ymd_opt(2027, m, d).unwrap())
    }
    fn date(code: &str, text: &str) -> NaiveDate {
        find_date(text, today(), code)
            .unwrap_or_else(|| panic!("{code}: \"{text}\" is not a date"))
            .1
    }
    fn repeat(code: &str, text: &str) -> RecurrenceRule {
        find_repeat(text, code)
            .unwrap_or_else(|| panic!("{code}: \"{text}\" is not a repeat"))
            .1
    }

    #[test]
    fn every_language_compiles() {
        for code in crate::i18n::LANGS
            .iter()
            .map(|l| l.code)
            .filter(|c| *c != "en")
        {
            assert!(COMPILED.contains_key(code), "no words for {code}");
            assert!(lexicon(code).is_some());
        }
        assert_eq!(COMPILED.len(), crate::i18n::LANGS.len() - 1);
    }

    /// Tomorrow, the day after, next Friday, in 3 days, 24 December, every
    /// day, every 2 weeks and every Monday, in each language.
    #[test]
    fn the_same_phrases_in_every_language() {
        let tomorrow = day(12, 8);
        let after = day(12, 9);
        let friday = day(12, 11);
        let in3 = day(12, 10);
        let christmas = day(12, 24);
        #[rustfmt::skip]
        #[allow(clippy::type_complexity)]
        let cases: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str)] = &[
            ("sk", "zajtra", "pozajtra", "v piatok", "o 3 dni", "24. decembra", "každý deň", "každé 2 týždne", "každý pondelok"),
            ("cs", "zítra", "pozítří", "v pátek", "za 3 dny", "24. prosince", "každý den", "každé 2 týdny", "každé pondělí"),
            ("pl", "jutro", "pojutrze", "w piątek", "za 3 dni", "24 grudnia", "codziennie", "co 2 tygodnie", "w każdy poniedziałek"),
            ("ru", "завтра", "послезавтра", "в пятницу", "через 3 дня", "24 декабря", "каждый день", "каждые 2 недели", "по понедельникам"),
            ("uk", "завтра", "післязавтра", "у п'ятницю", "через 3 дні", "24 грудня", "щодня", "кожні 2 тижні", "кожного понеділка"),
            ("de", "morgen", "übermorgen", "am Freitag", "in 3 Tagen", "24. Dezember", "täglich", "alle 2 Wochen", "jeden Montag"),
            ("nl", "morgen", "overmorgen", "vrijdag", "over 3 dagen", "24 december", "elke dag", "elke 2 weken", "elke maandag"),
            ("sv", "imorgon", "i övermorgon", "på fredag", "om 3 dagar", "24 december", "varje dag", "var 2:a vecka", "varje måndag"),
            ("es", "mañana", "pasado mañana", "el viernes", "en 3 días", "24 de diciembre", "cada día", "cada 2 semanas", "cada lunes"),
            ("pt-BR", "amanhã", "depois de amanhã", "na sexta", "em 3 dias", "24 de dezembro", "todos os dias", "a cada 2 semanas", "toda segunda"),
            ("fr", "demain", "après-demain", "vendredi", "dans 3 jours", "24 décembre", "tous les jours", "toutes les 2 semaines", "tous les lundis"),
            ("it", "domani", "dopodomani", "venerdì", "tra 3 giorni", "24 dicembre", "ogni giorno", "ogni 2 settimane", "ogni lunedì"),
            ("ro", "mâine", "poimâine", "vineri", "peste 3 zile", "24 decembrie", "zilnic", "la fiecare 2 săptămâni", "în fiecare luni"),
            ("hu", "holnap", "holnapután", "pénteken", "3 nap múlva", "december 24-én", "minden nap", "2 hetente", "minden hétfőn"),
            ("tr", "yarın", "öbür gün", "cuma", "3 gün sonra", "24 aralık", "her gün", "her 2 hafta", "her pazartesi"),
            ("id", "besok", "lusa", "jumat", "dalam 3 hari", "24 desember", "setiap hari", "setiap 2 minggu", "setiap hari senin"),
            ("vi", "ngày mai", "ngày kia", "thứ sáu", "sau 3 ngày", "ngày 24 tháng 12", "hàng ngày", "mỗi 2 tuần", "mỗi thứ hai"),
            ("he", "מחר", "מחרתיים", "ביום שישי", "בעוד 3 ימים", "24 בדצמבר", "כל יום", "כל 2 שבועות", "כל יום שני"),
            ("ar", "غدا", "بعد غد", "يوم الجمعة", "بعد 3 أيام", "24 ديسمبر", "يوميا", "كل 2 أسابيع", "كل يوم الإثنين"),
            ("hi", "कल", "परसों", "शुक्रवार को", "3 दिन में", "24 दिसंबर", "रोज़", "हर 2 हफ़्ते", "हर सोमवार"),
            ("ja", "明日", "明後日", "金曜日", "3日後", "12月24日", "毎日", "2週間ごと", "毎週月曜日"),
            ("zh-CN", "明天", "后天", "周五", "3天后", "12月24日", "每天", "每2周", "每周一"),
            ("zh-TW", "明天", "後天", "週五", "3天後", "12月24日", "每天", "每2週", "每週一"),
            ("ko", "내일", "모레", "금요일", "3일 후", "12월 24일", "매일", "2주마다", "매주 월요일"),
        ];
        for (code, tom, aft, fri, in_3, xmas, daily, fortnight, monday) in cases {
            assert_eq!(date(code, tom), tomorrow, "{code} {tom}");
            assert_eq!(date(code, aft), after, "{code} {aft}");
            assert_eq!(date(code, fri), friday, "{code} {fri}");
            assert_eq!(date(code, in_3), in3, "{code} {in_3}");
            assert_eq!(date(code, xmas), christmas, "{code} {xmas}");
            assert_eq!(
                repeat(code, daily).frequency,
                Frequency::Daily,
                "{code} {daily}"
            );
            let r = repeat(code, fortnight);
            assert_eq!(
                (r.interval, r.custom_unit),
                (Some(2), Some(Unit::Weeks)),
                "{code} {fortnight}"
            );
            assert_eq!(
                repeat(code, monday).days_of_week,
                vec![1],
                "{code} {monday}"
            );
        }
    }

    #[test]
    fn next_weekday() {
        // Monday: "next Monday" is a week on, not today.
        assert_eq!(date("sk", "budúci pondelok"), day(12, 14));
        assert_eq!(date("de", "nächsten Mittwoch"), day(12, 9));
        assert_eq!(date("fr", "lundi prochain"), day(12, 14));
        // In Japanese, Chinese and Korean it is the day in next week.
        assert_eq!(date("ja", "来週の水曜日"), day(12, 16));
        assert_eq!(date("zh-CN", "下周三"), day(12, 16));
        assert_eq!(date("ko", "다음 주 수요일"), day(12, 16));
        assert_eq!(date("ja", "来週"), day(12, 14));
    }

    #[test]
    fn words_inside_other_words_are_not_dates() {
        assert!(find_date("pozajtrajší", today(), "sk").is_none());
        assert!(find_date("Morgenrot", today(), "de").is_none());
        assert_eq!(
            find_date("koupit mléko zítra", today(), "cs").unwrap().0,
            14..20
        );
        assert_eq!(number("٣"), Some(3));
        assert_eq!(number("３"), Some(3));
        assert_eq!(date("ar", "بعد ٣ أيام"), day(12, 10));
    }
}
