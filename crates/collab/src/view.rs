//! What co-editing keeps equal on every replica: the workbook without its view state, runtime
//! fields and formula results, with styles compared by content. The main check compares the view
//! of a replica's model with the view of a model read fresh from its document.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use gridcraft_core::{RangeRef, Value};
use gridcraft_model::{StyleId, Workbook};

use crate::fields::{line_json, sheet_json, workbook_json};
use crate::styles::{Styles, json};

#[derive(Debug, PartialEq)]
pub struct View {
    normal: String,
    workbook: BTreeMap<String, String>,
    sheets: Vec<SheetView>,
}

#[derive(Debug, PartialEq)]
struct SheetView {
    name: String,
    rest: BTreeMap<String, String>,
    rows: BTreeMap<u32, String>,
    cols: BTreeMap<u32, String>,
    cells: BTreeMap<(u32, u32), CellView>,
}

#[derive(Debug, PartialEq)]
struct CellView {
    value: Value,
    formula: Option<(String, Option<RangeRef>, bool)>,
    /// One text for all the cells of a style: a sheet can have a hundred thousand styled blanks.
    style: Option<Arc<str>>,
    py: Option<String>,
}

impl View {
    pub fn of(wb: &Workbook) -> View {
        let mut styles = Styles::default();
        let normal = wb.styles.get(StyleId::DEFAULT);
        let mut shared = HashMap::new();
        let mut cell_style = |id: StyleId| -> Option<Arc<str>> {
            shared
                .entry(id)
                .or_insert_with(|| {
                    let style = wb.styles.get(id);
                    (style != normal).then(|| json(style).into())
                })
                .clone()
        };
        let text = |fields: crate::fields::Fields| fields.into_iter().map(|(k, v)| (k, v.to_string())).collect();
        let sheets = wb
            .sheets
            .iter()
            .map(|sh| SheetView {
                name: sh.name.clone(),
                rest: text(sheet_json(sh)),
                rows: sh.rows.iter().map(|(i, l)| (*i, line_json(l, &wb.styles, &mut styles))).collect(),
                cols: sh.cols.iter().map(|(i, l)| (*i, line_json(l, &wb.styles, &mut styles))).collect(),
                cells: sh
                    .cells
                    .iter()
                    .filter_map(|(at, c)| {
                        let cell = CellView {
                            value: if c.formula.is_some() { Value::Empty } else { c.value.clone() },
                            formula: c.formula.as_deref().map(|f| (f.text.clone(), f.array, f.dynamic)),
                            style: cell_style(c.style),
                            py: c.py.as_deref().map(|p| serde_json::to_string(p).unwrap_or_default()),
                        };
                        let blank = cell.value.is_empty() && cell.formula.is_none() && cell.style.is_none() && cell.py.is_none();
                        (!blank).then_some(((at.row, at.col), cell))
                    })
                    .collect(),
            })
            .collect();
        View { normal: json(normal), workbook: text(workbook_json(wb)), sheets }
    }

    /// The first place where `self` and `other` differ, described for a failure message.
    pub fn difference(&self, other: &View) -> Option<String> {
        if self.normal != other.normal {
            return Some(format!("Normal style: {} vs {}", self.normal, other.normal));
        }
        if let Some(d) = map_difference("workbook", &self.workbook, &other.workbook) {
            return Some(d);
        }
        let names = |v: &View| v.sheets.iter().map(|s| s.name.clone()).collect::<Vec<_>>();
        if names(self) != names(other) {
            return Some(format!("sheets: {:?} vs {:?}", names(self), names(other)));
        }
        for (a, b) in self.sheets.iter().zip(&other.sheets) {
            if let Some(d) = map_difference(&a.name, &a.rest, &b.rest) {
                return Some(d);
            }
            if let Some(d) = map_difference(&format!("{} rows", a.name), &a.rows, &b.rows) {
                return Some(d);
            }
            if let Some(d) = map_difference(&format!("{} columns", a.name), &a.cols, &b.cols) {
                return Some(d);
            }
            if let Some(d) = map_difference(&a.name, &a.cells, &b.cells) {
                return Some(d);
            }
        }
        None
    }
}

fn map_difference<K: Ord + std::fmt::Debug, V: PartialEq + std::fmt::Debug>(at: &str, a: &BTreeMap<K, V>, b: &BTreeMap<K, V>) -> Option<String> {
    let keys = a.keys().chain(b.keys()).collect::<std::collections::BTreeSet<_>>();
    keys.into_iter().find(|k| a.get(k) != b.get(k)).map(|k| format!("{at} {k:?}: {:?} vs {:?}", a.get(k), b.get(k)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gridcraft_core::CellRef;
    use gridcraft_model::Cell;

    #[test]
    fn cells_of_one_style_share_its_text() {
        let mut wb = Workbook::default();
        let bold = wb.styles.derive(StyleId::DEFAULT, |s| s.font.bold = true);
        let sheet = Arc::make_mut(&mut wb.sheets[0]);
        for col in 0..2 {
            sheet.cells.set(CellRef::new(0, col), Cell { style: bold, ..Cell::default() });
        }
        let view = View::of(&wb);
        let style = |col| view.sheets[0].cells[&(0, col)].style.as_ref().unwrap();
        assert!(Arc::ptr_eq(style(0), style(1)));
    }
}
