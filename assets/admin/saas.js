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
