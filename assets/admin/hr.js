(() => {
  const { el, initials, link, chip, empty, t } = window.demo;

  // Days of leave left out of a year's twelve.
  activeadmin.field('leave-ring', {
    show(node, value) {
      node.append(el('span', { class: 'hr-ring', style: `--share:${Math.min(1, (value ?? 0) / 12)}`, title: t('{left} of 12 days left', { left: value ?? 0 }) },
        el('span', {}, value ?? 0)));
    },
  });

  activeadmin.view('directory', {
    render(node, rows, { href }) {
      node.append(el('div', { class: 'hr-cards' }, rows.map((row) =>
        el('a', { class: 'hr-person', href: href(row.id) },
          el('span', { class: 'd-avatar' }, initials(row.name)),
          el('strong', {}, row.name),
          el('span', { class: 'd-sub' }, row.email),
          chip(row.status, row.status === 'active' ? 'good' : row.status === 'on_leave' ? 'warn' : 'neutral')))));
    },
  });

  activeadmin.page('org-chart', {
    render(node, data) {
      const branch = (parent) => el('ul', { class: 'hr-team' },
        data.departments.filter((d) => d.parent === parent).map((d) => el('li', {},
          el('h2', {}, link(`departments/${d.id}`, el('strong', {}, d.name)), ` · ${d.people.length}`),
          el('div', { class: 'hr-members' }, d.people.map((p) =>
            el('a', { class: 'hr-member', href: `${window.demo.base()}/employees/${p.id}` },
              el('span', { class: 'd-avatar' }, initials(p.name)),
              el('span', {}, p.name, el('span', { class: 'd-sub' }, p.position))))),
          branch(d.id))));
      node.append(el('section', { class: 'd-panel' }, branch(null)));
    },
  });

  activeadmin.page('attendance-map', {
    render(node, data) {
      node.append(el('section', { class: 'd-panel' },
        el('p', { class: 'd-sub' }, t('Dark: 8 hours or more. Light: less. Grey: no check-in.')),
        data.people.length === 0 ? empty(t('No employees yet.')) : el('table', { class: 'd-grid' },
          el('thead', {}, el('tr', {}, el('th', {}, t('Employee')), data.days.map((d) => el('th', {}, d.slice(8))))),
          el('tbody', {}, data.people.map((p) => el('tr', {},
            el('td', {}, link(`employees/${p.id}`, p.name)),
            p.minutes.map((m, i) => el('td', {}, el('span', {
              class: `hr-day ${m >= 480 ? 'full' : m > 0 ? 'short' : ''}`,
              title: `${data.days[i]}: ${m ? `${(m / 60).toFixed(1)} h` : t('absent')}`,
            })))))))));
    },
  });
})();
