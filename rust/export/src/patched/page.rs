//! The page that says what each archive replaces: `_ow_html` of app/anno_rda_extract.py.
use std::fmt::Write;

use anno_files::inspect::changes::{Changes, Replaced, Step};

use super::words::{filled, more, plain, size, thousands};

const WIDE: f64 = 1000.0;

/// What stands beside the changes themselves.
pub struct Around<'a> {
    pub game: &'a str,
    pub generated: &'a str,
    /// The archive that is shown first.
    pub focus: Option<usize>,
    /// The other pages, by file name and text, when there is something on them.
    pub others: &'a [(String, String)],
}

fn many(own: usize) -> String {
    thousands(own as u64)
}

fn bars(steps: &[Step], only_replaced: bool) -> String {
    const HIGH: usize = 22;
    let steps: Vec<(usize, &Step)> = steps
        .iter()
        .enumerate()
        .filter(|own| !only_replaced || !own.1.replaced.is_empty())
        .collect();
    let bytes = |own: &Step| own.replaced_bytes + if only_replaced { 0 } else { own.new_bytes };
    let Some(peak) = steps.iter().map(|own| bytes(own.1)).max() else { return String::new() };
    let peak = peak.max(1) as f64;
    let (left, right) = (300.0, WIDE - 210.0);
    let high = 26 + HIGH * steps.len();
    let mut page = format!(
        "<svg viewBox=\"0 0 {WIDE} {high}\" width=\"100%\" height=\"{high}\" \
         xmlns=\"http://www.w3.org/2000/svg\"><text x=\"0\" y=\"14\" class=\"axis\">archive</text>"
    );
    let heads: &[(f64, &str)] = if only_replaced {
        &[(80.0, "replaced bytes")]
    } else {
        &[(120.0, "new"), (55.0, "replaced")]
    };
    for (back, name) in heads {
        let _ = write!(page, "<text x=\"{}\" y=\"14\" class=\"axis\">{name}</text>", right - back);
    }
    for (row, (number, own)) in steps.into_iter().enumerate() {
        let y = 24 + row * HIGH;
        let name = plain(&own.name);
        let (new, replaced, gone) = (many(own.new), many(own.replaced.len()), many(own.gone.len()));
        let title =
            format!("<title>{name}: {new} new, {replaced} replaced, {gone} deleted</title>");
        let wide = |own: u64| (right - left) * own as f64 / peak;
        let (new_wide, replaced_wide) =
            (if only_replaced { 0.0 } else { wide(own.new_bytes) }, wide(own.replaced_bytes));
        let mut line = format!("<text x=\"0\" y=\"{}\" class=\"lbl\">{name}</text>", y + 14);
        let (top, high) = (y + 4, HIGH - 8);
        if new_wide > 0.0 {
            let _ = write!(
                line,
                "<rect x=\"{left}\" y=\"{top}\" width=\"{new_wide:.1}\" height=\"{high}\" class=\"new\">{title}</rect>"
            );
        }
        let _ = write!(
            line,
            "<rect x=\"{:.1}\" y=\"{top}\" width=\"{replaced_wide:.1}\" height=\"{high}\" class=\"rep\">{title}</rect>",
            left + new_wide
        );
        let does = !own.replaced.is_empty() || !own.gone.is_empty();
        page += &if does { format!("<a href=\"#a{number}\">{line}</a>") } else { line };
        let mut note = String::from("-");
        if !own.replaced.is_empty() {
            note = format!("{} · {replaced} files", size(own.replaced_bytes));
            if !own.gone.is_empty() {
                let _ = write!(note, " · {gone} deleted");
            }
        }
        let _ = write!(
            page,
            "<text x=\"{}\" y=\"{}\" class=\"val\">{note}</text>",
            right + 8.0,
            y + 14
        );
    }
    page + "</svg>"
}

fn live(steps: &[Step]) -> String {
    let [first, .., last] = steps else { return String::new() };
    const HIGH: f64 = 170.0;
    let top = steps.iter().map(|own| own.files).max().unwrap_or(1).max(1);
    let (left, right, upper, lower) = (40.0, WIDE - 90.0, 20.0, HIGH - 30.0);
    let height = |own: &Step| lower - (lower - upper) * own.files as f64 / top as f64;
    let across = (steps.len() - 1) as f64;
    let points = steps.iter().enumerate().map(|(at, own)| {
        format!("{:.1},{:.1}", left + (right - left) * at as f64 / across, height(own))
    });
    let points: Vec<String> = points.collect();
    format!(
        "<svg viewBox=\"0 0 {WIDE} {HIGH}\" width=\"100%\" height=\"{HIGH}\" \
         xmlns=\"http://www.w3.org/2000/svg\"><polyline points=\"{}\" fill=\"none\" class=\"line\" />\
         <text x=\"0\" y=\"14\" class=\"axis\">{}</text>\
         <text x=\"{left}\" y=\"{}\" class=\"axis\">{}</text>\
         <text x=\"{}\" y=\"{}\" class=\"axis\">{}</text>\
         <text x=\"{}\" y=\"{:.0}\" class=\"val\">{} files</text></svg>",
        points.join(" "),
        many(top),
        HIGH - 8.0,
        plain(&first.name),
        right - 120.0,
        HIGH - 8.0,
        plain(&last.name),
        right - 60.0,
        height(last) - 6.0,
        many(last.files),
    )
}

/// The rows of a table with the files that were replaced, the largest first.
fn replaced(own: &[Replaced], steps: &[Step]) -> String {
    let mut own: Vec<&Replaced> = own.iter().collect();
    own.sort_by_key(|own| std::cmp::Reverse(own.old));
    let mut rows = String::new();
    for own in own {
        let _ = write!(
            rows,
            "<tr><td class='p'>{}</td><td>{}</td><td class='n'>{}</td><td class='n'>{}</td><td class='n'>{}</td></tr>",
            plain(&own.name),
            plain(&steps[own.before.0].name),
            thousands(own.old),
            thousands(own.new),
            more(own.old, own.new)
        );
    }
    rows
}

fn gone(own: &[(String, u64)]) -> String {
    let row = |own: &(String, u64)| {
        format!(
            "<tr><td class='p'>{}</td><td class='n'>{}</td></tr>",
            plain(&own.0),
            thousands(own.1)
        )
    };
    own.iter().map(row).collect()
}

fn or(own: String, none: &str) -> String {
    if own.is_empty() { none.into() } else { own }
}

fn focus(own: &Step, steps: &[Step]) -> String {
    format!(
        "<details id=\"focus\"><summary><span class=\"aname\">Focus: {}</span>\n\
         <span class=\"asub\">{} replaced · {} deleted</span></summary>\n\
         <table class=\"fixed\"><colgroup><col style=\"width:44%\"><col style=\"width:20%\">\n\
         <col style=\"width:12%\"><col style=\"width:12%\"><col style=\"width:12%\"></colgroup>\n\
         <tr><th>path</th><th>previous archive</th><th class=\"n\">old bytes</th>\n\
         <th class=\"n\">new bytes</th><th class=\"n\">delta</th></tr>{}</table>\n\
         <h4>deleted by this archive</h4>\n\
         <table class=\"fixed\"><colgroup><col style=\"width:85%\"><col style=\"width:15%\"></colgroup>\n\
         <tr><th>path</th><th class=\"n\">bytes</th></tr>{}</table>\n</details>",
        plain(&own.name),
        many(own.replaced.len()),
        many(own.gone.len()),
        or(replaced(&own.replaced, steps), "<tr><td colspan=5>nothing replaced</td></tr>"),
        or(gone(&own.gone), "<tr><td colspan=2>none</td></tr>"),
    )
}

fn details(number: usize, own: &Step, steps: &[Step]) -> String {
    let mut page = format!(
        "<details id='a{number}'><summary><span class='aname'>{}</span>\
         <span class='asub'>{} replaced · {} deleted · {}</span></summary>",
        plain(&own.name),
        many(own.replaced.len()),
        many(own.gone.len()),
        size(own.replaced_bytes)
    );
    if !own.replaced.is_empty() {
        page += "<table class='fixed'><colgroup><col style='width:44%'><col style='width:20%'>\
                 <col style='width:12%'><col style='width:12%'><col style='width:12%'></colgroup>\
                 <tr><th>path</th><th>previous archive</th><th class='n'>old</th>\
                 <th class='n'>new</th><th class='n'>delta</th></tr>";
        page += &replaced(&own.replaced, steps);
        page += "</table>";
    }
    if !own.gone.is_empty() {
        page += "<h4>deleted</h4><table class='fixed'>\
                 <colgroup><col style='width:85%'><col style='width:15%'></colgroup>\
                 <tr><th>path</th><th class='n'>bytes</th></tr>";
        page += &gone(&own.gone);
        page += "</table>";
    }
    page + "</details>"
}

pub fn page(own: &Changes, around: &Around) -> String {
    let steps = &own.steps;
    let sum = |of: fn(&Step) -> u64| steps.iter().map(of).sum::<u64>();
    let cards = [
        ("archives", many(steps.len())),
        ("final files", many(own.files)),
        ("overwritten files", many(own.several)),
        ("replacement events", thousands(sum(|own| own.replaced.len() as u64))),
        ("replaced bytes", size(sum(|own| own.replaced_bytes))),
        ("deletions", thousands(sum(|own| own.gone.len() as u64))),
    ];
    let card = |(name, own): &(&str, String)| {
        format!(
            "<div class=\"card\"><div class=\"k\">{name}</div><div class=\"v\">{own}</div></div>"
        )
    };
    let cards: String = cards.iter().map(card).collect();
    let with_changes: Vec<(usize, &Step)> = steps
        .iter()
        .enumerate()
        .filter(|(at, own)| {
            Some(*at) != around.focus && !(own.replaced.is_empty() && own.gone.is_empty())
        })
        .collect();
    let mut links: Vec<(String, String)> = Vec::new();
    links.extend(around.focus.map(|at| ("#focus".into(), format!("focus: {}", steps[at].name))));
    links.extend(with_changes.iter().map(|(at, own)| (format!("#a{at}"), own.name.clone())));
    links.extend_from_slice(around.others);
    let link =
        |own: &(String, String)| format!("<a href='{}'>{}</a>", plain(&own.0), plain(&own.1));
    let links: String = links.iter().map(link).collect();
    let contents = match links.is_empty() {
        true => links,
        false => format!("<div class='toc'><span>jump to</span>{links}</div>"),
    };
    let peak = own.folders.first().map_or(1, |own| own.1).max(1) as f64;
    let folder = |(name, bytes): &(String, u64)| {
        format!(
            "<div class=\"frow\"><div class=\"fname\">{}</div>\
             <div class=\"fbar\"><span style=\"width:{:.1}%\"></span></div><div class=\"fval\">{}</div></div>",
            plain(name),
            100.0 * *bytes as f64 / peak,
            size(*bytes)
        )
    };
    let files = own.most.iter().map(|own| {
        format!(
            "<tr><td class='p'>{}</td><td class='n'>{}</td><td>{} → {}</td>\
             <td class='n'>{}</td><td class='n'>{}</td></tr>",
            plain(&own.name),
            own.versions,
            plain(&steps[own.first].name),
            plain(&steps[own.last].name),
            size(own.bytes),
            size(own.size)
        )
    });
    let details: String = with_changes.iter().map(|&(at, own)| details(at, own, steps)).collect();
    filled(
        include_str!("page.html"),
        &[
            ("title", around.game),
            ("label", around.game),
            ("filters", "everything"),
            ("generated", around.generated),
            ("cards", &cards),
            ("contents", &contents),
            ("bars", &bars(steps, false)),
            ("replaced", &bars(steps, true)),
            ("live", &live(steps)),
            (
                "folders",
                &or(
                    own.folders.iter().map(folder).collect(),
                    "<div class='sub'>no replaced bytes</div>",
                ),
            ),
            ("files", &or(files.collect(), "<tr><td colspan=5>none</td></tr>")),
            ("focus", &around.focus.map_or(String::new(), |at| focus(&steps[at], steps))),
            ("details", &or(details, "<div class='sub'>no replacements in this selection</div>")),
        ],
    )
}
