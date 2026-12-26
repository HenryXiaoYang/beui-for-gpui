use beui::{
    format::NumberFormat,
    prelude::*,
    sankey_chart::{SankeyChart, SankeyLink, SankeyNode},
    tabs::{Tab, Tabs, TabsVariant},
};

/// Illustrative figures for a made-up company, in millions of dollars.
struct Quarter {
    subscriptions: f64,
    services: f64,
    marketplace: f64,
    cost: f64,
    rnd: f64,
    sales: f64,
    admin: f64,
}

const Q2: Quarter = Quarter {
    subscriptions: 62.,
    services: 18.,
    marketplace: 10.,
    cost: 34.,
    rnd: 20.,
    sales: 16.,
    admin: 7.,
};
const Q3: Quarter = Quarter {
    subscriptions: 70.,
    services: 17.,
    marketplace: 14.,
    cost: 36.,
    rnd: 22.,
    sales: 17.,
    admin: 7.,
};

impl Quarter {
    fn flows(&self) -> [SankeyLink; 9] {
        let gross = self.subscriptions + self.services + self.marketplace - self.cost;
        [
            SankeyLink::new("subscriptions", "revenue", self.subscriptions),
            SankeyLink::new("services", "revenue", self.services),
            SankeyLink::new("marketplace", "revenue", self.marketplace),
            SankeyLink::new("revenue", "cost", self.cost),
            SankeyLink::new("revenue", "gross", gross),
            SankeyLink::new("gross", "rnd", self.rnd),
            SankeyLink::new("gross", "sales", self.sales),
            SankeyLink::new("gross", "admin", self.admin),
            SankeyLink::new(
                "gross",
                "operating",
                gross - self.rnd - self.sales - self.admin,
            ),
        ]
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let quarter = window.use_keyed_state("quarter", cx, |_, _| SharedString::from("q3"));
    let selected = quarter.read(cx).clone();
    let nodes = [
        ("subscriptions", "Subscriptions", 0x2563eb),
        ("services", "Services", 0x38bdf8),
        ("marketplace", "Marketplace", 0x06b6d4),
        ("revenue", "Revenue", 0x64748b),
        ("cost", "Cost of revenue", 0xe11d48),
        ("gross", "Gross profit", 0x0d9488),
        ("rnd", "R&D", 0xf59e0b),
        ("sales", "Sales & marketing", 0xfb923c),
        ("admin", "G&A", 0xfbbf24),
        ("operating", "Operating profit", 0x16a34a),
    ]
    .map(|(id, label, color)| SankeyNode::new(id, label).color(rgb(color)));
    let flows = if selected == "q2" { &Q2 } else { &Q3 }.flows();
    div()
        .w_full()
        .max_w(px(768.))
        .flex()
        .flex_col()
        .gap_4()
        .child(
            Tabs::new("quarters")
                .variant(TabsVariant::Segment)
                .value(selected.clone())
                .on_change(move |value, _, cx| quarter.write(cx, value.clone()))
                .tab(Tab::new("q2", "Q2"))
                .tab(Tab::new("q3", "Q3")),
        )
        .child(
            SankeyChart::new("statement", nodes, flows)
                .format_value(|value| format!("${}M", NumberFormat::new().format(value)))
                .aria_label(format!("Income statement, {}", selected.to_uppercase())),
        )
        .into_any_element()
}
