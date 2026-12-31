(() => {
  const { el, day, link, button, chip, empty, workflow, t } = window.demo;

  activeadmin.field('post-state', workflow(
    ['draft', 'pending_review', 'scheduled', 'published'],
    { draft: 'neutral', pending_review: 'warn', scheduled: 'info', published: 'good', archived: 'bad' },
    ['archived'],
  ));

  const paragraphs = (html) =>
    [...new DOMParser().parseFromString(html || '', 'text/html').body.querySelectorAll('p, li, h1, h2, h3')]
      .map((n) => n.textContent.trim()).filter(Boolean);

  // How the post reads in a search result, what is missing, and the article.
  activeadmin.slot('post-preview', {
    render(node, post) {
      const text = paragraphs(post.body);
      const title = post.seo_title || post.title || '';
      const summary = post.seo_description || text.join(' ').slice(0, 155);
      const count = text.join(' ').split(/\s+/).filter(Boolean).length;
      const checks = [
        [title.length >= 20 && title.length <= 60, t('Title is {n} characters (aim for 20 to 60)', { n: title.length })],
        [Boolean(post.seo_description), t('Has its own search description')],
        [count >= 300, t('{n} words (aim for 300 or more)', { n: count })],
        [Boolean(post.cover), t('Has a cover picture')],
        [Boolean(post.slug), t('Has an address')],
      ];
      node.append(
        el('section', { class: 'd-panel' },
          el('h2', {}, t('Search preview · {ok} of {all} checks pass', { ok: checks.filter((c) => c[0]).length, all: checks.length })),
          el('div', { class: 'cms-google' }, el('cite', {}, `example.com › ${post.slug || ''}`), el('b', {}, title), el('span', {}, summary)),
          el('ul', { class: 'cms-checks' }, checks.map(([ok, label]) => el('li', {}, chip(ok ? 'ok' : 'fix', ok ? 'good' : 'warn'), label)))),
        el('section', { class: 'd-panel' },
          el('h2', {}, t('Reading view')),
          el('article', { class: 'cms-article' }, el('h3', {}, post.title || ''), text.map((p) => el('p', {}, p)))));
    },
  });

  activeadmin.page('editorial-desk', {
    render(node, data, { reload }) {
      node.append(
        el('div', { class: 'd-columns', style: 'margin-bottom:1rem' }, data.stages.map((stage) =>
          el('section', { class: 'd-column' },
            el('h2', {}, t(stage.label), el('span', {}, stage.total)),
            stage.posts.length === 0 ? empty(t('Nothing here.')) : stage.posts.map((post) =>
              el('article', { class: 'd-ticket' },
                link(`posts/${post.id}`, post.title),
                el('small', {}, `${post.author} · ${post.category}`),
                el('footer', {}, el('span', { class: 'd-sub' }, day(post.at)),
                  button(stage.next, 'posts', stage.action, post.id, reload))))))),
        el('section', { class: 'd-panel' },
          el('h2', {}, t('Going out in the next two weeks')),
          el('div', { class: 'cms-week' }, data.days.map((d) =>
            el('div', { class: 'cms-day' }, el('span', {}, day(d.date)), d.posts.map((p) => link(`posts/${p.id}`, p.title)))))));
    },
  });
})();

// The newsroom's front page.
(() => {
  const { t, vi, fonts, el, short, day, link, empty, tile, board, bars, rank, split, words, trend, stat } = window.demo;
  fonts('family=Playfair+Display:wght@600;800;900&family=Source+Serif+4:opsz,wght@8..60,400;8..60,600;8..60,700');
  vi({
    'Overview': 'Tổng quan', 'Most read': 'Đọc nhiều nhất', '{n} views': '{n} lượt xem', 'by {name}': '{name} viết', 'Also widely read': 'Cũng được đọc nhiều',
    'Published in 30 days': 'Đăng trong 30 ngày', '{n} a post on average': 'trung bình {n} mỗi bài', '{n} drafts behind them': 'còn {n} bản nháp', 'Views': 'Lượt xem', 'Waiting for review': 'Chờ duyệt', 'Where every story stands': 'Bài viết đang ở đâu',
    'Published each month': 'Số bài đăng mỗi tháng', 'Readers by section': 'Độc giả theo chuyên mục', 'Publishing calendar': 'Lịch xuất bản',
    'Published': 'Đã đăng', 'draft': 'nháp', 'archived': 'lưu trữ', 'No posts yet.': 'Chưa có bài viết.',
  });

  activeadmin.card('cms-board', {
    render(node, d) {
      const [lead, ...rest] = d.top;
      const date = new Date(d.today).toLocaleDateString(document.documentElement.lang.startsWith('vi') ? 'vi-VN' : 'en-GB', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' });
      board(node, 'cms',
        el('div', { class: 's12 cms-mast' }, el('span', {}, date)),
        stat({ span: 4, label: 'Published in 30 days', mark: 'newspaper', value: d.recent, change: trend(d.recent, d.recent_before), note: t('vs the {n} days before', { n: 30 }) }),
        stat({ span: 4, label: 'Views', mark: 'eye', value: d.views.toLocaleString('en-US'), note: t('{n} a post on average', { n: short(d.views / Math.max(1, d.posts)) }) }),
        stat({ span: 4, label: 'Waiting for review', mark: 'clock', value: d.review, note: t('{n} drafts behind them', { n: d.drafts }) }),
        el('section', { class: 'tile s7 cms-lead' },
          el('h2', {}, t('Most read')),
          lead ? [link(`posts/${lead.id}`, el('h3', {}, lead.title)), el('p', {}, lead.teaser),
            el('footer', {}, el('b', {}, t('{n} views', { n: lead.views.toLocaleString('en-US') })), el('span', {}, t('by {name}', { name: lead.author ?? '?' })), el('span', {}, lead.category))]
            : empty(t('No posts yet.'))),
        el('section', { class: 'tile s5 cms-also' }, el('h2', {}, t('Also widely read')),
          el('ol', {}, rest.map((p) => el('li', {}, link(`posts/${p.id}`, p.title), el('span', { class: 'd-sub' }, t('{n} views', { n: short(p.views) })))))),
        tile(12, t('Where every story stands'), split([
          [t('Published'), d.published, 'var(--d-ink)'], [words('scheduled'), d.scheduled, 'var(--cms-blue)'], [words('pending_review'), d.review, 'var(--cms-red)'],
          [words('draft'), d.drafts, 'var(--cms-ochre)'], [words('archived'), d.archived, 'var(--d-line)']])),
        tile(6, t('Published each month'), el('div', { style: '--h:10rem' }, bars(d.months, (n) => n, 'var(--d-ink)'))),
        tile(6, t('Readers by section'), rank(d.categories.map(([name, views]) => [name, views, short(views)]))),
        tile(12, t('Publishing calendar'), el('div', { class: 'cms-fortnight' }, d.calendar.map((c) =>
          el('div', { class: c.today ? 'today' : '' }, el('span', {}, day(c.date)),
            c.posts.map((p) => el('a', { class: p.status, href: `${window.demo.base()}/posts/${p.id}`, title: p.title }, p.title)))))));
    },
  });
})();
