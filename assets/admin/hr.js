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
          el('span', { class: 'hr-who' },
            el('strong', {}, row.name),
            el('span', {}, row._labels?.position_id),
            el('span', { class: 'd-sub' }, row._labels?.department_id),
            el('span', { class: 'd-sub' }, row.email),
            chip(row.status, row.status === 'active' ? 'good' : row.status === 'on_leave' ? 'warn' : 'neutral'))))));
    },
  });

  activeadmin.page('org-chart', {
    render(node, data) {
      const branch = (parent) => el('ul', { class: 'hr-team' },
        data.departments.filter((d) => d.parent === parent).map((d) => el('li', {},
          el('h2', {}, link(`departments/${d.id}`, el('strong', {}, d.name)), ` (${d.people.length})`),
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
  const { t, vi, el, money, short, day, link, chip, empty, tile, board, rank, initials, trend, figures } = window.demo;
  vi({
    'Overview': 'Tổng quan', 'Who is in today': 'Hôm nay ai có mặt', 'Who was in on {day}': 'Có mặt ngày {day}', '{n} of {all} checked in': '{n}/{all} người đã chấm công',
    'At work': 'Có mặt', 'On leave': 'Nghỉ phép', 'Not in yet': 'Chưa đến', 'People': 'Nhân sự', 'Employees': 'Nhân viên', 'Active': 'Đang làm việc', 'Attendance': 'Chuyên cần',
    'Waiting on you': 'Đang chờ bạn', 'Leave waiting': 'Đơn nghỉ chờ duyệt', 'Contracts ending soon': 'Hợp đồng sắp hết hạn', 'Monthly salaries': 'Quỹ lương tháng',
    'Attendance, last eight weeks': 'Chuyên cần 8 tuần qua', 'Teams': 'Phòng ban', 'Away in the next two weeks': 'Nghỉ trong hai tuần tới',
    'Nobody has asked for leave.': 'Chưa ai xin nghỉ.', '{day}: {n}% at work': '{day}: {n}% có mặt', 'Leave approved': 'Đơn đã duyệt', 'vs the workday before': 'so với ngày làm trước', '{n} days asked for': 'xin tổng {n} ngày', 'within 30 days': 'trong 30 ngày', '{n} a person on average': 'trung bình {n} một người', '{n} rejected': '{n} bị từ chối',
    'approved': 'đã duyệt', 'rejected': 'bị từ chối', 'pending': 'chờ duyệt', 'in {n} days': 'sau {n} ngày', 'today': 'hôm nay',
    'Mon': 'T2', 'Tue': 'T3', 'Wed': 'T4', 'Thu': 'T5', 'Fri': 'T6',
  });
  const STATES = { in: 'At work', leave: 'On leave', out: 'Not in yet' };

  activeadmin.card('hr-board', {
    render(node, d) {
      const here = d.wall.filter((p) => p.state === 'in').length;
      const date = (offset) => { const at = new Date(d.today); at.setDate(at.getDate() + offset); return at.getDate(); };
      board(node, 'hr',
        tile(8, t('Away in the next two weeks'), d.away.length === 0 ? empty(t('Nobody has asked for leave.'))
          : el('div', { class: 'hr-gantt' },
            el('div', { class: 'hr-line hr-days', 'aria-hidden': 'true' }, el('span'), el('span', { class: 'hr-track' }, Array.from({ length: 14 }, (_, i) => el('em', {}, date(i)))), el('span'), el('span')),
            d.away.map((l) => el('div', { class: 'hr-line' },
              link(`leave_requests/${l.id}`, l.name),
              el('span', { class: 'hr-track' }, el('i', { class: l.status, style: `--from:${Math.max(0, l.from)};--span:${Math.min(13, l.to) - Math.max(0, l.from) + 1}` })),
              el('span', { class: 'd-sub' }, l.from <= 0 ? t('today') : t('in {n} days', { n: l.from })),
              chip(l.status, l.status === 'approved' ? 'good' : 'warn'))))),
        tile(4, t('Waiting on you'), figures('ledger', [
          [t('Leave waiting'), link('leave_requests', d.pending), null, t('{n} days asked for', { n: d.asked_days })],
          [t('Contracts ending soon'), link('contracts', d.ending), null, t('within 30 days')],
          [t('Leave approved'), d.approved, null, t('{n} rejected', { n: d.rejected })],
          d.wages !== null && [t('Monthly salaries'), `${short(d.wages)} ₫`, null, t('{n} a person on average', { n: `${short(d.wages / Math.max(1, d.employees))} ₫` })],
        ])),
        tile(12, [d.shown === d.today ? t('Who is in today') : t('Who was in on {day}', { day: day(d.shown) }), el('small', {}, t('{n} of {all} checked in', { n: here, all: d.wall.length }))],
          el('div', { class: 'hr-wall' }, d.wall.map((p) =>
            el('a', { class: `hr-face ${p.state}`, href: `${window.demo.base()}/employees/${p.id}`, title: `${p.name}: ${t(STATES[p.state])}` },
              el('span', { class: 'd-avatar', 'aria-hidden': 'true' }, initials(p.name)), el('span', {}, p.name)))),
          el('div', { class: 'legend' }, Object.entries(STATES).map(([state, label]) => el('span', { class: `hr-key ${state}` }, t(label))))),
        tile(4, t('People'), figures('ledger', [
          [t('Employees'), d.employees],
          [t('Active'), d.active],
          [t('Attendance'), `${d.attendance}%`, trend(d.attendance, d.attendance_before, { points: true }), t('vs the workday before')],
        ])),
        tile(6, t('Attendance, last eight weeks'),
          el('div', { class: 'hr-heat' },
            el('div', {}, ['Mon', 'Tue', 'Wed', 'Thu', 'Fri'].map((name) => el('span', {}, t(name)))),
            d.weeks.map((week) => el('div', {}, week.map((c) =>
              el('i', { class: c.share === null ? 'later' : '', style: `--v:${Math.max(8, ((c.share ?? 0) - 80) * 5)}%`, title: c.share === null ? day(c.day) : t('{day}: {n}% at work', { day: day(c.day), n: c.share }) })))))),
        tile(6, t('Teams'), rank(d.teams.map(([name, n]) => [name, n, n]))));
    },
  });
})();
