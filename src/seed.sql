TRUNCATE categories, products, tags, product_tags, customers, orders, order_items, reviews, assets,
    admin_comments, admin_notifications, admin_changes, admin_views, admin_locks, admin_versions
    RESTART IDENTITY CASCADE;

INSERT INTO categories (id, name, parent_id, position) VALUES
 (1,'Home',NULL,1),(2,'Lighting',1,1),(3,'Kitchen',1,2),(4,'Workspace',NULL,2),
 (5,'Desks and chairs',4,1),(6,'Audio',4,2),(7,'Travel',NULL,3);
SELECT setval('categories_id_seq', 7);

INSERT INTO tags (name) VALUES ('New'),('Bestseller'),('Eco'),('Gift'),('Limited');

WITH p(name, category, price, color) AS (VALUES
 ('Arc Desk Lamp',2,8900,'#6366f1'),('Halo Pendant',2,14900,'#f59e0b'),('Ember Floor Lamp',2,21900,'#ef4444'),
 ('Pebble Night Light',2,2900,'#10b981'),('Pour-over Kettle',3,6400,'#0ea5e9'),('Stone Mug Set',3,3600,'#78716c'),
 ('Walnut Cutting Board',3,4800,'#a16207'),('Ceramic French Press',3,5200,'#14b8a6'),('Oak Standing Desk',5,64900,'#b45309'),
 ('Mesh Task Chair',5,32900,'#334155'),('Monitor Riser',5,7900,'#8b5cf6'),('Felt Desk Mat',5,3400,'#64748b'),
 ('Studio Headphones',6,19900,'#111827'),('Shelf Speaker',6,24900,'#db2777'),('Wireless Earbuds',6,12900,'#2563eb'),
 ('USB Microphone',6,10900,'#059669'),('Weekender Bag',7,15900,'#92400e'),('Steel Bottle',7,2800,'#0891b2'),
 ('Passport Wallet',7,4200,'#7c3aed'),('Packing Cubes',7,3100,'#e11d48'))
INSERT INTO products (name, sku, category_id, status, price_cents, stock, rating, featured, color, image, description, released_on, created_at)
SELECT name, 'LM-' || lpad(n::text, 4, '0'), category,
    CASE WHEN n % 9 = 0 THEN 'draft' WHEN n % 13 = 0 THEN 'archived' ELSE 'active' END,
    price, CASE WHEN n % 11 = 0 THEN 0 ELSE (n * 37) % 120 END, 3 + n % 3, n % 5 = 1, color,
    'station/products/image/seed-' || n || '/photo.png',
    '<p>The <strong>' || name || '</strong> is made in small batches and built to last.</p><ul><li>Two year warranty</li><li>Free returns for 30 days</li></ul>',
    current_date - n * 17, now() - (n || ' days')::interval
FROM (SELECT *, (row_number() OVER ())::int AS n FROM p) p;

INSERT INTO product_tags SELECT p.id, t.id FROM products p JOIN tags t ON (p.id + t.id) % 4 = 0;

WITH c(name, city, lat, lng) AS (VALUES
 ('Mai Tran','Hanoi',21.0285,105.8542),('Liam Carter','London',51.5072,-0.1276),('Sofia Rossi','Milan',45.4642,9.19),
 ('Kenji Sato','Tokyo',35.6762,139.6503),('Amara Okafor','Lagos',6.5244,3.3792),('Noah Schmidt','Berlin',52.52,13.405),
 ('Linh Pham','Da Nang',16.0544,108.2022),('Emma Laurent','Paris',48.8566,2.3522),('Diego Ramos','Madrid',40.4168,-3.7038),
 ('Priya Nair','Bangalore',12.9716,77.5946),('Oliver Brown','Sydney',-33.8688,151.2093),('An Nguyen','Ho Chi Minh City',10.8231,106.6297))
INSERT INTO customers (name, email, phone, city, tier, latitude, longitude, avatar, created_at)
SELECT name, lower(replace(name, ' ', '.')) || '@example.com', '+00 555 01' || lpad(n::text, 2, '0'), city,
    CASE n % 3 WHEN 0 THEN 'gold' WHEN 1 THEN 'standard' ELSE 'silver' END, lat, lng,
    'station/customers/avatar/seed-' || n || '/photo.png', now() - (n * 23 || ' days')::interval
FROM (SELECT *, (row_number() OVER ())::int AS n FROM c) c;

INSERT INTO orders (code, customer_id, stage, paid, placed_at, deliver_on, note)
SELECT 'ORD-' || (1000 + n), 1 + (n * 7) % 12,
    CASE WHEN n > 20 THEN CASE WHEN n % 11 = 0 THEN 'cancelled' ELSE 'delivered' END
         ELSE (ARRAY['new','packing','shipped','delivered'])[1 + n % 4] END,
    n % 6 <> 0, now() - (n * n * 0.012 || ' days')::interval - (n || ' hours')::interval,
    (now() - (n * n * 0.012 || ' days')::interval)::date + 3 + n % 5,
    CASE WHEN n % 8 = 0 THEN 'Leave at the front desk.' END
FROM generate_series(1, 120) n;

INSERT INTO order_items (order_id, product_id, quantity, unit_price_cents)
SELECT o.id, p.id, 1 + (o.id + i) % 3, p.price_cents
FROM orders o CROSS JOIN generate_series(1, 3) i
JOIN products p ON p.id = 1 + (o.id * 3 + i * 7) % 20
WHERE i <= 1 + o.id % 3;

UPDATE orders o SET total_cents = (SELECT SUM(quantity * unit_price_cents) FROM order_items i WHERE i.order_id = o.id);

INSERT INTO reviews (product_id, customer_id, rating, title, body, approved, created_at)
SELECT 1 + (n * 3) % 20, 1 + (n * 5) % 12, 3 + n % 3,
    (ARRAY['Exactly what I hoped for','Well made','Good, with one catch','Would buy again'])[1 + n % 4],
    'It arrived on time and has been in daily use since.', n % 4 <> 0, now() - (n || ' days')::interval
FROM generate_series(1, 30) n;

INSERT INTO assets (name, file) SELECT 'Product photo ' || n, 'station/assets/file/seed-' || n || '/photo.png'
FROM generate_series(1, 6) n;
