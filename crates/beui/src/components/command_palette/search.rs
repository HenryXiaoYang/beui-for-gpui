//! beUI's `lib/command-search.ts`: which commands match a query, best first.

use gpui::SharedString;
use unicode_segmentation::UnicodeSegmentation as _;

/// What a command is found by.
#[derive(Clone, Copy)]
pub(super) struct Searchable<'a> {
    pub id: &'a SharedString,
    pub label: &'a SharedString,
    pub group: Option<&'a SharedString>,
    pub keywords: &'a [SharedString],
}

/// Letters whose NFKD form is another letter and marks: the plain one, then those that become it.
// shortcut: covers Latin, Greek, Cyrillic, Arabic and kana. Use `unicode-normalization` for the rest.
const FOLDS: &str = "\
aªàáâãäåāăąǎǟǡǻȁȃȧḁạảấầẩẫậắằẳẵặₐ 2²₂ 3³₃ μµ 1¹₁ \
oºòóôõöōŏőơǒǫǭȍȏȫȭȯȱṍṏṑṓọỏốồổỗộớờởỡợₒ cçćĉċčḉ eèéêëēĕėęěȅȇȩḕḗḙḛḝẹẻẽếềểễệₑ \
iìíîïĩīĭįǐȉȋḭḯỉịⁱ nñńņňǹṅṇṉṋⁿₙ uùúûüũūŭůűųưǔǖǘǚǜȕȗṳṵṷṹṻụủứừửữự yýÿŷȳẏẙỳỵỷỹ dďḋḍḏḑḓ \
gĝğġģǧǵḡ hĥȟḣḥḧḩḫẖₕ jĵǰ kķǩḱḳḵₖ lĺļľḷḹḻḽₗ rŕŗřȑȓṙṛṝṟ sśŝşšſșṡṣṥṧṩẛₛ tţťțṫṭṯṱẗₜ \
wŵẁẃẅẇẉẘ zźżžẑẓẕ æǣǽ ʒǯ øǿ bḃḅḇ fḟ mḿṁṃₘ pṕṗₚ vṽṿ xẋẍₓ 0⁰₀ 4⁴₄ 5⁵₅ 6⁶₆ 7⁷₇ 8⁸₈ 9⁹₉ \
əₔ \
ʹʹ ιΐίϊἰἱἲἳἴἵἶἷὶίιῐῑῒΐῖῗ αάἀἁἂἃἄἅἆἇὰάᾀᾁᾂᾃᾄᾅᾆᾇᾰᾱᾲᾳᾴᾶᾷ εέϵἐἑἒἓἔἕὲέ \
ηήἠἡἢἣἤἥἦἧὴήᾐᾑᾒᾓᾔᾕᾖᾗῂῃῄῆῇ υΰϋύϒϓϔὐὑὒὓὔὕὖὗὺύῠῡῢΰῦῧ οόὀὁὂὃὄὅὸό \
ωώὠὡὢὣὤὥὦὧὼώᾠᾡᾢᾣᾤᾥᾦᾧῲῳῴῶῷ βϐ θϑ φϕ πϖ κϰ ρϱῤῥ ςϲ \
ийѝӣӥ еѐёӗ гѓ ії кќ уўӯӱӳ ѵѷ жӂӝ аӑӓ әӛ зӟ оӧ өӫ эӭ чӵ ыӹ \
اآأإ وؤ يئ ەۀ ہۂ ےۓ \
かが きぎ くぐ けげ こご さざ しじ すず せぜ そぞ ただ ちぢ つづ てで とど はばぱ ひびぴ ふぶぷ へべぺ ほぼぽ うゔ ゝゞ カガｶ キギｷ クグｸ \
ケゲｹ コゴｺ サザｻ シジｼ スズｽ セゼｾ ソゾｿ タダﾀ チヂﾁ ツヅﾂ テデﾃ トドﾄ ハバパﾊ ヒビピﾋ フブプﾌ ヘベペﾍ ホボポﾎ ウヴｳ ワヷﾜ ヰヸ \
ヱヹ ヲヺｦ ヽヾ ァｧ ィｨ ゥｩ ェｪ ォｫ ャｬ ュｭ ョｮ ッｯ ーｰ アｱ イｲ エｴ オｵ ナﾅ ニﾆ ヌﾇ ネﾈ ノﾉ マﾏ ミﾐ ムﾑ メﾒ モﾓ ヤﾔ \
ユﾕ ヨﾖ ラﾗ リﾘ ルﾙ レﾚ ロﾛ ンﾝ";

/// A letter without its accents, or in its usual width. Expects lowercase.
fn fold(c: char, out: &mut String) {
    const SYLLABLES: u32 = 0xAC00;
    const LEADS: &str = "ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ";
    let jamo = |first: u32, nth: u32| char::from_u32(first + nth);
    match c {
        '\0'..='\x7f' => out.push(c),
        'ﬀ' => out.push_str("ff"),
        'ﬁ' => out.push_str("fi"),
        'ﬂ' => out.push_str("fl"),
        '！'..='～' => out.extend(char::from_u32(u32::from(c) - 0xFEE0)),
        // A syllable that is still being typed is the start of the finished one.
        '가'..='힣' => {
            let nth = u32::from(c) - SYLLABLES;
            out.extend(jamo(0x1100, nth / 588));
            out.extend(jamo(0x1161, nth % 588 / 28));
            if !nth.is_multiple_of(28) {
                out.extend(jamo(0x11A7, nth % 28));
            }
        }
        'ㄱ'..='ㅎ' => {
            let lead = LEADS.chars().position(|lead| lead == c);
            out.extend(lead.map_or(Some(c), |nth| jamo(0x1100, nth as u32)));
        }
        _ => {
            let group = FOLDS.split(' ').find(|group| group.contains(c));
            out.push(group.and_then(|group| group.chars().next()).unwrap_or(c));
        }
    }
}

/// Whether it modifies the letter before it, as an accent does: Unicode's marks.
fn is_mark(c: char) -> bool {
    let joiner = matches!(c, '\u{200c}' | '\u{200d}');
    !c.is_ascii() && !joiner && format!("a{c}").graphemes(true).nth(1).is_none()
}

/// Lowercase words with single spaces between them. Splits `camelCase` and drops accents.
fn normalize(value: &str) -> String {
    let mut split = String::with_capacity(value.len());
    let mut last = ' ';
    for c in value.chars() {
        if last.is_ascii_lowercase() && c.is_ascii_uppercase() {
            split.push(' ');
        }
        split.push(c);
        last = c;
    }
    let mut folded = String::with_capacity(split.len());
    for c in split.to_lowercase().chars().filter(|c| !is_mark(*c)) {
        fold(c, &mut folded);
    }
    let words: Vec<&str> = folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    words.join(" ")
}

/// A keyword of more words than this is prose, not an alias, and only matches as a fallback.
const PROSE_WORDS: usize = 3;

/// Whole words, word starts, then abbreviations. Never the middle of a word: "tab" finds Tabs and
/// Table, not Sortable List.
fn label_score(token: &str, label: &str) -> u32 {
    if label.split(' ').any(|word| word == token) {
        return 100;
    }
    if label.split(' ').any(|word| word.starts_with(token)) {
        return 80;
    }
    // Short queries stay precise, and an abbreviation skips at most two letters of a word.
    let length = token.chars().count();
    let abbreviates = |word: &str| {
        let mut left = token.chars().peekable();
        for c in word.chars() {
            left.next_if_eq(&c);
        }
        word.chars().count() <= length + 2 && left.peek().is_none()
    };
    if length >= 3 && label.split(' ').any(abbreviates) {
        20
    } else {
        0
    }
}

/// Whole words and word starts only, so that "tab" never matches inside "stable".
fn word_score(token: &str, field: &str, exact: u32, prefix: u32) -> u32 {
    if field.split(' ').any(|word| word == token) {
        exact
    } else if token.chars().count() >= 2 && field.split(' ').any(|word| word.starts_with(token)) {
        prefix
    } else {
        0
    }
}

/// A command as it was given, and as it is searched.
struct Entry {
    id: SharedString,
    label: SharedString,
    group: Option<SharedString>,
    keywords: Vec<SharedString>,
    words: Words,
}

struct Words {
    label: String,
    group: String,
    aliases: Vec<String>,
    prose: Vec<String>,
}

impl Entry {
    fn new(item: Searchable) -> Self {
        let (aliases, prose) = item
            .keywords
            .iter()
            .map(|keyword| normalize(keyword))
            .filter(|keyword| !keyword.is_empty())
            .partition(|keyword| keyword.split(' ').count() <= PROSE_WORDS);
        Self {
            words: Words {
                label: normalize(item.label),
                group: normalize(item.group.map_or("", AsRef::as_ref)),
                aliases,
                prose,
            },
            id: item.id.clone(),
            label: item.label.clone(),
            group: item.group.cloned(),
            keywords: item.keywords.to_vec(),
        }
    }

    fn is(&self, item: Searchable) -> bool {
        self.id == *item.id
            && self.label == *item.label
            && self.group.as_ref() == item.group
            && self.keywords == item.keywords
    }
}

/// How well a command matches, and whether it did so without its prose.
fn score(item: &Words, query: &str) -> Option<(u32, bool)> {
    let mut score = if item.label == query {
        10_000
    } else if item.label.starts_with(query) {
        2_000
    } else {
        0
    };
    let mut strong = true;
    for token in query.split(' ') {
        let aliases = item.aliases.iter();
        let aliases = aliases.map(|alias| word_score(token, alias, 90, 70));
        let best = (label_score(token, &item.label) + 40)
            .max(word_score(token, &item.group, 90, 70))
            .max(aliases.max().unwrap_or(0));
        if best > 40 {
            score += best;
            continue;
        }
        // Shorter words are everywhere in prose.
        let prose = item.prose.iter();
        let prose = prose.map(|text| word_score(token, text, 30, 20));
        let fallback = prose.max().filter(|_| token.chars().count() >= 3)?;
        if fallback == 0 {
            return None;
        }
        score += fallback;
        strong = false;
    }
    Some((score, strong))
}

/// The commands and what was last found in them, so that only a change costs anything.
#[derive(Default)]
pub(super) struct Index {
    entries: Vec<Entry>,
    query: Option<String>,
    found: Vec<usize>,
    /// Goes up when what was found changes.
    pub revision: usize,
}

impl Index {
    /// The places of the items that match every word of `query`, best first. Items that needed
    /// their prose show only when nothing matched by name, group or alias.
    pub fn search<'a>(
        &mut self,
        items: impl ExactSizeIterator<Item = Searchable<'a>> + Clone,
        query: &str,
    ) -> &[usize] {
        let mut pairs = self.entries.iter().zip(items.clone());
        if self.entries.len() != items.len() || !pairs.all(|(entry, item)| entry.is(item)) {
            self.entries = items.map(Entry::new).collect();
            self.query = None;
        }
        let query = normalize(query);
        if self.query.as_ref() != Some(&query) {
            self.found = self.rank(&query);
            self.query = Some(query);
            self.revision += 1;
        }
        &self.found
    }

    fn rank(&self, query: &str) -> Vec<usize> {
        if query.is_empty() {
            return (0..self.entries.len()).collect();
        }
        let entries = self.entries.iter().enumerate();
        let mut matches: Vec<(usize, u32, bool)> = entries
            .filter_map(|(nth, entry)| {
                score(&entry.words, query).map(|(score, strong)| (nth, score, strong))
            })
            .collect();
        let any_strong = matches.iter().any(|(_, _, strong)| *strong);
        matches.retain(|(_, _, strong)| *strong || !any_strong);
        matches.sort_by_key(|(_, score, _)| std::cmp::Reverse(*score));
        matches.into_iter().map(|(nth, ..)| nth).collect()
    }
}

#[cfg(test)]
mod tests;
