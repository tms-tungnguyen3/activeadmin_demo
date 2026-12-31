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

// Who is at work today.
(() => {
  const { t, vi, fonts, el, money, short, day, link, chip, empty, tile, board, rank, ring, initials, fig, trend, stat } = window.demo;
  fonts('family=Nunito:wght@400;500;600;700;800;900');
  vi({
    'Overview': 'Tổng quan', 'At work today': 'Hôm nay ai có mặt', 'At work on {day}': 'Có mặt ngày {day}', '{n} of {all} checked in': '{n}/{all} người đã chấm công',
    'At work': 'Có mặt', 'On leave': 'Nghỉ phép', 'Not in yet': 'Chưa đến', 'Employees': 'Nhân viên', 'Active': 'Đang làm việc',
    'Leave waiting': 'Đơn nghỉ chờ duyệt', 'Contracts ending soon': 'Hợp đồng sắp hết hạn', 'Monthly salaries': 'Quỹ lương tháng',
    'Attendance, last eight weeks': 'Chuyên cần 8 tuần qua', 'Teams': 'Phòng ban', 'Away in the next two weeks': 'Nghỉ trong hai tuần tới',
    'Nobody has asked for leave.': 'Chưa ai xin nghỉ.', '{day}: {n}% at work': '{day}: {n}% có mặt', 'Leave approved': 'Đơn đã duyệt', 'vs the workday before': 'so với ngày làm trước', '{n} days asked for': 'xin tổng {n} ngày', 'within 30 days': 'trong 30 ngày', '{n} a person on average': 'trung bình {n} một người', '{n} rejected': '{n} bị từ chối',
    'approved': 'đã duyệt', 'rejected': 'bị từ chối', 'pending': 'chờ duyệt', 'in {n} days': 'sau {n} ngày', 'today': 'hôm nay',
  });
  const STATES = { in: 'At work', leave: 'On leave', out: 'Not in yet' };

  activeadmin.card('hr-board', {
    render(node, d) {
      const here = d.wall.filter((p) => p.state === 'in').length;
      board(node, 'hr',
        el('section', { class: 'tile s8 hr-today' },
          el('h2', {}, d.shown === d.today ? t('At work today') : t('At work on {day}', { day: day(d.shown) }), el('small', {}, t('{n} of {all} checked in', { n: here, all: d.wall.length }))),
          el('div', { class: 'hr-wall' }, d.wall.map((p) =>
            el('a', { class: `hr-face ${p.state}`, href: `${window.demo.base()}/employees/${p.id}`, title: `${p.name}: ${t(STATES[p.state])}`, 'aria-label': `${p.name}: ${t(STATES[p.state])}` }, initials(p.name)))),
          el('div', { class: 'legend' }, Object.entries(STATES).map(([state, label]) => el('span', { class: `hr-key ${state}` }, t(label))))),
        el('section', { class: 'tile s4 hr-share' }, ring(d.attendance), el('div', { class: 'hr-change' }, trend(d.attendance, d.attendance_before, { points: true }), el('span', {}, t('vs the workday before'))), el('div', { class: 'figs' }, fig('Employees', d.employees), fig('Active', d.active))),
        stat({ span: d.wages === null ? 4 : 3, cls: 'hr-coral', label: 'Leave waiting', mark: 'clock', value: d.pending, note: t('{n} days asked for', { n: d.asked_days }) }),
        stat({ span: d.wages === null ? 4 : 3, cls: 'hr-sun', label: 'Contracts ending soon', mark: 'document-text', value: d.ending, note: t('within 30 days') }),
        d.wages !== null && stat({ span: 3, cls: 'hr-mint', label: 'Monthly salaries', mark: 'banknotes', value: `${short(d.wages)} ₫`, note: t('{n} a person on average', { n: `${short(d.wages / Math.max(1, d.employees))} ₫` }) }),
        stat({ span: d.wages === null ? 4 : 3, cls: 'hr-sky', label: 'Leave approved', mark: 'check-circle', value: d.approved, note: t('{n} rejected', { n: d.rejected }) }),
        tile(5, t('Attendance, last eight weeks'),
          el('div', { class: 'hr-heat' }, d.weeks.map((week) => el('div', {}, week.map((c) =>
            el('i', { class: c.share === null ? 'later' : '', style: `--v:${Math.max(8, ((c.share ?? 0) - 80) * 5)}%`, title: c.share === null ? day(c.day) : t('{day}: {n}% at work', { day: day(c.day), n: c.share }) })))))),
        tile(7, t('Teams'), rank(d.teams.map(([name, n]) => [name, n, n]))),
        tile(12, t('Away in the next two weeks'), d.away.length === 0 ? empty(t('Nobody has asked for leave.'))
          : el('ul', { class: 'hr-gantt' }, d.away.map((l) => el('li', {},
            link(`leave_requests/${l.id}`, l.name),
            el('span', { class: 'hr-track' }, el('i', { class: l.status, style: `--from:${Math.max(0, l.from)};--span:${Math.min(13, l.to) - Math.max(0, l.from) + 1}` })),
            el('span', { class: 'd-sub' }, l.from <= 0 ? t('today') : t('in {n} days', { n: l.from })),
            chip(l.status, l.status === 'approved' ? 'good' : 'warn'))))));
    },
  });
})();
