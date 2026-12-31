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

  const hues = ['var(--d-info)', 'var(--d-warn)', 'var(--d-good)', 'var(--d-bad)', 'var(--d-accent)', 'var(--d-muted)'];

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
              el('strong', {}, `${l.class} ${l.course}`),
              el('span', { class: 'edu-when' }, el('span', {}, `${time(l.from)}–${time(l.to)}`), el('span', {}, l.room)),
              el('span', { class: 'd-sub' }, l.teacher)))))));
    },
  });

  activeadmin.page('gradebook', {
    render(node, data, { reload }) {
      node.append(
        el('div', { class: 'd-row', style: 'margin-bottom:.75rem;flex-wrap:wrap' }, data.classes.map((c) =>
          el('button', { class: 'd-button', type: 'button', 'aria-pressed': String(c.id === data.class), onclick: () => reload({ class: String(c.id) }) },
            c.name))),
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

// The campus board.
(() => {
  const { t, vi, el, money, short, link, empty, tile, board, bars, rank, split, words, trend, figures, flow, table, meter, day } = window.demo;
  vi({
    'Overview': 'Tổng quan', 'Coming up in class': 'Các buổi học sắp tới', 'No lessons are planned.': 'Chưa có lịch học.', 'This school': 'Toàn trường',
    'Students': 'Học viên', 'Enrollments in 30 days': 'Ghi danh trong 30 ngày', 'Seats taken': 'Chỗ đã lấp', '{n} joined in 30 days': '{n} mới trong 30 ngày', '{n} of {all} seats': '{n}/{all} chỗ', '{courses} courses, {classes} classes': '{courses} khóa, {classes} lớp', 'Teachers': 'Giáo viên', 'Attendance': 'Chuyên cần',
    'Seats by class': 'Sĩ số theo lớp', 'Tuition': 'Học phí', '{n} collected': 'đã thu {n}', 'paid': 'đã trả', 'unpaid': 'chưa trả', 'overdue': 'quá hạn',
    'Final marks': 'Phổ điểm tổng kết', 'Students by course': 'Học viên theo khóa', 'Enrollment path': 'Lộ trình ghi danh', '{n} students': '{n} học viên',
    'pending': 'chờ duyệt', 'approved': 'đã duyệt', 'enrolled': 'đang học', 'rejected': 'bị từ chối', 'withdrawn': 'đã rút',
  });
  const clock = (at) => new Date(at).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });

  activeadmin.card('edu-board', {
    render(node, d) {
      const { paid, unpaid, overdue } = d.tuition;
      const billed = Math.max(1, paid + unpaid + overdue);
      const share = (n) => Math.round((n * 100) / billed);
      const marks = d.spread.map((n, i) => [`${i * 10}–${i === 9 ? 100 : i * 10 + 9}`, n]);
      // The timetable, day by day.
      const days = Map.groupBy(d.lessons, (l) => day(l.from));
      board(node, 'edu',
        tile(8, [t('Coming up in class'), el('small', {}, link('_pages/timetable', t('Timetable')))],
          d.lessons.length === 0 ? empty(t('No lessons are planned.')) : null, ...[...days].map(([date, lessons]) =>
            el('div', { class: 'edu-date' }, el('h3', {}, date), table(null, lessons.map((l) =>
              [el('time', {}, `${clock(l.from)}–${clock(l.to)}`), link(`classes/${l.id}`, l.class), l.room, l.teacher]))))),
        tile(4, t('This school'), figures('ledger', [
          [t('Students'), d.students, trend(d.joined, d.joined_before), t('{n} joined in 30 days', { n: d.joined })],
          [t('Teachers'), d.teachers, null, t('{courses} courses, {classes} classes', { courses: d.courses, classes: d.classes })],
          [t('Enrollments in 30 days'), d.signed, trend(d.signed, d.signed_before), t('vs the {n} days before', { n: 30 })],
          [t('Seats taken'), `${Math.round((d.filled * 100) / Math.max(1, d.places))}%`, null, t('{n} of {all} seats', { n: d.filled, all: d.places })],
          [t('Attendance'), `${d.attendance}%`],
        ])),
        tile(12, t('Enrollment path'), flow([
          ['pending', 'var(--d-warn)'], ['approved', 'var(--d-info)'], ['enrolled', 'var(--d-good)'], ['rejected', 'var(--d-bad)'], ['withdrawn', 'var(--d-line-strong)'],
        ].map(([status, colour]) => [words(status), d.enrollments[status], colour, 'enrollments']))),
        tile(7, t('Seats by class'), table([t('Class'), t('Seats'), t('Filled')], d.rooms.map((r) =>
          [link(`classes/${r.id}`, r.name), `${r.seated}/${r.capacity}`,
            meter(r.seated / Math.max(1, r.capacity), r.seated >= r.capacity ? 'bad' : 'neutral', `${Math.round((r.seated * 100) / Math.max(1, r.capacity))}%`)]))),
        el('section', { class: 'tile s5' }, el('h2', {}, t('Tuition'), el('small', {}, link('tuition_payments', t('{n} collected', { n: `${short(paid)} ₫` })))),
          split([[words('paid'), share(paid), 'var(--d-good)'], [words('unpaid'), share(unpaid), 'var(--d-warn)'], [words('overdue'), share(overdue), 'var(--d-bad)']]),
          el('h2', { class: 'edu-sub' }, t('Students by course')),
          rank(d.by_course.map(([name, n]) => [name, n, n]))),
        tile(12, t('Final marks'), bars(marks, (n) => t('{n} students', { n }))));
    },
  });
})();
