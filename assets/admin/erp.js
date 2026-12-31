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

// The warehouse floor.
(() => {
  const { t, vi, fonts, el, money, short, link, empty, tile, board, words, trend, stat } = window.demo;
  fonts('family=Barlow+Condensed:wght@600;700;800&family=Barlow:wght@400;500;600;700&family=IBM+Plex+Mono:wght@400;600');
  vi({
    'Overview': 'Tổng quan', 'Stock value': 'Giá trị tồn kho', 'SKUs': 'Mã hàng', 'vs 30 days ago': 'so với 30 ngày trước', 'in {n} warehouses': 'trong {n} kho', '{n} with none left': '{n} ô đã hết', 'worth {n}': 'trị giá {n}', 'Below reorder point': 'Dưới mức đặt lại',
    'Orders to approve': 'Đơn mua chờ duyệt', 'Every bin, shelf by shelf': 'Từng ô kệ trong kho', 'Full height is twice the reorder point': 'Ô đầy bằng hai lần mức đặt lại',
    'In and out, last 30 days': 'Nhập và xuất 30 ngày', 'In': 'Nhập', 'Out': 'Xuất', 'Purchase orders': 'Đơn mua hàng', 'Latest movements': 'Biến động gần nhất',
    '{n} bins to reorder': '{n} ô cần đặt', 'sale': 'bán hàng', 'receipt': 'nhập kho', 'issue': 'xuất kho', 'transfer': 'chuyển kho', 'adjustment': 'điều chỉnh', 'purchase': 'mua hàng', 'return': 'hoàn hàng',
  });

  activeadmin.card('erp-board', {
    render(node, d) {
      const top = Math.max(1, ...d.flow.flatMap((f) => [f.in, f.out]));
      const side = (key, sign) => el('div', { class: `erp-side ${key}` }, d.flow.map((f) =>
        el('i', { title: `${f.day}: ${sign}${f[key]}` }, el('b', { style: `--v:${(f[key] / top) * 100}%` }))));
      board(node, 'erp',
        stat({ span: 3, cls: 'erp-plate', label: 'Stock value', mark: 'banknotes', value: `${short(d.value)} ₫`, change: trend(d.value, d.value_before), note: t('vs 30 days ago') }),
        stat({ span: 3, cls: 'erp-plate', label: 'SKUs', mark: 'qr-code', value: d.skus, note: t('in {n} warehouses', { n: d.warehouses.length }) }),
        stat({ span: 3, cls: `erp-plate${d.low > 0 ? ' hot' : ''}`, label: 'Below reorder point', mark: 'exclamation-triangle', value: d.low, note: t('{n} with none left', { n: d.out }) }),
        stat({ span: 3, cls: `erp-plate${d.waiting > 0 ? ' hot' : ''}`, label: 'Orders to approve', mark: 'clipboard-document-check', value: d.waiting, note: t('worth {n}', { n: `${short(d.waiting_total)} ₫` }) }),
        tile(12, [t('Every bin, shelf by shelf'), el('small', {}, t('Full height is twice the reorder point'))],
          el('div', { class: 'erp-houses' }, d.warehouses.map((w) => {
            const low = w.bins.filter((b) => b.quantity < b.reorder).length;
            return el('div', { class: 'erp-house' },
              el('h3', {}, w.name, el('small', {}, `${short(w.value)} ₫`)),
              el('div', { class: 'erp-rack' }, w.bins.map((b) => {
                const share = Math.min(100, Math.round((b.quantity / Math.max(1, b.reorder * 2)) * 100));
                const tone = b.quantity === 0 ? 'out' : b.quantity < b.reorder ? 'low' : 'ok';
                return el('a', { class: `erp-bin ${tone}`, style: `--v:${share}%`, href: `${window.demo.base()}/skus/${b.id}`, title: `${b.sku}: ${b.quantity} / ${b.reorder}`, 'aria-label': `${b.sku}: ${b.quantity} / ${b.reorder}` });
              })),
              el('p', { class: 'd-sub' }, t('{n} bins to reorder', { n: low })));
          }))),
        tile(8, [t('In and out, last 30 days'), el('small', {}, `${t('In')} ↑  ${t('Out')} ↓`)], side('in', '+'), side('out', '-'),
          el('div', { class: 'axis' }, el('span', {}, d.flow[0].day), el('span', {}, d.flow.at(-1).day))),
        tile(4, t('Purchase orders'), Object.keys(d.purchasing).length === 0 ? empty(t('Nothing here.')) : el('ul', { class: 'erp-pipe' }, Object.entries(d.purchasing).map(([status, [n, total]]) =>
          el('li', { class: status }, el('b', {}, n), el('span', {}, words(status)), el('code', {}, `${short(total)} ₫`))))),
        tile(12, t('Latest movements'), el('div', { style: 'overflow-x:auto' }, el('table', { class: 'd-grid erp-log' }, el('tbody', {}, d.latest.map((m) =>
          el('tr', {}, el('td', {}, link(`inventory_transactions/${m.id}`, m.sku ?? `#${m.id}`)), el('td', {}, words(m.reason)), el('td', {}, m.reference),
            el('td', { class: `n ${m.change < 0 ? 'neg' : 'pos'}` }, m.change > 0 ? `+${m.change}` : m.change))))))));
    },
  });
})();
