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
