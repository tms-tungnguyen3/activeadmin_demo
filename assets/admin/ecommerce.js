(() => {
  const { el, money, day, link, button, chip, initials, empty, workflow, t } = window.demo;

  activeadmin.field('order-steps', workflow(
    ['pending', 'confirmed', 'processing', 'shipped', 'delivered'],
    { pending: 'warn', confirmed: 'info', processing: 'info', shipped: 'info', delivered: 'good', cancelled: 'bad', refunded: 'neutral' },
    ['cancelled', 'refunded'],
  ));

  // The catalog as a shop window.
  activeadmin.view('catalog', {
    render(node, rows, { href }) {
      const shot = (row) => row.image
        ? window.demo.picture('products', row.id, 'image', { class: 'shop-shot', loading: 'lazy' })
        : el('span', { class: 'shop-shot', 'aria-hidden': 'true' }, initials(row.name));
      node.append(el('div', { class: 'shop-catalog' }, rows.map((row) =>
        el('a', { class: 'shop-item', href: href(row.id) },
          shot(row),
          el('div', {},
            el('strong', {}, row.name),
            el('span', { class: 'd-sub' }, row.price ? t('from {price}', { price: money(row.price) }) : t('No price')),
            chip(row.active ? 'on sale' : 'hidden', row.active ? 'good' : 'neutral'))))));
    },
  });

  // Orders waiting on us, one column per stage, moved along in place.
  activeadmin.page('fulfilment', {
    render(node, data, { reload }) {
      node.append(el('div', { class: 'd-columns' }, data.stages.map((stage) =>
        el('section', { class: 'd-column' },
          el('h2', {}, t(stage.label), el('span', {}, stage.total)),
          stage.orders.length === 0 ? empty(t('Nothing waiting here.')) : stage.orders.map((order) =>
            el('article', { class: 'd-ticket' },
              el('header', {}, link(`orders/${order.id}`, order.code), el('span', { class: 'd-sub' }, day(order.at))),
              el('div', {}, order.customer),
              order.payment && (order.payment.paid ? chip('paid', 'good')
                : order.payment.method === 'cod' ? chip('cash on delivery', 'neutral')
                  : chip(t('{method} not paid', { method: t(order.payment.method) }), 'bad')),
              order.lines.map((line) => el('small', {}, `${line.quantity} × ${line.sku}`)),
              el('footer', {}, el('strong', {}, money(order.total)), button(stage.next, 'orders', stage.action, order.id, reload))))))));
    },
  });
})();

(() => {
  const { el, money, link, chip, empty, t } = window.demo;

  activeadmin.page('stock-report', {
    render(node, data) {
      node.append(el('section', { class: 'd-panel' },
        el('h2', {}, t('{units} units on the shelves, worth {value}', { units: data.units.toLocaleString(), value: money(data.value) })),
        data.low.length === 0 ? empty(t('Nothing is running out.')) : el('table', { class: 'd-grid' },
          el('thead', {}, el('tr', {}, ['SKU', 'Product', 'Left'].map((h) => el('th', {}, t(h))))),
          el('tbody', {}, data.low.map((v) => el('tr', {},
            el('td', {}, link(`product_variants/${v.id}`, v.sku)),
            el('td', {}, v.product),
            el('td', {}, chip(v.stock, v.stock === 0 ? 'bad' : 'warn'))))))));
    },
  });
})();

// The front page of the shop.
(() => {
  const { t, vi, fonts, el, money, short, link, picture, chip, empty, tile, board, bars, initials, icon, trend, stat } = window.demo;
  fonts('family=Bricolage+Grotesque:opsz,wght@12..96,600;12..96,800&family=Be+Vietnam+Pro:wght@400;500;600;700');
  vi({
    'Overview': 'Tổng quan', 'Sales in the last {n} days': 'Doanh thu {n} ngày qua', 'Orders': 'Số đơn', '{n} all time': 'tổng {n}', '{n} of it in the last {days} days': '{n} trong {days} ngày qua',
    'Average order': 'Đơn trung bình', 'All-time sales': 'Tổng doanh thu', 'All orders': 'Tổng số đơn',
    'Orders on the move': 'Đơn đang chạy', 'Best sellers': 'Bán chạy', '{n} sold': 'đã bán {n}',
    'Month by month': 'Theo từng tháng', 'When customers order': 'Khách đặt lúc nào', 'Vietnam time': 'giờ Việt Nam',
    'Running low': 'Sắp hết hàng', '{n} variants': '{n} phiên bản', 'Latest orders': 'Đơn mới nhất',
    'Mon': 'T2', 'Tue': 'T3', 'Wed': 'T4', 'Thu': 'T5', 'Fri': 'T6', 'Sat': 'T7', 'Sun': 'CN',
    '{day}, {from} to {to} h: {n} orders': '{day}, {from} đến {to} giờ: {n} đơn',
  });
  const STAGES = [['pending', 'var(--d-warn)'], ['confirmed', 'var(--d-accent-2)'], ['processing', 'var(--d-info)'], ['shipped', 'var(--d-accent)'], ['delivered', 'var(--d-good)']];
  const ICONS = { pending: 'clock', confirmed: 'check-circle', processing: 'archive-box', shipped: 'truck', delivered: 'check-badge' };
  const DAYS = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
  const TONE = { pending: 'warn', confirmed: 'info', processing: 'info', shipped: 'info', delivered: 'good', cancelled: 'bad' };

  activeadmin.card('shop-board', {
    render(node, d) {
      const busiest = Math.max(1, ...d.hours.flat());
      board(node, 'shop',
        el('section', { class: 'tile s8 shop-hero' },
          el('h2', {}, t('Sales in the last {n} days', { n: d.days })),
          el('div', { class: 'big' }, money(d.revenue)),
          el('div', { class: 'shop-hero-line' }, trend(d.revenue, d.previous), el('span', {}, t('vs the {n} days before', { n: d.days }))),
          bars(d.daily, money, 'var(--shop-sun)')),
        el('div', { class: 's4 shop-sides' },
          stat({ span: 12, label: 'Orders', mark: 'shopping-bag', value: d.count.toLocaleString('en-US'), change: trend(d.count, d.previous_count), note: t('{n} all time', { n: d.total_orders.toLocaleString('en-US') }) }),
          stat({ span: 12, label: 'Average order', mark: 'receipt-percent', value: `${short(d.average)} ₫`, change: trend(d.average, d.previous_average), note: t('vs the {n} days before', { n: d.days }) }),
          stat({ span: 12, label: 'All-time sales', mark: 'banknotes', value: `${short(d.total_revenue)} ₫`, note: t('{n} of it in the last {days} days', { n: `${short(d.revenue)} ₫`, days: d.days }) })),
        tile(12, t('Orders on the move'),
          el('div', { class: 'shop-belt' }, STAGES.map(([status, colour]) =>
            el('a', { class: 'shop-crate', style: `--c:${colour}`, href: `${window.demo.base()}/orders` },
              el('b', {}, d.stages[status] ?? 0), el('span', {}, icon(ICONS[status]), window.demo.words(status)))))),
        tile(12, t('Best sellers'),
          el('div', { class: 'shop-best' }, d.best.map((p, i) =>
            link(`products/${p.id}`,
              p.image ? picture('products', p.id, 'image', { class: 'shop-thumb' }) : el('span', { class: 'shop-thumb' }, initials(p.name)),
              el('b', { class: 'shop-place' }, i + 1),
              el('strong', {}, p.name), el('span', { class: 'd-sub' }, t('{n} sold', { n: p.units })))))),
        tile(7, t('Month by month'), el('div', { style: '--h:11rem' }, bars(d.months, (n) => `${short(n)} ₫`))),
        tile(5, [t('When customers order'), el('small', {}, t('Vietnam time'))],
          el('div', { class: 'shop-heat' }, d.hours.flatMap((row, day) => [
            el('span', {}, t(DAYS[day])),
            ...row.map((n, block) => el('i', { style: `--v:${Math.round((n / busiest) * 100)}%`, title: t('{day}, {from} to {to} h: {n} orders', { day: t(DAYS[day]), from: block * 3, to: block * 3 + 3, n }) })),
          ]), el('span'), [0, 3, 6, 9, 12, 15, 18, 21].map((h) => el('em', {}, `${h}h`)))),
        tile(4, [t('Running low'), el('small', {}, t('{n} variants', { n: d.low_total }))],
          d.low.length === 0 ? empty(t('Nothing is running out.')) : el('ul', { class: 'shop-low' }, d.low.map((v) =>
            el('li', {}, link(`product_variants/${v.id}`, v.sku), chip(v.stock, v.stock === 0 ? 'bad' : 'warn'))))),
        tile(8, t('Latest orders'), el('div', { style: 'overflow-x:auto' }, el('table', { class: 'd-grid' }, el('tbody', {}, d.latest.map((o) =>
          el('tr', {}, el('td', {}, link(`orders/${o.id}`, o.code)), el('td', {}, o.customer),
            el('td', {}, chip(o.status, TONE[o.status] ?? 'neutral')), el('td', { class: 'n' }, money(o.total)))))))));
    },
  });
})();
