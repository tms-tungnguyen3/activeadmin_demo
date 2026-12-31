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
  const { t, vi, fonts, el, money, short, day, link, chip, empty, tile, board, area, rank, split, words, trend, stat } = window.demo;
  fonts('family=Manrope:wght@400;500;600;700;800&family=JetBrains+Mono:wght@500;700');
  vi({
    'Overview': 'Tổng quan', 'Monthly recurring revenue': 'Doanh thu định kỳ hằng tháng', 'a year: {n}': 'một năm: {n}', 'vs 30 days ago': 'so với 30 ngày trước', 'vs last month': 'so với tháng trước', '{n} still on trial': '{n} đang dùng thử',
    'Active': 'Đang hoạt động', 'New in 30 days': 'Mới trong 30 ngày', 'Churn': 'Tỷ lệ rời bỏ', 'Trial conversion': 'Chuyển đổi dùng thử',
    'Failed payments': 'Thanh toán lỗi', 'Where the money comes from': 'Tiền đến từ gói nào', 'Subscriptions by status': 'Đăng ký theo trạng thái',
    'Latest changes': 'Thay đổi mới nhất', '{n} paying': '{n} khách trả phí', 'started': 'bắt đầu', 'converted': 'chuyển sang trả phí',
    'upgraded': 'nâng gói', 'downgraded': 'hạ gói', 'reactivated': 'kích hoạt lại', 'trial extended': 'gia hạn dùng thử',
  });
  const HUES = ['var(--saas-violet)', 'var(--saas-lime)', 'var(--saas-cyan)', 'var(--saas-rose)', 'var(--d-muted)'];

  activeadmin.card('saas-board', {
    render(node, d) {
      const since = t('vs 30 days ago');
      board(node, 'saas',
        el('section', { class: 'tile s12 saas-hero' },
          el('h2', {}, t('Monthly recurring revenue'), el('small', {}, t('a year: {n}', { n: `${short(d.arr)} ₫` }))),
          el('div', { class: 'big' }, money(d.mrr)),
          el('div', { class: 'saas-line' }, trend(d.mrr, d.history.at(-2)?.[1]), el('span', {}, t('vs last month'))),
          el('div', { style: '--h:13rem;--c:var(--saas-lime)' }, area(d.history, money))),
        stat({ span: 3, cls: 'lime', label: 'Active', mark: 'bolt', value: d.active, change: trend(d.active, d.active_before), note: since }),
        stat({ span: 3, cls: 'cyan', label: 'New in 30 days', mark: 'user-plus', value: d.new, change: trend(d.new, d.new_before), note: t('vs the {n} days before', { n: 30 }) }),
        stat({ span: 3, cls: 'rose', label: 'Churn', mark: 'arrow-right-start-on-rectangle', value: `${d.churn}%`, change: trend(d.churn, d.churn_before, { points: true, inverse: true }), note: since }),
        stat({ span: 3, cls: 'violet', label: 'Trial conversion', mark: 'funnel', value: `${d.conversion}%`, note: t('{n} still on trial', { n: d.trialing }) }),
        tile(7, t('Where the money comes from'), rank(d.mix.map((p) => [`${p.name}, ${t('{n} paying', { n: p.count })}`, p.mrr, `${short(p.mrr)} ₫`]))),
        tile(5, t('Subscriptions by status'), split(['active', 'trialing', 'past_due', 'canceled', 'expired']
          .map((status, i) => [words(status), d[status], [HUES[1], HUES[2], HUES[3], HUES[4], HUES[0]][i]])),
          el('p', { class: 'saas-failed' }, el('b', {}, d.failed), ` ${t('Failed payments')}`)),
        tile(7, t('Revenue at risk'), d.risk.length === 0 ? empty(t('No trial is ending and no payment has failed.'))
          : el('ul', { class: 'saas-list' }, d.risk.map((r) => el('li', {}, link(`subscriptions/${r.id}`, r.account),
            chip(r.status, r.status === 'past_due' ? 'bad' : 'warn'), el('code', {}, money(r.worth)))))),
        tile(5, t('Latest changes'), el('ul', { class: 'saas-list' }, d.recent.map((e) => el('li', {},
          link(`subscriptions/${e.id}`, e.account ?? `#${e.id}`), el('span', { class: 'd-sub' }, words(e.event)), el('code', {}, day(e.at)))))));
    },
  });
})();
