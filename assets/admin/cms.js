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
                el('small', {}, `${post.author}, ${post.category}`),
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
  const { t, vi, el, short, day, link, empty, tile, board, bars, rank, words, trend, figures, flow, table } = window.demo;
  vi({
    'Overview': 'Tổng quan', 'Publishing calendar': 'Lịch xuất bản', 'From draft to published': 'Từ nháp đến đăng', 'Most read': 'Đọc nhiều nhất', 'Readership': 'Lượng đọc',
    'Published in 30 days': 'Đăng trong 30 ngày', '{n} a post on average': 'trung bình {n} mỗi bài', 'Views': 'Lượt xem', 'Waiting for review': 'Chờ duyệt', '{n} drafts behind them': 'còn {n} bản nháp',
    'Published each month': 'Số bài đăng mỗi tháng', 'Readers by section': 'Độc giả theo chuyên mục',
    'Published': 'Đã đăng', 'draft': 'nháp', 'archived': 'lưu trữ', 'No posts yet.': 'Chưa có bài viết.',
  });

  activeadmin.card('cms-board', {
    render(node, d) {
      board(node, 'cms',
        tile(12, [t('Publishing calendar'), el('small', {}, day(d.today))], el('div', { class: 'cms-fortnight' }, d.calendar.map((c) =>
          el('div', { class: c.today ? 'today' : '' }, el('span', {}, day(c.date)),
            c.posts.map((p) => el('a', { class: p.status, href: `${window.demo.base()}/posts/${p.id}`, title: p.title }, p.title)))))),
        tile(12, t('From draft to published'), flow([
          [words('draft'), d.drafts, 'var(--d-line-strong)', '_pages/editorial-desk'],
          [words('pending_review'), d.review, 'var(--d-warn)', '_pages/editorial-desk'],
          [words('scheduled'), d.scheduled, 'var(--d-info)', '_pages/editorial-desk'],
          [t('Published'), d.published, 'var(--d-good)', 'posts'],
          [words('archived'), d.archived, 'var(--d-line)', 'posts'],
        ])),
        tile(8, t('Most read'), d.top.length === 0 ? empty(t('No posts yet.')) : el('ol', { class: 'cms-read' }, d.top.map((p) =>
          el('li', {}, el('div', {}, link(`posts/${p.id}`, p.title), el('span', { class: 'd-sub' }, p.teaser)),
            el('span', {}, p.author), el('span', {}, p.category), el('b', {}, p.views.toLocaleString('en-US')))))),
        tile(4, t('Readership'), figures('ledger', [
          [t('Views'), d.views.toLocaleString('en-US'), null, t('{n} a post on average', { n: short(d.views / Math.max(1, d.posts)) })],
          [t('Published in 30 days'), d.recent, trend(d.recent, d.recent_before), t('vs the {n} days before', { n: 30 })],
          [t('Waiting for review'), d.review, null, t('{n} drafts behind them', { n: d.drafts })],
        ])),
        tile(6, t('Published each month'), bars(d.months, (n) => n)),
        tile(6, t('Readers by section'), rank(d.categories.map(([name, views]) => [name, views, short(views)]))));
    },
  });
})();
