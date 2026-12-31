# Six admin panels: an ActiveAdmin demo

Built with [`activeadmin`](https://crates.io/crates/activeadmin) on Loco and Postgres. Each panel
has its own sign-in page, colours, screens and business rules.

| Panel | Address | Start with |
| --- | --- | --- |
| E-commerce | `/admin-ecommerce` | Fulfilment board, catalog, stock report |
| SaaS | `/admin-saas` | Revenue at risk, plan changes, invoices |
| HR | `/admin-hr` | Org chart, attendance map, leave, payroll |
| CMS | `/admin-cms` | Editorial desk, search preview |
| ERP | `/admin-erp` | Purchasing, stock matrix |
| Education | `/admin-education` | This week, gradebook, enrollments |

## Run it locally

```sh
docker run -d --name demo-pg -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=demo \
  -p 127.0.0.1:5433:5432 postgres:17
cargo run -- start
```

Open <http://localhost:5150>. An empty database is filled on the first start, with
three accounts:

| Account | Can |
| --- | --- |
| `admin@example.com` | do everything |
| `staff@example.com` | do the daily work |
| `viewer@example.com` | only look |

All use the password in `DEMO_PASSWORD` (`demo1234` unless set). Add
`?locale=vi` for Vietnamese. Another database: set `DATABASE_URL`.

## Public demo

With `DEMO_RESET_HOURS` set, the app puts the data back on every start and every
few hours, removes any other account, keeps staff accounts read only and shows
the sign-in details on the front page.

**This empties every table but `users`: give the demo a database of its own.**

`render.yaml` deploys it to Render with a Supabase database:

1. Create a new Supabase project and turn its Data API off.
2. Copy the **Session pooler** string (port 5432) and add `?sslmode=require`.
3. In Render choose **New → Blueprint** and paste the string as `DATABASE_URL`.

Render makes `JWT_SECRET` itself. Elsewhere, set a base64 one:
`openssl rand -base64 48`.

A database that ran an earlier version of this demo has different migrations:
drop its tables first, or use a new project.

## In every panel

Comments and history on a record, a lock while somebody edits it, saved views,
live updates, and a bell for work waiting on an admin. Lists export to CSV;
customers, students, suppliers, SaaS users and holidays also import.

## Every day

The public demo does this itself at each reset. Elsewhere, run it once a day from
cron or a scheduler. A second run changes nothing.

```sh
cargo loco task daily
```

It publishes scheduled posts, ends trials, bills renewals, marks late invoices
and tuition, and expires contracts.

## Look

The six panels share one system: type, spacing, controls and components are
in `assets/admin/base.css` and `base.js`. Each panel sets its accent
colours in `assets/admin/<panel>.css`, orders its own menu in
`src/admin/<panel>/mod.rs`, and draws its dashboard in `<panel>.js` from the data
in `src/admin/<panel>/dashboard.rs`. The look follows TailAdmin. The font comes from Google Fonts, with
system faces as the fallback.

The charts want older data than the demo records start with. A public demo adds
it itself; elsewhere, once (it only adds):

```sh
cargo run -- task seed_history
```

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

Tests need a Postgres database they may wipe:

```sh
DATABASE_URL=postgres://postgres:postgres@localhost:5433/demo_test cargo test
```
