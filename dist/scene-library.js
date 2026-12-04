(function(root, factory) {
  const api = factory();
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.LunivraSceneLibrary = api;
})(typeof window === 'object' ? window : this, function() {
  'use strict';
  const INFO = {
    moonlight:['nature','月白 · 月白'], amber_warm:['warm','琥珀 · 奶杏'], ocean_static:['nature','海蓝 · 浅青'],
    mist_dawn:['nature','雾蓝 · 云白'], forest_calm:['nature','松绿 · 叶绿'], afterglow:['warm','杏桃 · 淡紫'],
    blue_hour:['nature','靛蓝 · 蓝紫'], cyber_duo:['flow','雾蓝 · 淡紫'], wave_rainbow:['flow','波浪 · 光谱'], prism_wave:['flow','虹彩 · 光谱'],
    celadon:['nature','青绿 · 月白'], sakura:['warm','雾粉 · 霜白'], sand:['warm','香槟 · 银灰'], aurora:['flow','薄荷 · 鸢紫'],
    bamboo:['nature','竹青 · 米白'],
    glacier:['nature','冰蓝 · 霜白'],
    iris:['warm','鸢紫 · 珠白'],
    terracotta:['warm','陶红 · 奶杏'],
    crimson_moon:['warm','绯红 · 藕粉'],
    tide:['flow','海青 · 银蓝'],
    firefly:['flow','萤绿 · 浅金'],
    starlit:['flow','星蓝 · 雾紫'],
    peach_cloud:['warm','紫雾 · 桃粉 · 杏光'],
    deep_sea:['nature','海青 · 深蓝 · 鸢紫'],
    rose_nebula:['warm','星蓝 · 薰紫 · 玫瑰'],
    jade_stream:['nature','翡翠 · 浅绿 · 米金'],
    autumn_glow:['warm','铜橙 · 蜜金 · 奶油'],
    rain_neon:['warm','湖青 · 蓝紫 · 玫红'],
    opal:['nature','浅青 · 雾紫 · 珠粉'],
    mountain_haze:['nature','靛灰 · 雾蓝 · 藕粉'],
    candlelight:['flow','烛金 · 暖杏'],
    pine_wind:['flow','松绿 · 浅苔'],
    moon_tide:['flow','月蓝 · 银白'],
    velvet_night:['flow','绒紫 · 暗玫瑰'],
  };
  const FAVORITES_KEY = 'lunivra.scene-favorites.v1';

  function createFavoriteStore(storage) {
    let favorites = new Set();
    try {
      const saved = JSON.parse(storage?.getItem(FAVORITES_KEY) || '[]');
      if (Array.isArray(saved)) favorites = new Set(saved.filter(id => typeof id === 'string' && Object.hasOwn(INFO, id)));
    } catch { /* Keep malformed or unavailable storage untouched until an explicit save. */ }
    return {
      has: id => favorites.has(id),
      toggle(id) {
        if (!Object.hasOwn(INFO, id)) throw new Error('未找到该场景');
        const next = new Set(favorites);
        next.has(id) ? next.delete(id) : next.add(id);
        if (!storage) throw new Error('收藏暂时无法保存，请重试');
        // Commit the visible state only after storage accepts the preference.
        storage.setItem(FAVORITES_KEY, JSON.stringify([...next]));
        favorites = next;
      },
    };
  }

  function create({ notify }) {
    const grid = document.getElementById('sceneLibraryGrid');
    const modal = document.getElementById('sceneLibraryModal');
    const filters = [...modal.querySelectorAll('.gallery-filters button')];
    const empty = modal.querySelector('.gallery-empty');
    let category = 'all', storage, previousRender = null;
    try { storage = window.localStorage; } catch { /* Storage may be disabled by the host. */ }
    const favorites = createFavoriteStore(storage);

    function filter() {
      let count = 0;
      filters.forEach(button => button.setAttribute('aria-pressed', String(button.dataset.filter === category)));
      for (const tile of grid.querySelectorAll('.scene-tile')) {
        if (tile.classList.contains('is-add')) continue;
        const id = tile.querySelector('.scene-tile-main')?.dataset.sceneId;
        tile.hidden = !(category === 'all' || (category === 'mine'
          ? favorites.has(id) || tile.dataset.category === 'mine' : tile.dataset.category === category));
        if (!tile.hidden) count++;
        const heart = tile.querySelector('.scene-favorite');
        if (heart) {
          heart.setAttribute('aria-pressed', String(favorites.has(id)));
          heart.setAttribute('aria-label', (favorites.has(id) ? '取消收藏' : '收藏') + tile.querySelector('.tile-name').textContent);
          heart.title = heart.getAttribute('aria-label');
        }
      }
      empty.classList.toggle('hidden', count > 0);
      grid.classList.toggle('hidden', count === 0);
    }

    function refresh({ activeId, palettes }) {
      const home = document.getElementById('presetGrid');
      const title = document.getElementById('heroTitle').textContent;
      const palette = palettes.find(item => item.id === activeId);
      const nextRender = [home.firstElementChild, grid.firstElementChild, activeId, title, palette?.board_color, palette?.ram_color, JSON.stringify(palette?.ram_gradient)];
      // Brightness drags update readouts frequently; unchanged scene choices need no DOM work.
      if (previousRender && nextRender.every((value, index) => value === previousRender[index])) return;
      previousRender = nextRender;
      for (const tile of document.querySelectorAll('.scene-tile')) {
        const main = tile.querySelector('.scene-tile-main');
        if (!main) continue;
        const id = main.dataset.sceneId, meta = INFO[id] || ['mine', '自己的灯光'];
        tile.dataset.category = meta[0];
        if (!main.querySelector('.tile-detail')) {
          const caption = document.createElement('span');
          caption.className = 'tile-detail'; caption.textContent = meta[1]; main.append(caption);
        }
        if (tile.parentElement === grid && !tile.querySelector('.scene-favorite') && Object.hasOwn(INFO, id)) {
          const heart = document.createElement('button');
          heart.type = 'button'; heart.className = 'scene-favorite';
          heart.innerHTML = '<svg viewBox="0 0 20 20" aria-hidden="true"><path d="M10 17s-7-4.4-7-9.2a4 4 0 0 1 7-2.6A4 4 0 0 1 17 7.8C17 12.6 10 17 10 17Z"/></svg>';
          heart.addEventListener('click', () => {
            try { favorites.toggle(id); filter(); }
            catch { notify('收藏未能保存，请重试'); }
          });
          tile.append(heart);
        }
      }
      const activeTile = [...document.querySelectorAll('.scene-tile-main')].find(button => button.dataset.sceneId === activeId);
      document.getElementById('galleryCurrentName').textContent = activeTile?.querySelector('.tile-name')?.textContent
        || title;
      const spectrum = activeId === 'wave_rainbow' || activeId === 'prism_wave';
      document.documentElement.style.setProperty('--gallery-a', palette?.board_color || (spectrum ? '#75BBD8' : '#8e98a5'));
      document.documentElement.style.setProperty('--gallery-b', palette?.ram_color || (spectrum ? '#D59BDC' : '#a8b0bb'));
      const stops = [palette?.board_color, ...(palette?.ram_gradient?.length ? palette.ram_gradient : [palette?.ram_color])].filter(Boolean);
      document.documentElement.style.setProperty('--gallery-palette', stops.length > 1 ? `linear-gradient(135deg, ${stops.join(', ')})` : `linear-gradient(135deg, var(--gallery-a), var(--gallery-b))`);
      filter();
    }

    filters.forEach(button => button.addEventListener('click', () => {
      category = button.dataset.filter; filter(); grid.scrollTop = 0;
    }));
    document.getElementById('galleryBackBtn').addEventListener('click', () => document.getElementById('closeSceneLibraryBtn').click());
    return { refresh };
  }

  return { create, createFavoriteStore };
});
