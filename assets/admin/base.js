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
   "Scheduled": "Đã hẹn"
  };
  const vietnamese = () => document.documentElement.lang.startsWith('vi');
  const t = (text, values = {}) =>
    ((vietnamese() && VI[text]) || text).replace(/\{(\w+)\}/g, (_, key) => values[key]);

  const money = (n) => `${Number(n || 0).toLocaleString('en-US')} ₫`;
  const short = (n) =>
    new Intl.NumberFormat('en', { notation: 'compact', maximumFractionDigits: 1 }).format(n || 0);
  const day = (value) =>
    value ? new Date(value).toLocaleDateString('en-GB', { day: '2-digit', month: 'short' }) : '—';
  const initials = (name) =>
    String(name || '?').trim().split(/\s+/).slice(-2).map((w) => w[0]).join('').toUpperCase();
  const words = (value) => {
    const text = t(String(value ?? '')).replaceAll('_', ' ');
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

  window.demo = { t, el, money, short, day, initials, words, base, link, picture, act, button, chip, meter, steps, workflow, empty };
})();
