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
  const { t, vi, el, money, short, day, link, picture, chip, empty, tile, board, bars, initials, trend, figures, flow, table } = window.demo;
  vi({
    'Overview': 'Tổng quan', 'Revenue, last {n} days': 'Doanh thu {n} ngày qua', '{n} all time': 'tổng {n}',
    'Average order': 'Đơn trung bình', 'All-time sales': 'Tổng doanh thu',
    'Best sellers': 'Bán chạy', '{n} sold': 'đã bán {n}', 'Month by month': 'Theo từng tháng', 'When customers order': 'Khách đặt lúc nào', 'Vietnam time': 'giờ Việt Nam',
    'Running low': 'Sắp hết hàng', '{n} variants': '{n} phiên bản', 'Latest orders': 'Đơn mới nhất', 'Order': 'Đơn', 'Customer': 'Khách hàng',
    'Mon': 'T2', 'Tue': 'T3', 'Wed': 'T4', 'Thu': 'T5', 'Fri': 'T6', 'Sat': 'T7', 'Sun': 'CN',
    '{day}, {from} to {to} h: {n} orders': '{day}, {from} đến {to} giờ: {n} đơn',
  });
  const STAGES = [['pending', 'var(--d-warn)'], ['confirmed', 'var(--d-info)'], ['processing', 'var(--d-info)'], ['shipped', 'var(--d-accent)'], ['delivered', 'var(--d-good)']];
  const DAYS = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
  const TONE = { pending: 'warn', confirmed: 'info', processing: 'info', shipped: 'info', delivered: 'good', cancelled: 'bad' };

  activeadmin.card('shop-board', {
    render(node, d) {
      const busiest = Math.max(1, ...d.hours.flat());
      const versus = t('vs the {n} days before', { n: d.days });
      board(node, 'shop',
        tile(12, t('Order lifecycle'), flow(STAGES.map(([status, colour]) => [window.demo.words(status), d.stages[status] ?? 0, colour, 'orders']))),
        tile(8, t('Latest orders'), table([t('Order'), t('Customer'), t('Status'), t('Total')], d.latest.map((o) =>
          [link(`orders/${o.id}`, o.code), o.customer, chip(o.status, TONE[o.status] ?? 'neutral'), money(o.total)]), [3])),
        tile(4, t('Sales'), figures('ledger', [
          [t('Revenue, last {n} days', { n: d.days }), money(d.revenue), trend(d.revenue, d.previous), versus],
          [t('Orders'), d.count.toLocaleString('en-US'), trend(d.count, d.previous_count), t('{n} all time', { n: d.total_orders.toLocaleString('en-US') })],
          [t('Average order'), money(d.average), trend(d.average, d.previous_average), versus],
          [t('All-time sales'), `${short(d.total_revenue)} ₫`],
        ])),
        tile(8, t('Revenue, last {n} days', { n: d.days }), bars(d.daily, money)),
        tile(4, [t('Running low'), el('small', {}, t('{n} variants', { n: d.low_total }))],
          d.low.length === 0 ? empty(t('Nothing is running out.')) : table(null, d.low.map((v) =>
            [link(`product_variants/${v.id}`, v.sku), chip(v.stock, v.stock === 0 ? 'bad' : 'warn')]), [1])),
        tile(12, t('Best sellers'), el('ol', { class: 'shop-best' }, d.best.map((p) =>
          el('li', {}, link(`products/${p.id}`,
            p.image ? picture('products', p.id, 'image', { class: 'shop-thumb' }) : el('span', { class: 'shop-thumb' }, initials(p.name)),
            el('span', {}, el('strong', {}, p.name), el('span', { class: 'd-sub' }, t('{n} sold', { n: p.units })))))))),
        tile(7, t('Month by month'), bars(d.months, (n) => `${short(n)} ₫`)),
        tile(5, [t('When customers order'), el('small', {}, t('Vietnam time'))],
          el('div', { class: 'shop-heat' }, d.hours.flatMap((row, day) => [
            el('span', {}, t(DAYS[day])),
            ...row.map((n, block) => el('i', { style: `--v:${Math.round((n / busiest) * 100)}%`, title: t('{day}, {from} to {to} h: {n} orders', { day: t(DAYS[day]), from: block * 3, to: block * 3 + 3, n }) })),
          ]), el('span'), [0, 3, 6, 9, 12, 15, 18, 21].map((h) => el('em', {}, `${h}h`)))));
    },
  });
})();
