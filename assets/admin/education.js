(() => {
  const { el, link, meter, chip, day, empty, workflow, t } = window.demo;

  activeadmin.field('enrollment-steps', workflow(
    ['pending', 'approved', 'enrolled'],
    { pending: 'warn', approved: 'info', enrolled: 'good', rejected: 'bad', withdrawn: 'neutral' },
    ['rejected', 'withdrawn'],
  ));

  activeadmin.field('score', {
    show(node, value) {
      node.append(meter((value ?? 0) / 100, value >= 80 ? 'good' : value >= 50 ? 'info' : 'bad', String(value ?? 0)));
    },
  });

  const hues = ['#1d4ed8', '#b45309', '#7c3aed', '#0f766e', '#be185d', '#4d7c0f', '#0369a1', '#b91c1c'];

  activeadmin.page('timetable', {
    render(node, data, { reload }) {
      const time = (v) => new Date(v).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
      node.append(
        el('div', { class: 'd-row', style: 'margin-bottom:.75rem' },
          el('button', { class: 'd-button', type: 'button', onclick: () => reload({ week: String(data.week - 1) }) }, t('Previous week')),
          el('button', { class: 'd-button', type: 'button', onclick: () => reload({ week: String(data.week + 1) }) }, t('Next week')),
          el('strong', {}, t('{from} to {to}', { from: day(data.days[0].date), to: day(data.days[6].date) }))),
        el('div', { class: 'edu-week' }, data.days.map((d) => el('section', { class: 'edu-day' },
          el('h2', {}, `${new Date(d.date).toLocaleDateString('en-GB', { weekday: 'short' })} ${day(d.date)}`),
          d.lessons.length === 0 ? empty(t('No class')) : d.lessons.map((l) =>
            el('a', { class: 'edu-lesson', style: `--hue:${hues[l.class_id % hues.length]}`, href: `${window.demo.base()}/classes/${l.class_id}` },
              el('strong', {}, `${l.class} · ${l.course}`),
              `${time(l.from)}–${time(l.to)} · ${l.room}`,
              el('span', { class: 'd-sub' }, l.teacher)))))));
    },
  });

  activeadmin.page('gradebook', {
    render(node, data, { reload }) {
      node.append(
        el('div', { class: 'd-row', style: 'margin-bottom:.75rem;flex-wrap:wrap' }, data.classes.map((c) =>
          el('button', { class: 'd-button', type: 'button', 'aria-pressed': String(c.id === data.class), onclick: () => reload({ class: String(c.id) }) },
            c.id === data.class ? `● ${c.name}` : c.name))),
        el('section', { class: 'd-panel' },
          el('h2', {}, t('{taken} of {all} seats taken', { taken: data.seated, all: data.capacity })),
          meter(data.seated / Math.max(1, data.capacity), data.seated >= data.capacity ? 'bad' : 'info', t('{n} average', { n: data.average })),
          data.rows.length === 0 ? empty(t('Nobody is enrolled in this class yet.')) : el('table', { class: 'd-grid' },
            el('thead', {}, el('tr', {}, ['Student', 'Assignment', 'Midterm', 'Final', 'Total', 'Status'].map((h) => el('th', {}, t(h))))),
            el('tbody', {}, data.rows.map((r) => el('tr', {},
              el('td', {}, link(`grades/${r.id}`, r.student)),
              el('td', {}, r.assignment), el('td', {}, r.midterm), el('td', {}, r.final),
              el('td', {}, meter(r.total / 100, r.total >= 50 ? 'good' : 'bad', String(r.total))),
              el('td', {}, chip(r.status, r.status === 'published' ? 'good' : 'warn'))))))));
    },
  });
})();
