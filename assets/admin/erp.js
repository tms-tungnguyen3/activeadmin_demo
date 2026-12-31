(() => {
  const { el, money, link, meter, empty, workflow, t } = window.demo;

  activeadmin.field('purchase-steps', workflow(
    ['draft', 'submitted', 'approved', 'partial', 'received'],
    { draft: 'neutral', submitted: 'warn', approved: 'info', partial: 'warn', received: 'good', canceled: 'bad' },
    ['canceled'],
  ));

  // Quantity against the point at which to order again.
  activeadmin.field('reorder-bar', {
    show(node, value, info) {
      const at = info?.record?.reorder_at ?? 10;
      const tone = value === 0 ? 'bad' : value < at ? 'warn' : 'good';
      node.append(meter(value / Math.max(1, at * 4), tone, t('{value} / reorder at {at}', { value, at })));
    },
  });

  activeadmin.page('stock-matrix', {
    render(node, data, { reload }) {
      node.append(el('section', { class: 'd-panel' },
        el('div', { class: 'd-row', style: 'margin-bottom:.75rem' },
          el('button', { class: 'd-button', type: 'button', onclick: () => reload(data.low_only ? {} : { low: '1' }) },
            t(data.low_only ? 'Show every SKU' : 'Show only what needs ordering')),
          el('span', { class: 'd-sub' }, t('{n} SKUs · {value} on hand', { n: data.rows.length, value: money(data.value) }))),
        data.rows.length === 0 ? empty(t('Every SKU is above its reorder point.')) : el('table', { class: 'd-grid erp-matrix' },
          el('thead', {}, el('tr', {}, el('th', {}, 'SKU'), el('th', {}, t('Product')),
            data.warehouses.map((w) => el('th', { class: 'n' }, w)), el('th', { class: 'n' }, t('Total')))),
          el('tbody', {}, data.rows.map((row) => el('tr', {},
            el('td', { class: 'erp-code' }, link(`skus/${row.id}`, row.sku)),
            el('td', {}, row.product),
            row.cells.map((c) => el('td', { class: `n ${c === null ? '' : c.quantity === 0 ? 'out' : c.quantity < c.reorder ? 'low' : ''}` }, c === null ? '—' : c.quantity)),
            el('td', { class: 'n' }, row.cells.reduce((sum, c) => sum + (c?.quantity ?? 0), 0))))))));
    },
  });
})();
