(() => {
  const { el, money, short, day, link, button, chip, meter, empty, workflow, t } = window.demo;

  activeadmin.field('subscription-state', workflow(
    ['trialing', 'active'],
    { trialing: 'info', active: 'good', past_due: 'warn', canceled: 'bad', expired: 'neutral' },
    ['past_due', 'canceled', 'expired'],
  ));

  // How much of a 14 day trial is left.
  activeadmin.field('trial-clock', {
    show(node, value) {
      if (!value) return node.append('—');
      const left = Math.ceil((new Date(value) - Date.now()) / 86400000);
      node.append(left < 0 ? el('span', { class: 'd-sub' }, t('ended {day}', { day: day(value) }))
        : meter(left / 14, left <= 3 ? 'warn' : 'info', t('{n} days left', { n: left })));
    },
  });

  activeadmin.page('revenue', {
    render(node, data, { reload }) {
      const top = Math.max(1, ...data.plans.map((p) => p.mrr));
      node.append(
        el('div', { class: 'saas-plans' }, data.plans.map((plan) =>
          el('article', { class: 'saas-plan' },
            el('h2', {}, plan.name),
            el('div', { class: 'saas-price' }, short(plan.price), ' ₫', el('span', { class: 'd-sub' }, t(plan.interval === 'yearly' ? 'per year' : 'per month'))),
            el('ul', {}, plan.features.map((f) => el('li', {}, `${f.limit ?? '∞'} ${f.name}`))),
            el('strong', {}, t('{n} paying', { n: plan.subscribers })),
            meter(plan.mrr / top, 'info', t('{n} MRR', { n: `${short(plan.mrr)} ₫` }))))),
        el('section', { class: 'd-panel' },
          el('h2', {}, t('Revenue at risk')),
          data.risk.length === 0 ? empty(t('No trial is ending and no payment has failed.')) :
            el('table', { class: 'd-grid' },
              el('thead', {}, el('tr', {}, ['Account', 'Plan', 'Why', 'Worth per month', ''].map((h) => el('th', {}, h && t(h))))),
              el('tbody', {}, data.risk.map((r) => el('tr', {},
                el('td', {}, link(`subscriptions/${r.id}`, r.account)),
                el('td', {}, r.plan),
                el('td', {}, r.status === 'past_due' ? chip('payment failed', 'bad') : chip(t('trial ends {day}', { day: day(r.ends) }), 'warn')),
                el('td', {}, money(r.worth)),
                el('td', {}, r.status === 'trialing'
                  ? button('Convert to paid', 'subscriptions', 'activate', r.id, reload)
                  : link(`subscriptions/${r.id}`, t('Open invoices')))))))));
    },
  });
})();

// The revenue observatory.
(() => {
  const { t, vi, el, money, short, day, link, chip, empty, tile, board, area, words, trend, figures, flow, table, meter } = window.demo;
  vi({
    'Overview': 'Tổng quan', 'Monthly recurring revenue': 'Doanh thu định kỳ hằng tháng', 'Annual recurring revenue': 'Doanh thu định kỳ năm', 'vs 30 days ago': 'so với 30 ngày trước', 'vs last month': 'so với tháng trước', '{n} still on trial': '{n} đang dùng thử',
    'Active subscriptions': 'Đăng ký đang hoạt động', 'New in 30 days': 'Mới trong 30 ngày', 'Churn': 'Tỷ lệ rời bỏ', 'Trial conversion': 'Chuyển đổi dùng thử',
    '{n} failed payments': '{n} khoản thu lỗi', 'Revenue by plan': 'Doanh thu theo gói',
    'Billing activity': 'Hoạt động thanh toán', 'started': 'bắt đầu', 'converted': 'chuyển sang trả phí',
    'upgraded': 'nâng gói', 'downgraded': 'hạ gói', 'reactivated': 'kích hoạt lại', 'trial extended': 'gia hạn dùng thử',
  });

  activeadmin.card('saas-board', {
    render(node, d) {
      const since = t('vs 30 days ago');
      const whole = Math.max(1, d.mix.reduce((sum, p) => sum + p.mrr, 0));
      board(node, 'saas',
        el('section', { class: 'tile s8' },
          el('h2', {}, t('Monthly recurring revenue')),
          el('p', { class: 'headline' }, money(d.mrr)),
          el('p', { class: 'saas-line' }, trend(d.mrr, d.history.at(-2)?.[1]), el('span', {}, t('vs last month'))),
          area(d.history, money)),
        el('section', { class: 'tile s4' }, figures('ledger', [
          [t('Annual recurring revenue'), `${short(d.arr)} ₫`],
          [t('Active subscriptions'), d.active, trend(d.active, d.active_before), since],
          [t('New in 30 days'), d.new, trend(d.new, d.new_before), t('vs the {n} days before', { n: 30 })],
          [t('Churn'), `${d.churn}%`, trend(d.churn, d.churn_before, { points: true, inverse: true }), since],
          [t('Trial conversion'), `${d.conversion}%`, null, t('{n} still on trial', { n: d.trialing })],
        ])),
        tile(12, t('Subscription lifecycle'), flow([
          ['trialing', 'var(--d-info)'], ['active', 'var(--d-good)'], ['past_due', 'var(--d-warn)'], ['canceled', 'var(--d-bad)'], ['expired', 'var(--d-line-strong)'],
        ].map(([status, colour]) => [words(status), d[status], colour, 'subscriptions']))),
        tile(6, t('Revenue by plan'), table([t('Plan'), t('Paying'), 'MRR', t('Share')], d.mix.map((p) =>
          [p.name, p.count, money(p.mrr), meter(p.mrr / whole, 'neutral', `${Math.round((p.mrr * 100) / whole)}%`)]), [1, 2])),
        tile(6, t('Revenue at risk'), d.risk.length === 0 ? empty(t('No trial is ending and no payment has failed.'))
          : table([t('Account'), t('Status'), t('Worth per month')], d.risk.map((r) =>
            [link(`subscriptions/${r.id}`, r.account), chip(r.status, r.status === 'past_due' ? 'bad' : 'warn'), money(r.worth)]), [2])),
        tile(12, [t('Billing activity'), el('small', {}, link('saas_payments', t('{n} failed payments', { n: d.failed })))],
          table([t('Date'), t('Account'), t('Event')], d.recent.map((e) =>
            [day(e.at), link(`subscriptions/${e.id}`, e.account ?? `#${e.id}`), words(e.event)]))));
    },
  });
})();
