use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection().execute_unprepared(UP).await.map(drop)
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let down = "DROP TABLE IF EXISTS admin_notifications, admin_comments, assets, reviews, \
                    order_items, orders, customers, product_tags, tags, products, categories CASCADE";
        m.get_connection().execute_unprepared(down).await.map(drop)
    }
}

const UP: &str = r#"
CREATE TABLE categories (
    id SERIAL PRIMARY KEY,
    name VARCHAR NOT NULL,
    parent_id INTEGER REFERENCES categories (id) ON DELETE SET NULL,
    position INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE products (
    id SERIAL PRIMARY KEY,
    name VARCHAR NOT NULL,
    sku VARCHAR NOT NULL UNIQUE,
    category_id INTEGER REFERENCES categories (id) ON DELETE SET NULL,
    status VARCHAR NOT NULL DEFAULT 'draft',
    price_cents BIGINT NOT NULL DEFAULT 0,
    stock INTEGER NOT NULL DEFAULT 0,
    rating INTEGER NOT NULL DEFAULT 0,
    featured BOOLEAN NOT NULL DEFAULT FALSE,
    color VARCHAR,
    image VARCHAR,
    description TEXT,
    released_on DATE,
    deleted_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE tags (
    id SERIAL PRIMARY KEY,
    name VARCHAR NOT NULL UNIQUE
);
CREATE TABLE product_tags (
    product_id INTEGER NOT NULL REFERENCES products (id) ON DELETE CASCADE,
    tag_id INTEGER NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    PRIMARY KEY (product_id, tag_id)
);
CREATE TABLE customers (
    id SERIAL PRIMARY KEY,
    name VARCHAR NOT NULL,
    email VARCHAR NOT NULL,
    phone VARCHAR,
    city VARCHAR,
    tier VARCHAR NOT NULL DEFAULT 'standard',
    latitude DOUBLE PRECISION,
    longitude DOUBLE PRECISION,
    avatar VARCHAR,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE orders (
    id SERIAL PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE,
    customer_id INTEGER NOT NULL REFERENCES customers (id) ON DELETE CASCADE,
    stage VARCHAR NOT NULL DEFAULT 'new',
    total_cents BIGINT NOT NULL DEFAULT 0,
    paid BOOLEAN NOT NULL DEFAULT FALSE,
    placed_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    deliver_on DATE,
    note TEXT
);
CREATE TABLE order_items (
    id SERIAL PRIMARY KEY,
    order_id INTEGER NOT NULL REFERENCES orders (id) ON DELETE CASCADE,
    product_id INTEGER NOT NULL REFERENCES products (id),
    quantity INTEGER NOT NULL DEFAULT 1,
    unit_price_cents BIGINT NOT NULL DEFAULT 0
);
CREATE TABLE reviews (
    id SERIAL PRIMARY KEY,
    product_id INTEGER NOT NULL REFERENCES products (id) ON DELETE CASCADE,
    customer_id INTEGER NOT NULL REFERENCES customers (id) ON DELETE CASCADE,
    rating INTEGER NOT NULL DEFAULT 5,
    title VARCHAR NOT NULL,
    body TEXT,
    approved BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE assets (
    id SERIAL PRIMARY KEY,
    name VARCHAR NOT NULL,
    file VARCHAR NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE admin_comments (
    id SERIAL PRIMARY KEY,
    tenant_key VARCHAR NOT NULL,
    resource VARCHAR NOT NULL,
    record_id VARCHAR NOT NULL,
    user_pid VARCHAR NOT NULL,
    body TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX idx_admin_comments ON admin_comments (tenant_key, resource, record_id, id);
CREATE TABLE admin_notifications (
    id BIGSERIAL PRIMARY KEY,
    recipient_pid VARCHAR NOT NULL,
    title VARCHAR NOT NULL,
    body TEXT,
    level VARCHAR NOT NULL,
    resource VARCHAR,
    record_id VARCHAR,
    created_at TIMESTAMPTZ NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    read_at TIMESTAMPTZ
);
CREATE INDEX idx_admin_notifications ON admin_notifications (recipient_pid, expires_at);
"#;
