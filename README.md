# Six admin panels in one Loco app

Demo built with [`activeadmin`](https://crates.io/crates/activeadmin). Each panel
has its own sign-in page, colours, screens and business rules.

| Panel | Address | Start with |
| --- | --- | --- |
| E-commerce | `/admin-ecommerce` | Fulfilment board, catalog, stock report |
| SaaS | `/admin-saas` | Revenue at risk, plan changes, invoices |
| HR | `/admin-hr` | Org chart, attendance map, leave, payroll |
| CMS | `/admin-cms` | Editorial desk, search preview |
| ERP | `/admin-erp` | Purchasing, stock matrix |
| Education | `/admin-education` | This week, gradebook, enrollments |

## Run it

```sh
cargo loco db migrate                             # creates the database
cargo loco task seed_demo password:<a password>   # sample data and demo accounts
cargo loco start
```

Open <http://localhost:5150>. The seed creates `demo@example.com` (admin),
`staff@example.com` and `viewer@example.com`. Add `?locale=vi` for Vietnamese.

## Every day

Run this once a day, from cron or a scheduler. A second run changes nothing.

```sh
cargo loco task daily
```

It publishes scheduled posts, ends trials, bills renewals, marks late invoices
and tuition, and expires contracts.

## Rules that cross screens

- The shop and the ERP warehouses share one stock ledger (`src/admin/stock.rs`).
- Creating an order creates its payment; only paid or cash-on-delivery orders ship.
- A plan change mid-period invoices the difference or keeps it as credit.
- Leave counts working days, holidays aside; payroll deducts unpaid leave and
  unexplained absence.
- A certificate needs a published grade of 50 and 80% attendance.

Statuses change only through their buttons.

## Layout

`src/admin/<panel>/` holds each panel, `assets/admin/` its CSS and JavaScript
(compiled into the binary, so restart after editing), `config/locales/vi.yml`
the Vietnamese labels.

```sh
cargo test
```
