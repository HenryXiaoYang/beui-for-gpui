use super::*;

fn found(query: &str) -> Vec<usize> {
    let items: [(&str, &str, &[&str]); 17] = [
        ("Tabs", "Components", &[]),
        ("Sortable List", "Components", &["drag", "reorder"]),
        ("Table", "Data", &[]),
        (
            "BottomSheet",
            "Overlays",
            &["drawer", "A panel that slides up from the bottom"],
        ),
        ("Swap", "Blocks", &["exchange tokens"]),
        ("Action Swap", "Motion", &[]),
        (
            "Text Morph",
            "Motion",
            &["Swapping one label for another in place"],
        ),
        ("Café Menü", "", &["ﬁne dining"]),
        ("Settings", "Navigation", &[]),
        ("Go to Home", "Navigation", &[]),
        ("검색 기록", "", &[]),
        ("ガイド", "", &[]),
        ("Ёлка", "", &[]),
        ("हिन्दी भाषा", "", &[]),
        ("ΑΘΉΝΑ ΟΔΌΣ", "", &[]),
        ("Straße İstanbul", "", &[]),
        ("!!!", "", &[]),
    ];
    let keywords: Vec<Vec<gpui::SharedString>> = items
        .iter()
        .map(|(.., words)| words.iter().map(|word| (*word).into()).collect())
        .collect();
    let items =
        items.map(|(label, group, _)| (SharedString::from(label), SharedString::from(group)));
    let items = items.iter().zip(&keywords);
    let items = items.map(|((label, group), keywords)| Searchable {
        id: label,
        label,
        group: Some(group),
        keywords,
    });
    Index::default().search(items, query).to_vec()
}

/// What beUI's own `searchCommands` returns for the same items.
#[test]
fn ranks_as_beui_does() {
    let all: Vec<usize> = (0..17).collect();
    for query in ["", "  ", "-"] {
        assert_eq!(found(query), all, "{query:?}");
    }
    let expected: &[(&str, &[usize])] = &[
        ("tab", &[0, 2]),
        ("t", &[0, 2, 6, 9]),
        ("swap", &[4, 5]),
        ("swapping", &[6]),
        ("sheet", &[3]),
        ("bottom sheet", &[3]),
        ("bottomSheet", &[3]),
        ("stgs", &[]),
        ("sttngs", &[8]),
        ("settings", &[8]),
        ("go home", &[9]),
        ("navigation set", &[8]),
        ("cafe", &[7]),
        ("CAFÉ m", &[7]),
        ("fine", &[7]),
        ("ﬁn", &[7]),
        ("가", &[]),
        ("거", &[10]),
        ("검", &[10]),
        ("ㄱ", &[10]),
        ("カ", &[11]),
        ("елк", &[12]),
        ("हिन्", &[13]),
        ("हिंदी", &[]),
        ("αθηνα", &[14]),
        ("οδοσ", &[]),
        ("ＴＡＢ", &[0, 2]),
        ("istanbul", &[15]),
        ("stra", &[15]),
        ("slides", &[3]),
        ("up", &[]),
        ("panel slides", &[3]),
        ("exchange", &[4]),
        ("drag tab", &[]),
        ("zzz", &[]),
        ("home!", &[9]),
        ("to", &[9, 4]),
        ("reorder list", &[1]),
        ("mo", &[6, 5]),
        ("orph", &[6]),
        ("abs", &[0]),
    ];
    for (query, places) in expected {
        assert_eq!(found(query), *places, "{query:?}");
    }
}

#[test]
fn notices_a_change_of_the_commands_and_of_the_query() {
    let mut index = Index::default();
    let mut find = |labels: &[&'static str], query| {
        let labels: Vec<SharedString> = labels.iter().map(|label| (*label).into()).collect();
        let items = labels.iter().map(|label| Searchable {
            id: label,
            label,
            group: None,
            keywords: &[],
        });
        index.search(items, query).to_vec()
    };
    assert_eq!(find(&["Open", "Close"], "close"), [1]);
    assert_eq!(find(&["Open", "Close"], "open"), [0]);
    assert_eq!(find(&["Close", "Open"], "open"), [1]);
    assert!(find(&["Close"], "open").is_empty());
}
