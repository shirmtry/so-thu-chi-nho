use crate::{Kind, Transaction, dom::*, ledger};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static TRANSACTIONS: RefCell<Vec<Transaction>> = RefCell::new(load("tx", Vec::new()));
}

fn row(t: &Transaction) -> String {
    let (color, sign) = match t.kind {
        Kind::Income => ("#15803d", "+"),
        Kind::Expense => ("#b91c1c", "−"),
    };
    let date = t.date.split('-').rev().collect::<Vec<_>>().join("/");
    let note = if t.note.is_empty() {
        String::new()
    } else {
        format!(" · {}", escape(&t.note))
    };
    format!(
        r#"<li class="list-item"><div><b>{}</b>{note}<div class="muted">{}</div></div>
          <div class="row" style="gap:8px"><b style="color:{color}">{sign}{}</b><button class="btn sm danger" aria-label="Xóa giao dịch" data-del="{}">✕</button></div></li>"#,
        escape(&t.cat),
        escape(&date),
        vnd(t.amount),
        t.id
    )
}

fn render() {
    let month = value("month");
    TRANSACTIONS.with_borrow(|tx| {
        let view = ledger(tx,&month);
        text("s-in",vnd(view.income));
        text("s-out",vnd(view.expense));
        text("s-bal",vnd(view.balance()));
        style("s-bal","color",if view.balance()<0. {"#b91c1c"} else {""});
        if view.rows.is_empty() {
            let suffix = if month.is_empty() {""} else {" trong tháng này"};
            html("list",format!(r#"<div class="empty">Chưa có giao dịch nào{suffix}. Ghi khoản đầu tiên ở trên nhé!</div>"#));
        } else {
            let rows:String = view.rows.into_iter().map(row).collect();
            html("list",format!(r#"<ul class="list">{rows}</ul>"#));
        }
    });
}

#[wasm_bindgen(start)]
pub fn start() {
    set_value("date", &today());
    on("btn-add", "click", |_| {
        let amount = num("amount");
        if amount <= 0. {
            toast("Nhập số tiền lớn hơn 0");
            return;
        }
        let mut date = value("date");
        if date.is_empty() {
            date = today();
        }
        let kind = if value("type") == "in" {
            Kind::Income
        } else {
            Kind::Expense
        };
        TRANSACTIONS.with_borrow_mut(|tx| {
            let id = new_id(tx.iter().map(|t| t.id));
            tx.push(Transaction {
                id,
                date,
                amount,
                kind,
                cat: value("cat"),
                note: value("note").trim().to_owned(),
            });
            save("tx", tx);
        });
        set_value("amount", "");
        set_value("note", "");
        render();
        toast("Đã ghi giao dịch");
    });
    on("month", "change", |_| render());
    on("list", "click", |event| {
        let Some(id) = data(&event, "del").and_then(|s| s.parse::<u64>().ok()) else {
            return;
        };
        TRANSACTIONS.with_borrow_mut(|tx| {
            tx.retain(|t| t.id != id);
            save("tx", tx);
        });
        render();
        toast("Đã xóa");
    });
    render();
}
