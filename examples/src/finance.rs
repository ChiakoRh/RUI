//! A finance window: cash flow, transactions and a budget.

use ryuko::{
    App, AppDesc, BoxOpts, ButtonOpts, ButtonVariant, ChartOpts, GridColumn, GridOpts, GridState,
    MetricOpts, MoneyOpts, ProgressOpts, Series, Size, TextAlign, Token,
};

struct Transaction {
    date: &'static str,
    payee: &'static str,
    category: &'static str,
    amount: &'static str,
}

fn main() {
    let mut app = App::new(AppDesc::new("Ryuko Finance").size(1120, 720));

    let income: [f32; 12] = [
        8.2, 7.9, 8.6, 9.1, 8.8, 9.4, 9.0, 9.7, 10.1, 9.6, 10.4, 11.2,
    ];
    let spend: [f32; 12] = [6.1, 5.8, 6.4, 6.9, 6.2, 7.1, 6.6, 7.4, 6.9, 7.2, 7.8, 8.1];
    let transactions = [
        Transaction {
            date: "Dec 03",
            payee: "Northwind Studio",
            category: "Contract",
            amount: "+4,200.00",
        },
        Transaction {
            date: "Dec 03",
            payee: "Hetzner",
            category: "Hosting",
            amount: "-48.00",
        },
        Transaction {
            date: "Dec 02",
            payee: "Metro Card",
            category: "Travel",
            amount: "-32.50",
        },
        Transaction {
            date: "Dec 02",
            payee: "Paper Supply",
            category: "Office",
            amount: "-86.40",
        },
        Transaction {
            date: "Dec 01",
            payee: "Pension",
            category: "Savings",
            amount: "-900.00",
        },
        Transaction {
            date: "Nov 30",
            payee: "Café Lumen",
            category: "Meals",
            amount: "-18.20",
        },
    ];
    let mut selected = GridState::new(transactions.len());
    let mut rent = 1450.0f64;

    while app.frame(|ui| {
        let edge = ui.token_color(Token::Border);
        ui.column(
            BoxOpts::new()
                .width(Size::Fill)
                .height(Size::Fill)
                .pad(24.0)
                .gap(16.0),
            |ui| {
                ui.row(BoxOpts::new().width(Size::Fill).gap(12.0), |ui| {
                    ui.column(BoxOpts::new().width(Size::Grow(1.0)).gap(2.0), |ui| {
                        ui.heading("Finance", 1);
                        ui.muted("December, all accounts");
                    });
                    ui.button("Import", ButtonOpts::new().variant(ButtonVariant::Outline));
                    ui.button(
                        "New entry",
                        ButtonOpts::new().variant(ButtonVariant::Primary),
                    );
                });

                ui.row(BoxOpts::new().width(Size::Fill).gap(12.0), |ui| {
                    for (label, value, opts) in [
                        (
                            "Balance",
                            "$24,810",
                            MetricOpts::new().delta(6.4).delta_label("this month"),
                        ),
                        ("Income", "$11,240", MetricOpts::new().delta(7.8)),
                        (
                            "Spend",
                            "$8,090",
                            MetricOpts::new().delta(-2.1).lower_is_better(true),
                        ),
                    ] {
                        ui.boxed(
                            BoxOpts::new().width(Size::Grow(1.0)).pad(14.0).radius(10.0),
                            |ui| {
                                ui.metric(label, value, opts);
                            },
                        );
                    }
                });

                ui.boxed(
                    BoxOpts::new().width(Size::Fill).pad(16.0).radius(10.0),
                    |ui| {
                        ui.secondary("Cash flow, in thousands");
                        ui.line_chart(
                            "flow",
                            &[
                                Series::new(&income).name("Income"),
                                Series::new(&spend).name("Spend"),
                            ],
                            ChartOpts::new().height(170.0).area(true),
                        );
                    },
                );

                ui.row(BoxOpts::new().width(Size::Fill).gap(16.0), |ui| {
                    ui.column(BoxOpts::new().width(Size::Grow(1.0)).gap(8.0), |ui| {
                        ui.secondary("Transactions");
                        ui.data_grid(
                            "transactions",
                            &[
                                GridColumn::new("Date").width(90.0),
                                GridColumn::new("Payee").width(180.0),
                                GridColumn::new("Category").width(120.0),
                                GridColumn::new("Amount").align(TextAlign::End),
                            ],
                            transactions.len() as i32,
                            &mut selected,
                            GridOpts::new()
                                .striped(true)
                                .selectable(true)
                                .height(Size::Px(220.0)),
                            |ui, row, _| {
                                let entry = &transactions[row as usize];
                                ui.grid_cell_text(entry.date);
                                ui.grid_cell_text(entry.payee);
                                ui.grid_cell_text(entry.category);
                                ui.grid_cell_text(entry.amount);
                            },
                        );
                    });

                    ui.column(
                        BoxOpts::new()
                            .width(Size::Px(300.0))
                            .pad(16.0)
                            .gap(10.0)
                            .radius(10.0)
                            .border(1.0, edge),
                        |ui| {
                            ui.secondary("Budget");
                            for (label, used, total) in [
                                ("Rent", 1450.0, 1450.0),
                                ("Food", 420.0, 700.0),
                                ("Travel", 180.0, 400.0),
                                ("Office", 240.0, 300.0),
                            ] {
                                ui.progress(
                                    used / total,
                                    ProgressOpts::new().label(label).show_value(true),
                                );
                            }
                            ui.gap(4.0);
                            ui.money_input(
                                "rent",
                                &mut rent,
                                MoneyOpts::new().label("Rent").symbol("$"),
                            );
                            ui.muted("Rent is paid on the 1st.");
                        },
                    );
                });
            },
        );
    }) {}
}
