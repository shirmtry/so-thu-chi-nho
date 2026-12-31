#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod web;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq)]
pub enum Kind {
    #[serde(rename = "in")]
    Income,
    #[serde(rename = "out")]
    Expense,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Transaction {
    pub id: u64,
    #[serde(rename = "type")]
    pub kind: Kind,
    pub amount: f64,
    pub cat: String,
    #[serde(default)]
    pub note: String,
    pub date: String,
}

pub struct Ledger<'a> {
    pub rows: Vec<&'a Transaction>,
    pub income: f64,
    pub expense: f64,
}

impl Ledger<'_> {
    pub fn balance(&self) -> f64 {
        self.income - self.expense
    }
}

/// Newest dates first, with the last entered transaction first on the same day.
pub fn ledger<'a>(transactions: &'a [Transaction], month: &str) -> Ledger<'a> {
    let mut rows: Vec<_> = transactions
        .iter()
        .rev()
        .filter(|t| t.date.starts_with(month))
        .collect();
    rows.sort_by(|a, b| b.date.cmp(&a.date));
    let mut income = 0.;
    let mut expense = 0.;
    for t in &rows {
        match t.kind {
            Kind::Income => income += t.amount,
            Kind::Expense => expense += t.amount,
        }
    }
    Ledger {
        rows,
        income,
        expense,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data() -> Vec<Transaction> {
        serde_json::from_str(
            r#"[
            {"id":1,"date":"2025-12-31","cat":"Khác","type":"out","amount":50000},
            {"id":2,"date":"2026-01-01","cat":"Lương","type":"in","amount":75000,"note":"Đợt 1"},
            {"id":3,"date":"2026-01-01","cat":"Ăn uống","type":"out","amount":30000}
        ]"#,
        )
        .unwrap()
    }
    #[test]
    fn monthly_balances_ignore_other_months() {
        let tx = data();
        let view = ledger(&tx, "2026-01");
        assert_eq!(
            (view.income, view.expense, view.balance()),
            (75_000., 30_000., 45_000.)
        );
        assert_eq!(view.rows[0].id, 3);
    }
    #[test]
    fn negative_balance_and_empty_month() {
        let tx = data();
        assert_eq!(ledger(&tx, "").balance(), -5000.);
        assert_eq!(ledger(&tx, "2026-02").balance(), 0.);
    }
    #[test]
    fn retains_legacy_type_and_keys() {
        let encoded = serde_json::to_value(data()).unwrap();
        assert_eq!(encoded[0]["type"], "out");
        assert_eq!(encoded[1]["note"], "Đợt 1");
    }
}
