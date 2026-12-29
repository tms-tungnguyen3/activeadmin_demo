# Lumen Store: an ActiveAdmin demo

A sample shop managed with [ActiveAdmin](https://activeadmin.netlify.app), on
Loco and Postgres.

| Account | Can |
| --- | --- |
| `admin@example.com` | do everything |
| `viewer@example.com` | only look |

Both use the password in `DEMO_PASSWORD` (`demo1234` unless set).

## What to try

- **Dashboard:** figures with trends, area, donut and column charts, latest orders.
- **Products:** scopes, filters, photo grid, inline and bulk editing, CSV export and
  import, trash with undo, versions, edit locks, reviews edited in the product form.
- **Orders:** table, kanban board and calendar, "Mark delivered" (sends a
  notification), comments and history.
- **Categories:** a tree. **Customers:** photos and a map. **Media library.**
- Saved views, search everywhere (⌘K), dark mode, English and Vietnamese.

## Looks

The panel is styled after TailAdmin. `DEMO_THEME=shadcn` gives a look after
shadcn-admin, and `DEMO_THEME=default` the panel's own. The styles are in
`src/admin/themes/` and only imitate those templates. Their fonts load from
Google Fonts.

## Run it locally

```sh
docker run -d --name demo-pg -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=demo \
  -p 127.0.0.1:5433:5432 postgres:17
cargo run -- start
```

Open <http://localhost:5150>. Another database: set `DATABASE_URL`.

## Deploy to Render with Supabase

1. Create a **new** Supabase project, used by this demo only: the demo empties its
   tables when it resets.
2. In **Project Settings → Data API**, turn the Data API off. The app does not use
   it, and with it on, the tables (users included) can be read with the project's
   public key.
3. Press **Connect** and copy the **Session pooler** string (port 5432). Add
   `?sslmode=require`.
4. Push this folder to GitHub. In Render choose **New → Blueprint**, pick the
   repository and paste the string as `DATABASE_URL`.

The tables and sample data are created on the first start.
Render makes `JWT_SECRET` itself. Elsewhere, set a base64 one:
`openssl rand -base64 48`.

On free plans: Render sleeps after a while without visitors, and keeps no files, so
uploads vanish on restart (sample pictures are drawn again). Supabase pauses a
project that is left unused.

A custom domain: set `PUBLIC_URL` to it, so grid photos load from there.
