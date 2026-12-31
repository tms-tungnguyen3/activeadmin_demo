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

// The campus board.
(() => {
  const { t, vi, fonts, el, money, short, link, empty, tile, board, bars, rank, ring, split, words, trend, stat } = window.demo;
  fonts('family=Lora:wght@500;600;700&family=Be+Vietnam+Pro:wght@400;500;600;700');
  vi({
    'Overview': 'Tổng quan', 'Coming up in class': 'Các buổi học sắp tới', 'No lessons are planned.': 'Chưa có lịch học.', 'Room {room}': 'Phòng {room}',
    'Students': 'Học viên', 'Enrollments in 30 days': 'Ghi danh trong 30 ngày', 'Seats taken': 'Chỗ đã lấp', '{n} joined in 30 days': '{n} mới trong 30 ngày', '{n} of {all} seats': '{n}/{all} chỗ', '{courses} courses, {classes} classes': '{courses} khóa, {classes} lớp', 'Teachers': 'Giáo viên', 'Courses': 'Khóa học', 'Classes': 'Lớp', 'Attendance': 'Chuyên cần',
    'How full each class is': 'Độ đầy của từng lớp', 'Tuition': 'Học phí', 'collected': 'đã thu', 'paid': 'đã trả', 'unpaid': 'chưa trả', 'overdue': 'quá hạn',
    'Final marks': 'Phổ điểm tổng kết', 'Students by course': 'Học viên theo khóa', 'Enrollments': 'Ghi danh', '{n} students': '{n} học viên',
    'pending': 'chờ duyệt', 'approved': 'đã duyệt', 'enrolled': 'đang học', 'rejected': 'bị từ chối', 'withdrawn': 'đã rút',
  });
  const clock = (at) => new Date(at).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });

  activeadmin.card('edu-board', {
    render(node, d) {
      const { paid, unpaid, overdue } = d.tuition;
      const billed = paid + unpaid + overdue;
      const marks = d.spread.map((n, i) => [`${i * 10}–${i === 9 ? 100 : i * 10 + 9}`, n]);
      const seats = d.enrollments;
      board(node, 'edu',
        el('section', { class: 'tile s12 edu-slate' },
          el('h2', {}, t('Coming up in class')),
          d.lessons.length === 0 ? empty(t('No lessons are planned.')) : el('div', { class: 'edu-lessons' }, d.lessons.map((l) =>
            el('a', { href: `${window.demo.base()}/classes/${l.id}` },
              el('time', {}, `${window.demo.day(l.from)}, ${clock(l.from)}`), el('strong', {}, l.class),
              el('span', {}, t('Room {room}', { room: l.room })), el('span', {}, l.teacher))))),
        stat({ span: 3, label: 'Students', mark: 'academic-cap', value: d.students, change: trend(d.joined, d.joined_before), note: t('{n} joined in 30 days', { n: d.joined }) }),
        stat({ span: 3, label: 'Enrollments in 30 days', mark: 'clipboard-document-list', value: d.signed, change: trend(d.signed, d.signed_before), note: t('vs the {n} days before', { n: 30 }) }),
        stat({ span: 3, label: 'Seats taken', mark: 'user-group', value: `${Math.round((d.filled * 100) / Math.max(1, d.places))}%`, note: t('{n} of {all} seats', { n: d.filled, all: d.places }) }),
        stat({ span: 3, label: 'Teachers', mark: 'users', value: d.teachers, note: t('{courses} courses, {classes} classes', { courses: d.courses, classes: d.classes }) }),
        tile(8, t('How full each class is'), el('div', { class: 'edu-halls' }, d.rooms.map((r) => {
          const share = Math.round((r.seated / Math.max(1, r.capacity)) * 100);
          return el('a', { href: `${window.demo.base()}/classes/${r.id}`, class: share >= 100 ? 'full' : '' },
            ring(Math.min(100, share), `${r.seated}/${r.capacity}`), el('strong', {}, r.name), el('span', { class: 'd-sub' }, `${r.seated}/${r.capacity}`));
        }))),
        el('section', { class: 'tile s4 edu-fees' }, el('h2', {}, t('Tuition')),
          el('div', { class: 'big' }, `${short(paid)} ₫`), el('p', { class: 'd-sub' }, t('collected')),
          split([[words('paid'), Math.round((paid * 100) / Math.max(1, billed)), 'var(--d-good)'], [words('unpaid'), Math.round((unpaid * 100) / Math.max(1, billed)), 'var(--edu-chalk)'], [words('overdue'), Math.round((overdue * 100) / Math.max(1, billed)), 'var(--d-bad)']]),
          el('div', { class: 'edu-attend' }, ring(d.attendance), el('span', {}, t('Attendance')))),
        tile(5, t('Final marks'), el('div', { style: '--h:11rem' }, bars(marks, (n) => t('{n} students', { n })))),
        tile(4, t('Students by course'), rank(d.by_course.map(([name, n]) => [name, n, n]))),
        tile(3, t('Enrollments'), el('ul', { class: 'edu-enrol' }, Object.entries(seats).map(([status, n]) => el('li', {}, el('span', {}, words(status)), el('b', {}, n))))));
    },
  });
})();
