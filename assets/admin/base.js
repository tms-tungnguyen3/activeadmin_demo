// Helpers and components shared by the six panels. Each panel loads this file
// and then its own. Text from records is only ever set as text.
(() => {
  const el = (tag, attrs = {}, ...children) => {
    const node = document.createElement(tag);
    for (const [key, value] of Object.entries(attrs)) {
      if (value === null || value === undefined || value === false) continue;
      if (key === 'class') node.className = value;
      else if (key === 'style') node.style.cssText = value;
      else if (key.startsWith('on')) node.addEventListener(key.slice(2), value);
      else node.setAttribute(key, value === true ? '' : value);
    }
    node.append(...children.flat().filter((c) => c !== null && c !== undefined && c !== false));
    return node;
  };

  // The panel sets the page's language; text from records is never looked up.
  const VI = {
   "Request failed ({n})": "Yêu cầu thất bại ({n})",
   "pts": "điểm",
   "vs the {n} days before": "so với {n} ngày trước đó",
   "pending": "chờ xác nhận",
   "confirmed": "đã xác nhận",
   "processing": "đang đóng gói",
   "shipped": "đã gửi",
   "delivered": "đã giao",
   "cancelled": "đã hủy",
   "refunded": "đã hoàn",
   "canceled": "đã hủy",
   "trialing": "dùng thử",
   "active": "đang hoạt động",
   "past_due": "nợ phí",
   "expired": "hết hạn",
   "draft": "nháp",
   "submitted": "đã gửi duyệt",
   "approved": "đã duyệt",
   "partial": "nhận một phần",
   "received": "đã nhận",
   "pending_review": "chờ duyệt",
   "scheduled": "đã hẹn",
   "published": "đã đăng",
   "archived": "lưu trữ",
   "enrolled": "đang học",
   "rejected": "bị từ chối",
   "withdrawn": "đã rút",
   "on_leave": "đang nghỉ phép",
   "probation": "thử việc",
   "left": "đã nghỉ",
   "suspended": "tạm khóa",
   "from {price}": "từ {price}",
   "No price": "Chưa có giá",
   "on sale": "đang bán",
   "hidden": "đang ẩn",
   "Nothing waiting here.": "Không có đơn chờ.",
   "paid": "đã trả",
   "cash on delivery": "trả khi nhận hàng",
   "{method} not paid": "{method} chưa trả",
   "{units} units on the shelves, worth {value}": "{units} sản phẩm trong kho, trị giá {value}",
   "Nothing is running out.": "Không có hàng nào sắp hết.",
   "SKU": "SKU",
   "Product": "Sản phẩm",
   "Left": "Còn lại",
   "ended {day}": "đã hết {day}",
   "{n} days left": "còn {n} ngày",
   "per year": "mỗi năm",
   "per month": "mỗi tháng",
   "{n} paying": "{n} khách trả phí",
   "{n} MRR": "MRR {n}",
   "Revenue at risk": "Doanh thu có nguy cơ mất",
   "No trial is ending and no payment has failed.": "Không có dùng thử sắp hết hay khoản thu lỗi.",
   "Account": "Tài khoản",
   "Plan": "Gói",
   "Why": "Lý do",
   "Worth per month": "Giá trị mỗi tháng",
   "payment failed": "thu lỗi",
   "trial ends {day}": "hết dùng thử {day}",
   "Convert to paid": "Chuyển sang trả phí",
   "Open invoices": "Xem hóa đơn",
   "{left} of 12 days left": "còn {left}/12 ngày phép",
   "Dark: 8 hours or more. Light: less. Grey: no check-in.": "Đậm: từ 8 giờ. Nhạt: ít hơn. Xám: không chấm công.",
   "No employees yet.": "Chưa có nhân viên.",
   "Employee": "Nhân viên",
   "absent": "vắng",
   "Title is {n} characters (aim for 20 to 60)": "Tiêu đề {n} ký tự (nên từ 20 đến 60)",
   "Has its own search description": "Có mô tả tìm kiếm riêng",
   "{n} words (aim for 300 or more)": "{n} từ (nên từ 300 trở lên)",
   "Has a cover picture": "Có ảnh bìa",
   "Has an address": "Có đường dẫn",
   "Search preview · {ok} of {all} checks pass": "Xem trước tìm kiếm · đạt {ok}/{all} tiêu chí",
   "ok": "đạt",
   "fix": "cần sửa",
   "Reading view": "Chế độ đọc",
   "Nothing here.": "Trống.",
   "Going out in the next two weeks": "Sắp đăng trong hai tuần tới",
   "Show every SKU": "Hiện mọi mã hàng",
   "Show only what needs ordering": "Chỉ hiện mã cần đặt",
   "{n} SKUs · {value} on hand": "{n} mã · tồn trị giá {value}",
   "Every SKU is above its reorder point.": "Mọi mã đều trên mức đặt lại.",
   "Total": "Tổng",
   "{value} / reorder at {at}": "{value} / đặt lại ở {at}",
   "Previous week": "Tuần trước",
   "Next week": "Tuần sau",
   "{from} to {to}": "{from} đến {to}",
   "No class": "Không có lớp",
   "{taken} of {all} seats taken": "Đã có {taken}/{all} chỗ",
   "{n} average": "trung bình {n}",
   "Nobody is enrolled in this class yet.": "Lớp này chưa có học viên.",
   "Student": "Học viên",
   "Assignment": "Bài tập",
   "Midterm": "Giữa kỳ",
   "Final": "Cuối kỳ",
   "Status": "Trạng thái",
   "bank": "Chuyển khoản",
   "momo": "MoMo",
   "card": "Thẻ",
   "Being written": "Đang viết",
   "To review": "Chờ duyệt",
   "Publish now": "Đăng ngay",
   "To confirm": "Chờ xác nhận",
   "To pick": "Chờ đóng gói",
   "To ship": "Chờ giao",
   "On the way": "Đang giao",
   "Confirm": "Xác nhận",
   "Start packing": "Đóng gói",
   "Ship": "Giao hàng",
   "Delivered": "Đã giao",
   "Submit": "Gửi duyệt",
   "Approve": "Duyệt",
   "Publish": "Đăng",
   "Drafts": "Bản nháp",
   "In review": "Chờ duyệt",
   "Scheduled": "Đã hẹn",
   "Order lifecycle": "Vòng đời đơn hàng",
   "Sales": "Doanh số",
   "Subscription lifecycle": "Vòng đời đăng ký",
   "Paying": "Trả phí",
   "Share": "Tỷ trọng",
   "Event": "Sự kiện",
   "Date": "Ngày",
   "Article": "Bài viết",
   "Author": "Tác giả",
   "Section": "Chuyên mục",
   "Readers": "Lượt xem",
   "Stage": "Giai đoạn",
   "Orders": "Số đơn",
   "Value": "Giá trị",
   "Code": "Mã",
   "Reason": "Lý do",
   "Reference": "Chứng từ",
   "Change": "Thay đổi",
   "Class": "Lớp",
   "Seats": "Chỗ",
   "Filled": "Đã lấp",
   "Room": "Phòng",
   "Teacher": "Giáo viên",
   "Time": "Giờ"
  };
  const vietnamese = () => document.documentElement.lang.startsWith('vi');
  const t = (text, values = {}) =>
    ((vietnamese() && VI[text]) || text).replace(/\{(\w+)\}/g, (_, key) => values[key]);

  const locale = () => (vietnamese() ? 'vi-VN' : 'en');
  const money = (n) => new Intl.NumberFormat(locale(), { style: 'currency', currency: 'VND', maximumFractionDigits: 0 }).format(Number(n || 0));
  const short = (n) =>
    new Intl.NumberFormat('en', { notation: 'compact', maximumFractionDigits: 1 }).format(n || 0);
  const day = (value) =>
    value ? new Date(value).toLocaleDateString(locale(), { day: '2-digit', month: vietnamese() ? '2-digit' : 'short' }) : '—';
  const clock = (value) =>
    value ? new Date(value).toLocaleTimeString(locale(), { hour: '2-digit', minute: '2-digit' }) : '—';
  const initials = (name) =>
    String(name || '?').trim().split(/\s+/).slice(-2).map((w) => w[0]).join('').toUpperCase();
  const words = (value) => {
    const raw = String(value ?? '') === 'canceled' ? 'cancelled' : String(value ?? '');
    const text = t(raw).replaceAll('_', ' ');
    return text.charAt(0).toUpperCase() + text.slice(1);
  };

  // `/admin-hr` from any address inside that panel.
  const base = () => `/${location.pathname.split('/')[1]}`;
  const link = (path, ...children) => el('a', { href: `${base()}/${path}` }, ...children);

  // The panel signs each request with the token it keeps for this panel.
  const headers = () => {
    const token = localStorage.getItem(`activeadmin_panel:${base()}:activeadmin_token`);
    return { 'x-activeadmin-request': '1', ...(token ? { authorization: `Bearer ${token}` } : {}) };
  };

  // An uploaded picture, which an <img> alone couldn't sign for.
  function picture(resource, id, field, attrs) {
    const img = el('img', { alt: '', ...attrs });
    fetch(`${base()}/api/resources/${resource}/${id}/files/${field}`, { headers: headers() })
      .then((response) => (response.ok ? response.blob() : Promise.reject(response.status)))
      .then((blob) => {
        img.addEventListener('load', () => URL.revokeObjectURL(img.src), { once: true });
        img.src = URL.createObjectURL(blob);
      })
      .catch(() => img.removeAttribute('src'));
    return img;
  }

  // Runs a resource action as the panel itself would.
  async function act(resource, action, id, input = {}) {
    const response = await fetch(`${base()}/api/resources/${resource}/actions/${action}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', ...headers() },
      body: JSON.stringify({ ids: [id], input, confirmation: '' }),
    });
    const body = await response.json().catch(() => ({}));
    if (!response.ok) throw new Error(body.message || t('Request failed ({n})', { n: response.status }));
    return body;
  }

  // A button that runs an action, says why when it can't, then reloads.
  function button(label, resource, action, id, reload) {
    const note = el('p', { class: 'd-error', role: 'alert' });
    const control = el('button', { class: 'd-button', type: 'button' }, t(label));
    control.addEventListener('click', async () => {
      control.disabled = true;
      note.textContent = '';
      try {
        await act(resource, action, id);
        reload();
      } catch (error) {
        note.textContent = error.message;
        control.disabled = false;
      }
    });
    return el('div', {}, control, note);
  }

  const chip = (value, tone = 'neutral') =>
    el('span', { class: `d-chip d-${tone}` }, words(value));

  const meter = (share, tone, label) =>
    el(
      'span',
      { class: 'd-meter', title: label },
      el('span', { class: 'd-meter-track' },
        el('span', { class: `d-meter-fill d-${tone}`, style: `width:${Math.max(0, Math.min(1, share)) * 100}%` })),
      el('span', { class: 'd-meter-label' }, label),
    );

  // A workflow drawn as steps; `off` states end it early.
  function steps(flow, value, off = []) {
    if (off.includes(value)) return chip(value, 'bad');
    const at = flow.indexOf(value);
    return el(
      'ol',
      { class: 'd-steps' },
      flow.map((step, i) =>
        el('li', { class: i < at ? 'done' : i === at ? 'now' : '', 'aria-current': i === at ? 'step' : null }, words(step))),
    );
  }

  // In a list cell a chip is enough; a record page has room for the steps.
  const workflow = (flow, tones, off) => ({
    show(node, value) {
      requestAnimationFrame(() => {
        node.replaceChildren(node.closest('td') ? chip(value, tones[value]) : steps(flow, value, off));
      });
      node.append(chip(value, tones[value]));
    },
  });

  const empty = (text) => el('p', { class: 'd-empty' }, text);

  // A panel's own words and faces.
  const vi = (words) => Object.assign(VI, words);
  document.head.append(el('link', {
    rel: 'stylesheet',
    href: 'https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@400;500;600;700&display=swap&subset=vietnamese',
  }));

  // Dashboard pieces.
  const tile = (span, title, ...body) =>
    el('section', { class: `tile s${span}` }, title && el('h2', {}, ...[].concat(title)), body);
  // Metric cards lead the page, the full width; the wide tile that shared their row takes it over.
  const board = (node, name, ...tiles) => {
    const list = tiles.flat().filter(Boolean);
    const metrics = list.filter((x) => x.querySelector(':scope > .figures'));
    const widen = (x) => { x.className = x.className.replace(/\bs\d+\b/, 's12'); };
    metrics.forEach((x) => {
      const before = list[list.indexOf(x) - 1];
      widen(x);
      if (before && !metrics.includes(before) && /\bs[5-9]\b/.test(before.className)) widen(before);
    });
    const rest = list.filter((x) => !metrics.includes(x));
    node.replaceChildren(el('div', { class: `board ${name}` }, el('div', { class: 'board-grid' }, [...metrics, ...rest])));
  };
  // Line icons for the metric cards, 24 x 24.
  const icons = {
    money: 'M3 6h18v12H3zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M6 12h.01M18 12h.01',
    box: 'M12 3 4 7v10l8 4 8-4V7zM4 7l8 4 8-4M12 11v10',
    people: 'M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7M3 20c0-3.3 2.7-6 6-6s6 2.7 6 6M16 4.5a3.5 3.5 0 0 1 0 6.5M18 14.5c1.8.9 3 3 3 5.5',
    chart: 'M4 20V10M10 20V4M16 20v-7M22 20H2',
    clock: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M12 7v5l3 2',
    check: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M8 12l3 3 5-6',
    file: 'M6 3h8l4 4v14H6zM14 3v4h4M9 13h6M9 17h6',
  };
  const iconFor = [
    ['money', ['Revenue, last {n} days', 'Average order', 'All-time sales', 'Annual recurring revenue', 'Monthly salaries', 'Stock value']],
    ['box', ['Orders', 'SKUs']],
    ['people', ['Employees', 'Active', 'Students', 'Teachers', 'Active subscriptions']],
    ['clock', ['Leave waiting', 'Contracts ending soon', 'Below reorder point', 'Waiting for review', 'Churn']],
    ['check', ['Leave approved', 'Orders to approve', 'Attendance', 'Trial conversion', 'Seats taken']],
    ['file', ['Published in 30 days', 'Enrollments in 30 days', 'New in 30 days']],
  ];
  const icon = (label) => {
    const found = iconFor.find(([, keys]) => keys.some((k) => t(k, { n: 30 }) === label || t(k, { n: 7 }) === label || t(k, { n: 90 }) === label));
    const ns = 'http://www.w3.org/2000/svg';
    const svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('aria-hidden', 'true');
    const path = document.createElementNS(ns, 'path');
    path.setAttribute('d', icons[found ? found[0] : 'chart']);
    svg.append(path);
    return svg;
  };
  // `items` are [label, value, change, note], one card each.
  const figures = (kind, items) => el('dl', { class: `figures ${kind}` }, items.filter(Boolean).map(([label, value, change, note]) =>
    el('div', {}, el('dd', { class: 'icon' }, icon(label)), el('dt', {}, label), el('dd', { class: 'value' }, value),
      (change || note) && el('dd', { class: 'note' }, change, note && el('span', {}, note)))));
  // `items` are [label, count, colour, path].
  const flow = (items) => el('ol', { class: 'flow' }, items.map(([label, count, colour, path]) => {
    const body = [el('b', {}, count), el('span', {}, label)];
    return el('li', { style: colour ? `--c:${colour}` : null }, path ? link(path, ...body) : el('div', {}, ...body));
  }));
  // `head` names the columns; a column in `numbers` is set right.
  const table = (head, rows, numbers = []) => el('div', { style: 'overflow-x:auto' }, el('table', { class: 'd-grid' },
    head && el('thead', {}, el('tr', {}, head.map((h, i) => el('th', { class: numbers.includes(i) ? 'n' : null }, h)))),
    el('tbody', {}, rows.map((row) => el('tr', {}, row.map((cell, i) => el('td', { class: numbers.includes(i) ? 'n' : null }, cell)))))));
  // Up or down against an earlier figure; nothing when there is none to compare.
  // `points` compares two percentages, `inverse` is for figures better when low.
  const trend = (now, before, { points = false, inverse = false } = {}) => {
    if (before === null || before === undefined || (!points && !before)) return null;
    const change = Math.round((points ? now - before : ((now - before) / before) * 100) * 10) / 10;
    const way = change === 0 ? 'flat' : change > 0 ? 'up' : 'down';
    const tone = way === 'flat' ? 'flat' : (change > 0) !== inverse ? 'good' : 'bad';
    const text = `${change > 0 ? '+' : ''}${change}${points ? ` ${t('pts')}` : '%'}`;
    return el('span', { class: `trend ${tone}` }, text);
  };
  // `points` are [label, value] pairs; every mark says its own figure on hover.
  const bars = (points, format = short, colour) => {
    const top = Math.max(1, ...points.map((p) => p[1]));
    return el('div', {},
      el('div', { class: 'bars', role: 'img', 'aria-label': points.map((p) => `${p[0]}: ${format(p[1])}`).join(', ') },
        points.map(([name, value]) => el('i', { title: `${name}: ${format(value)}` },
          el('b', { style: `--v:${(value / top) * 100}%${colour ? `;--c:${colour}` : ''}` })))),
      el('div', { class: 'axis' }, el('span', {}, points[0]?.[0] ?? ''), el('span', {}, points.at(-1)?.[0] ?? '')));
  };
  const svg = (tag, attrs = {}, ...children) => {
    const node = document.createElementNS('http://www.w3.org/2000/svg', tag);
    for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, value);
    node.append(...children);
    return node;
  };
  const area = (points, format = short) => {
    const top = Math.max(1, ...points.map((p) => p[1])) * 1.08;
    const step = 1000 / Math.max(1, points.length - 1);
    const line = points.map((p, i) => `${i ? 'L' : 'M'}${i * step},${200 - (p[1] / top) * 200}`).join('');
    const plot = svg('svg', { class: 'plot', viewBox: '0 0 1000 200', preserveAspectRatio: 'none', role: 'img', 'aria-label': points.map((p) => `${p[0]}: ${format(p[1])}`).join(', ') },
      svg('path', { class: 'fill', d: `${line}L1000,200L0,200Z` }),
      svg('path', { class: 'line', d: line }),
      ...points.map(([name, value], i) => svg('rect', { x: i * step - step / 2, y: 0, width: step, height: 200 },
        svg('title', {}, `${name}: ${format(value)}`))));
    return el('div', {}, plot, el('div', { class: 'axis' }, el('span', {}, points[0]?.[0] ?? ''), el('span', {}, points.at(-1)?.[0] ?? '')));
  };
  // `rows` are [name (text or node), value, shown].
  const rank = (rows) => {
    const top = Math.max(1, ...rows.map((r) => r[1]));
    return el('ol', { class: 'rank' }, rows.map(([name, value, shown]) =>
      el('li', {}, el('span', {}, name), el('strong', {}, shown ?? short(value)),
        el('i', {}, el('b', { style: `--v:${(value / top) * 100}%` })))));
  };
  // `parts` are [name, value, colour].
  const split = (parts) => el('div', {},
    el('div', { class: 'split' }, parts.filter((p) => p[1]).map(([name, value, colour]) =>
      el('i', { style: `--v:${value};--c:${colour}`, title: `${name}: ${value}` }))),
    el('div', { class: 'legend' }, parts.map(([name, value, colour]) => el('span', { style: `--c:${colour}` }, `${name} ${value}`))));

  window.demo = { t, vi, el, money, short, day, clock, initials, words, base, link, picture, act, button, chip, meter, steps, workflow, empty, tile, board, figures, flow, table, bars, area, rank, split, trend };
})();
