//! What the charts read of a session: its report's JSON, `report.json`,
//! as `ttybench report` writes it, of the fields that they draw, and each
//! group's samples of its records, which the report does not keep.

use serde::Deserialize;
use serde_json::{Map, Value};
use ttybench::budget::{Ab, Budget};
use ttybench::results::Record;
use ttybench::stats::Summary;

/// A session's report.
#[derive(Clone, Debug, Deserialize)]
pub struct Report {
    /// The session's name.
    pub session: String,
    /// Its terminals, in their order.
    pub terminals: Vec<Terminal>,
    /// Its A/B, if one.
    #[serde(default)]
    pub ab: Option<Ab>,
    /// Each metric of each tool and conditions.
    pub groups: Vec<Group>,
    /// The session's budgets.
    #[serde(default)]
    pub budgets: Vec<Budget>,
    /// The budgets judged.
    #[serde(default)]
    pub judgements: Vec<Judgement>,
}

impl Report {
    /// The place of the terminal `name` in the session's, which its color
    /// follows in every chart.
    pub fn place(&self, name: &str) -> usize {
        self.terminals
            .iter()
            .position(|terminal| terminal.name == name)
            .unwrap_or(usize::MAX)
    }
}

/// A terminal of the session.
#[derive(Clone, Debug, Deserialize)]
pub struct Terminal {
    /// Its name.
    pub name: String,
    /// Its version, if its records tell one.
    #[serde(default)]
    pub version: Option<String>,
}

/// A metric of a tool, of records of the same conditions.
#[derive(Clone, Debug, Deserialize)]
pub struct Group {
    /// The tool.
    pub tool: String,
    /// The metric.
    pub metric: String,
    /// Its unit.
    pub unit: String,
    /// Its title.
    pub title: String,
    /// Its better side, `lower` or `higher`, if one.
    #[serde(default)]
    pub better: Option<String>,
    /// The feature that its records measured, if one.
    #[serde(default)]
    pub feature: Option<String>,
    /// Its records' conditions.
    #[serde(default)]
    pub conditions: Map<String, Value>,
    /// The conditions that tell it from the tool's other groups of its
    /// metric.
    #[serde(default)]
    pub telling: Vec<String>,
    /// Each terminal's summary.
    pub rows: Vec<Row>,
    /// The A/B's change, if one.
    #[serde(default)]
    pub change: Option<Change>,
}

impl Group {
    /// What tells it apart after its title: its feature and its telling
    /// conditions of a value, as `of smooth-scroll, text plain`; empty of
    /// none.
    pub fn qualifier(&self) -> String {
        let mut parts = Vec::new();
        if let Some(feature) = &self.feature {
            parts.push(format!("of {feature}"));
        }
        // A condition of no value, as a throughput's count of a text of
        // its size, tells nothing.
        for name in &self.telling {
            if let Some(value) = self.conditions.get(name).filter(|value| !value.is_null()) {
                parts.push(format!("{name} {}", value_text(value)));
            }
        }
        parts.join(", ")
    }

    /// Its title, the style's of its metric if one, and its qualifier.
    pub fn heading(&self) -> String {
        let title =
            crate::svg::title_of(&self.tool, &self.metric).unwrap_or_else(|| self.title.clone());
        match self.qualifier() {
            qualifier if qualifier.is_empty() => title,
            qualifier => format!("{title}, {qualifier}"),
        }
    }

    /// The display's refresh rate of its conditions, if they tell one.
    pub fn refresh_hz(&self) -> Option<f64> {
        self.conditions.get("refresh_hz").and_then(Value::as_f64)
    }

    /// Its samples of `terminal`, of `records`, in their order: of the
    /// terminal's row's own conditions, of a row merged from another group.
    pub fn samples(&self, terminal: &str, records: &[Record]) -> Vec<f64> {
        let conditions = self
            .rows
            .iter()
            .find(|row| row.terminal == terminal)
            .and_then(|row| row.conditions.as_ref())
            .unwrap_or(&self.conditions);
        records
            .iter()
            .filter(|record| {
                record.terminal == terminal
                    && record.tool == self.tool
                    && record.metric == self.metric
                    && record.unit == self.unit
                    && &record.conditions == conditions
            })
            .flat_map(|record| record.samples.iter().copied())
            .filter(|sample| sample.is_finite())
            .collect()
    }
}

/// A condition's value as a text: a text of no quotes, a number of three
/// decimals at most.
pub fn value_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(number) if number.is_f64() => {
            let text = format!("{:.3}", number.as_f64().unwrap_or_default());
            text.trim_end_matches('0').trim_end_matches('.').to_owned()
        }
        other => other.to_string(),
    }
}

/// A terminal's summary of a group.
#[derive(Clone, Debug, Deserialize)]
pub struct Row {
    /// The terminal.
    pub terminal: String,
    /// Its samples' summary.
    pub summary: Summary,
    /// Of a row merged from another group: its conditions, which its
    /// records hold, and what they tell after its label, as `119 × 37`.
    #[serde(skip)]
    pub conditions: Option<Map<String, Value>>,
    #[serde(skip)]
    pub note: Option<String>,
}

impl Row {
    /// Its label in a chart: its terminal's, then its note.
    pub fn label(&self) -> String {
        let label = crate::svg::label(&self.terminal);
        match &self.note {
            Some(note) => format!("{label} ({note})"),
            None => label,
        }
    }
}

/// `report` of its groups that differ by the conditions `keys` alone
/// merged into one, the first's place, of the conditions of the most rows
/// (the first's of a tie): the other rows keep their own conditions, and
/// tell those of `keys` that differ after their labels, as `119 × 37` of
/// `cols` and `rows`, else as `name value`. The budgets' judgements follow
/// their groups.
pub fn merged(report: Report, keys: &[String]) -> Report {
    if keys.is_empty() {
        return report;
    }
    let without = |group: &Group| {
        let mut conditions = group.conditions.clone();
        conditions.retain(|name, _| !keys.contains(name));
        (
            group.tool.clone(),
            group.metric.clone(),
            group.unit.clone(),
            group.feature.clone(),
            conditions,
        )
    };
    // Each new group's sources, by their places in the report's.
    let mut sources: Vec<Vec<usize>> = Vec::new();
    let mut places: Vec<usize> = Vec::with_capacity(report.groups.len());
    for (at, group) in report.groups.iter().enumerate() {
        let key = without(group);
        match sources
            .iter()
            .position(|first| without(&report.groups[first[0]]) == key)
        {
            Some(place) => {
                sources[place].push(at);
                places.push(place);
            }
            None => {
                places.push(sources.len());
                sources.push(vec![at]);
            }
        }
    }
    let groups = sources
        .iter()
        .map(|from| {
            let base_at = *from
                .iter()
                .max_by_key(|&&at| (report.groups[at].rows.len(), std::cmp::Reverse(at)))
                .unwrap_or(&from[0]);
            let base = &report.groups[base_at];
            let mut group = base.clone();
            if from.len() == 1 {
                return group;
            }
            group.telling.retain(|name| !keys.contains(name));
            group.rows = from
                .iter()
                .flat_map(|&at| {
                    let source = &report.groups[at];
                    source.rows.iter().map(move |row| {
                        let mut row = row.clone();
                        if at != base_at {
                            row.conditions = Some(source.conditions.clone());
                            row.note = note_of(&source.conditions, &base.conditions, keys);
                        }
                        row
                    })
                })
                .collect();
            group
        })
        .collect();
    let judgements = report
        .judgements
        .into_iter()
        .map(|mut judgement| {
            judgement.group = judgement.group.and_then(|at| places.get(at).copied());
            judgement
        })
        .collect();
    Report {
        groups,
        judgements,
        ..report
    }
}

/// What the conditions `own` of a merged row tell of `keys` beside the
/// group's `base` ones: `119 × 37` of `cols` and `rows` that differ, the
/// others as `name value`; none where they agree.
fn note_of(own: &Map<String, Value>, base: &Map<String, Value>, keys: &[String]) -> Option<String> {
    let differs = |name: &str| own.get(name) != base.get(name);
    let mut parts = Vec::new();
    let grid = ["cols", "rows"]
        .iter()
        .all(|name| keys.iter().any(|key| key == name) && own.contains_key(*name))
        && (differs("cols") || differs("rows"));
    if grid {
        parts.push(format!(
            "{} × {}",
            value_text(&own["cols"]),
            value_text(&own["rows"])
        ));
    }
    for name in keys {
        if (grid && (name == "cols" || name == "rows")) || !differs(name) {
            continue;
        }
        if let Some(value) = own.get(name).filter(|value| !value.is_null()) {
            parts.push(format!("{name} {}", value_text(value)));
        }
    }
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// The A/B's change of a group's median.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Change {
    /// A's median.
    pub a: f64,
    /// B's median.
    pub b: f64,
    /// In percent of A's, of an A not 0.
    #[serde(default)]
    pub percent: Option<f64>,
    /// Its 95 % bootstrap interval.
    pub interval: (f64, f64),
    /// What it tells, as `within-noise`.
    pub verdict: Verdict,
}

/// What a change tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    /// Better beyond the noise.
    Better,
    /// Worse beyond the noise.
    Worse,
    /// Higher beyond the noise.
    Higher,
    /// Lower beyond the noise.
    Lower,
    /// Within the noise.
    WithinNoise,
    /// Too few samples to tell.
    TooFew,
}

impl Verdict {
    /// Its words.
    pub fn words(self) -> &'static str {
        match self {
            Self::Better => "better",
            Self::Worse => "worse",
            Self::Higher => "higher",
            Self::Lower => "lower",
            Self::WithinNoise => "within the noise",
            Self::TooFew => "too few runs",
        }
    }
}

/// A budget judged.
#[derive(Clone, Debug, Deserialize)]
pub struct Judgement {
    /// The budget's place in the session's file, from 1.
    pub budget: usize,
    /// The group that it judged, if one.
    #[serde(default)]
    pub group: Option<usize>,
    /// The terminal, or none of the A/B's change.
    #[serde(default)]
    pub terminal: Option<String>,
    /// Whether it held, if anything was there to judge.
    #[serde(default)]
    pub held: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn group(conditions: &serde_json::Value, terminals: &[&str]) -> serde_json::Value {
        let summary = json!({
            "count": 2, "min": 1.0, "median": 2.0, "p95": 3.0, "p99": 3.0, "max": 3.0,
            "mean": 2.0, "stddev": 1.0, "median_interval": [1.0, 3.0]
        });
        json!({
            "tool": "startup", "metric": "window_ms", "unit": "ms", "title": "Window",
            "better": "lower", "conditions": conditions, "telling": ["cols", "rows"],
            "rows": terminals.iter().map(|name| json!({"terminal": name, "summary": summary}))
                .collect::<Vec<_>>()
        })
    }

    #[test]
    fn groups_apart_of_merged_conditions_alone_draw_as_one_their_other_rows_told() {
        let report: Report = serde_json::from_value(json!({
            "session": "s",
            "terminals": [{"name": "a"}, {"name": "b"}, {"name": "c"}],
            "groups": [
                group(&json!({"cols": 119, "rows": 37, "seconds": 2}), &["c"]),
                group(&json!({"cols": 120, "rows": 40, "seconds": 2}), &["a", "b"]),
                group(&json!({"cols": 120, "rows": 40, "seconds": 5}), &["a"]),
            ],
            "judgements": [{"budget": 1, "group": 2, "terminal": "a", "held": true}]
        }))
        .unwrap();
        let merged = merged(report.clone(), &["cols".to_owned(), "rows".to_owned()]);
        // The first two as one, of the conditions of the most rows; the
        // third, of another `seconds`, apart.
        assert_eq!(merged.groups.len(), 2);
        let first = &merged.groups[0];
        assert_eq!(first.conditions["cols"], json!(120));
        assert!(first.telling.is_empty());
        let rows: Vec<(&str, Option<&str>)> = first
            .rows
            .iter()
            .map(|row| (row.terminal.as_str(), row.note.as_deref()))
            .collect();
        assert_eq!(rows, [("c", Some("119 × 37")), ("a", None), ("b", None)]);
        assert_eq!(
            first.rows[0].conditions.as_ref().unwrap()["rows"],
            json!(37)
        );
        assert_eq!(first.rows[0].label(), "c (119 × 37)");
        assert_eq!(merged.judgements[0].group, Some(1));
        // Of no key, the report as it was.
        assert_eq!(merged_of_none(&report), 3);
    }

    fn merged_of_none(report: &Report) -> usize {
        merged(report.clone(), &[]).groups.len()
    }
}
