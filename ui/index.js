  const { invoke } = window.__TAURI__.core;
  const win = window.__TAURI__.window.getCurrentWindow();
  const $ = id => document.getElementById(id);
  const pct = v => v == null ? 'n/a' : v + '%';
  let st, cfg = { lang: 'auto', theme: 'auto' }, cells = [], total = 0, lastCs = null;
  let topo = null, sel = new Set(), mode = 'auto', page = 'dashboard', keyCores = [-1, -1, -1];
  let scanned = null, scannedOnce = false, policyData = null, lastPolicyKey = '', lastPolicyShape = '', lastPolicyAt = 0, wlBusy = false;
  let bgScanned = null, bgScannedOnce = false, bgBusy = false;
  let wlQuery = '', wlSearchTimer = 0;
  // Processes added during this session stay at the top of the whitelist; a
  // search query additionally floats its matches above everything else.
  let wlRecent = new Set();
  let localApps = null, localAppsLoading = false;
  let recHistory = [], recLastAt = 0;
  let recBusy = false;
  const REC_WINDOW_MS = 120000;

  const fail = e => { $('err').textContent = String(e); $('err').hidden = false; setTimeout(() => $('err').hidden = true, 5000); };
  let toastTimer = null;
  function toast(msg) {
    const el = $('toast'); if (!el) return;
    el.textContent = msg;
    el.classList.add('on');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.remove('on'), 1900);
  }

  function showPage(p) {
    page = p;
    document.querySelectorAll('.page').forEach(s => s.classList.toggle('on', s.id === 'page-' + p));
    document.querySelectorAll('.nav-item').forEach(b => b.classList.toggle('on', b.dataset.page === p));
    const sc = document.querySelector('.content');
    if (sc) sc.scrollTop = 0;
    if (p === 'whitelist') { renderWhitelistPage(); if (!scannedOnce && !wlBusy) runScan(); if (!bgScannedOnce && !bgBusy) runBgScan(); runLocalScan(); }
    if (p === 'dashboard') { tick(); recLastAt = Date.now(); refreshRecord(); }
  }
  document.querySelectorAll('.nav-item').forEach(b => b.onclick = () => showPage(b.dataset.page));

  function setRing(active, n) {
    $('ringTxt').textContent = n ? `${active}/${n}` : '—';
    $('arc').style.strokeDashoffset = 163.4 * (1 - (n ? active / n : 0));
    $('ring').classList.toggle('part', n > 0 && active < n);
  }

  function renderStatus(s) {
    st = s;
    $('plan').textContent = s.scheme;
    $('plan2').textContent = s.scheme;
    $('scheme').textContent = s.scheme;
    $('sw').classList.toggle('on', s.unparked);
    $('state').textContent = t(s.unparked ? 'on' : 'off');
    $('state').classList.toggle('on', s.unparked);
    $('hint').textContent = t(s.unparked ? 'hint_on' : 'hint_off');
    $('ac').textContent = t('ac', { v: pct(s.values[0]) });
    $('dc').textContent = t('dc', { v: pct(s.values[1]) });
    $('bk').textContent = t(s.has_backup ? 'bk_yes' : 'bk_no');
    if (!total) setRing(s.unparked ? s.cores : 0, s.cores);
  }

  async function call(cmd, args) {
    $('err').hidden = true;
    $('sw').disabled = true;
    let r = null;
    try { r = await invoke(cmd, args); renderStatus(r); } catch (e) { fail(e); }
    $('sw').disabled = false;
    return r;
  }

  function build(n) {
    total = n;
    $('grid').style.gridTemplateColumns = `repeat(${n > 8 ? 8 : 4},1fr)`;
    $('grid').innerHTML = Array.from({ length: n }, (_, i) => `<div class="c"><div class="f"></div><i>${i}</i><u></u></div>`).join('');
    cells = [...$('grid').children].map(el => ({ el, f: el.firstChild, u: el.lastChild }));
  }

  function parseCoreName(name) {
    const p = String(name).split(',');
    return p.length === 2 ? [Number(p[0]), Number(p[1])] : [0, Number(name) || 0];
  }

  function paint(cs) {
    lastCs = cs;
    if (cs.length !== total) build(cs.length);
    const byKey = new Map();
    if (topo) topo.sets.forEach(s => byKey.set(s.group + ':' + s.logical, s));
    const game = new Set(topo ? ((mode === 'custom' && sel.size) ? sel : (topo.auto_game_sets || [])) : []);
    const bg = new Set(topo ? (topo.auto_bg_sets || []) : []);
    let parked = 0, util = 0, mhz = 0;
    cs.forEach((c, i) => {
      const k = cells[i];
      const [g, l] = parseCoreName(c.name);
      const ts = byKey.get(g + ':' + l);
      parked += c.parked;
      util += c.util; mhz += c.mhz;
      k.el.classList.toggle('p', c.parked);
      k.el.classList.toggle('game', !c.parked && !!ts && game.has(ts.id));
      k.el.classList.toggle('smtbg', !c.parked && !!ts && bg.has(ts.id));
      k.f.style.transform = 'scaleY(' + (c.util / 100) + ')';
      k.u.textContent = c.parked ? 'P' : `${Math.round(c.util)}% · ${(c.mhz / 1000).toFixed(1)}G`;
      k.el.title = t(c.parked ? 'core_p' : 'core_u', { i, u: Math.round(c.util), g: (c.mhz / 1000).toFixed(1) });
    });
    setRing(cs.length - parked, cs.length);
    $('avg').textContent = `${Math.round(util / cs.length)}% · ${(mhz / cs.length / 1000).toFixed(1)} GHz · ${t('parked', { n: parked })}`;
  }

  async function tick() {
    if (document.hidden) return;
    try {
      const cs = await invoke('cores');
      if (cs.length) paint(cs);
    } catch (e) { fail(e); }
    if (Date.now() - lastPolicyAt >= 3000) {
      lastPolicyAt = Date.now();
      try { policyData = await invoke('policy_state'); renderPolicy(policyData); } catch (_) {}
    }
    if (page === 'dashboard' && Date.now() - recLastAt >= 900) {
      recLastAt = Date.now();
      refreshRecord();
    }
  }

  // ---- frame-rate & CPU-scheduling history charts ----
  function recordColors() {
    const cs = getComputedStyle(document.documentElement);
    const v = n => cs.getPropertyValue(n).trim();
    return {
      acc: v('--acc') || '#0066cc',
      green: v('--green') || '#34c759',
      mut: v('--mut') || '#6e6e73',
      grid: v('--line-soft') || 'rgba(120,120,128,0.18)',
    };
  }
  function fitCanvas(cv) {
    const dpr = window.devicePixelRatio || 1;
    const w = cv.clientWidth || 320, h = cv.clientHeight || 150;
    const W = Math.round(w * dpr), H = Math.round(h * dpr);
    if (cv.width !== W || cv.height !== H) { cv.width = W; cv.height = H; }
    const ctx = cv.getContext('2d');
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    return { ctx, w, h };
  }
  function drawEmpty(ctx, w, h, text) {
    ctx.fillStyle = recordColors().mut;
    ctx.font = '12px -apple-system, "Segoe UI", sans-serif';
    ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
    ctx.fillText(text, w / 2, h / 2);
  }
  function chartFrame(ctx, w, h, tEnd, labelMax) {
    const padL = 38, padR = 34, padT = 10, padB = 20;
    const pw = Math.max(10, w - padL - padR), ph = Math.max(10, h - padT - padB);
    const col = recordColors();
    ctx.font = '10px -apple-system, "Segoe UI", sans-serif';
    ctx.strokeStyle = col.grid; ctx.lineWidth = 1;
    ctx.fillStyle = col.mut;
    for (let i = 0; i <= 2; i++) {
      const y = padT + ph * i / 2;
      ctx.beginPath(); ctx.moveTo(padL, y + 0.5); ctx.lineTo(padL + pw, y + 0.5); ctx.stroke();
      ctx.textAlign = 'right'; ctx.textBaseline = 'middle';
      ctx.fillText(String(Math.round(labelMax * (1 - i / 2) * 10) / 10), padL - 6, y);
    }
    ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic';
    ctx.fillText('-120s', padL, h - 5);
    ctx.textAlign = 'right';
    ctx.fillText('now', padL + pw, h - 5);
    const tStart = tEnd - REC_WINDOW_MS;
    return {
      col, padL, padT, pw, ph,
      xOf: t => padL + Math.max(0, Math.min(1, (t - tStart) / REC_WINDOW_MS)) * pw,
      yOf: v => padT + (1 - Math.max(0, Math.min(1, v / labelMax))) * ph,
    };
  }
  function strokeSegments(ctx, pts, color, width) {
    ctx.strokeStyle = color; ctx.lineWidth = width; ctx.lineJoin = 'round'; ctx.lineCap = 'round';
    ctx.beginPath(); let pen = false;
    for (const p of pts) {
      if (p.y == null) { pen = false; continue; }
      if (!pen) { ctx.moveTo(p.x, p.y); pen = true; } else ctx.lineTo(p.x, p.y);
    }
    ctx.stroke();
  }
  function drawFpsChart() {
    const cv = $('fpsChart'); if (!cv) return;
    const { ctx, w, h } = fitCanvas(cv);
    const nowEl = $('fpsNow');
    if (!cfg.record_fps && nowEl) nowEl.textContent = t('rec_off');
    const data = recHistory || [];
    if (!data.length || !data.some(s => s.fps != null)) {
      if (cfg.record_fps && nowEl) nowEl.textContent = '—';
      drawEmpty(ctx, w, h, t('chart_no_data'));
      return;
    }
    const lastT = data[data.length - 1].t;
    let maxV = 0;
    for (const s of data) if (s.fps != null && s.fps > maxV) maxV = s.fps;
    if (cfg.record_fps && nowEl) {
      const latest = [...data].reverse().find(s => s.fps != null);
      nowEl.textContent = latest ? Math.round(latest.fps) + ' FPS' : '—';
    }
    const maxY = Math.max(30, Math.ceil((maxV * 1.1) / 10) * 10);
    const f = chartFrame(ctx, w, h, lastT, maxY);
    const pts = data.map(s => ({ x: f.xOf(s.t), y: s.fps == null ? null : f.yOf(s.fps) }));
    strokeSegments(ctx, pts, f.col.acc, 2);
    const lastPt = [...pts].reverse().find(p => p.y != null);
    if (lastPt) { ctx.fillStyle = f.col.acc; ctx.beginPath(); ctx.arc(lastPt.x, lastPt.y, 2.6, 0, Math.PI * 2); ctx.fill(); }
  }
  function drawSchedChart() {
    const cv = $('schedChart'); if (!cv) return;
    const { ctx, w, h } = fitCanvas(cv);
    const nowEl = $('schedNow');
    if (!cfg.record_sched && nowEl) nowEl.textContent = t('rec_off');
    const data = recHistory || [];
    if (!data.length || !data.some(s => s.cpu != null || s.active)) {
      if (cfg.record_sched && nowEl) nowEl.textContent = '—';
      drawEmpty(ctx, w, h, t('chart_no_data'));
      return;
    }
    const lastT = data[data.length - 1].t;
    let maxCores = 0;
    for (const s of data) maxCores = Math.max(maxCores, s.active ? Math.max(s.game_cores || 0, s.bg_cores || 0) : 0);
    const maxCore = Math.max(1, Math.ceil(maxCores * 1.1));
    if (cfg.record_sched && nowEl) {
      const latest = [...data].reverse().find(s => s.cpu != null || s.active);
      const parts = [];
      if (latest && latest.cpu != null) parts.push(Math.round(latest.cpu) + '%');
      if (latest && latest.active) parts.push(t('rec_cores', { n: latest.game_cores }));
      nowEl.textContent = parts.length ? parts.join(' · ') : '—';
    }
    const f = chartFrame(ctx, w, h, lastT, 100);
    const cpuPts = data.map(s => ({ x: f.xOf(s.t), y: s.cpu == null ? null : f.yOf(s.cpu) }));
    strokeSegments(ctx, cpuPts, f.col.acc, 2);
    const yCore = v => f.padT + (1 - Math.max(0, Math.min(1, v / maxCore))) * f.ph;
    ctx.strokeStyle = f.col.green; ctx.lineWidth = 1.8; ctx.lineJoin = 'round';
    ctx.beginPath(); let pen = false, prevY = null;
    for (const s of data) {
      const x = f.xOf(s.t);
      const y = yCore(s.active ? s.game_cores : 0);
      if (!pen) { ctx.moveTo(x, y); pen = true; }
      else { ctx.lineTo(x, prevY); ctx.lineTo(x, y); }
      prevY = y;
    }
    ctx.stroke();
    ctx.font = '10px -apple-system, "Segoe UI", sans-serif';
    ctx.fillStyle = f.col.mut; ctx.textAlign = 'left'; ctx.textBaseline = 'middle';
    ctx.fillText(String(maxCore), f.padL + f.pw + 5, f.padT);
    ctx.fillText('0', f.padL + f.pw + 5, f.padT + f.ph);
  }
  function drawRecordCharts() { drawFpsChart(); drawSchedChart(); }
  async function refreshRecord() {
    try { recHistory = await invoke('record_history'); drawRecordCharts(); } catch (_) {}
  }
  async function setRecordFlag(field, on) {
    if (recBusy) {
      $('recFps').checked = !!cfg.record_fps;
      $('recSched').checked = !!cfg.record_sched;
      return;
    }
    recBusy = true;
    try {
      cfg = await invoke('set_config', { cfg: { ...cfg, [field]: !!on } });
      $('recFps').checked = !!cfg.record_fps;
      $('recSched').checked = !!cfg.record_sched;
      recLastAt = 0;
      refreshRecord();
      toast(t('toast_saved'));
    } catch (e) {
      $('recFps').checked = !!cfg.record_fps;
      $('recSched').checked = !!cfg.record_sched;
      fail(e);
    }
    recBusy = false;
  }

  // ---- core binding editor ----
  async function loadTopo() {
    try {
      topo = await invoke('topology_detail');
      lastPolicyKey = '';
      const saved = (cfg.custom_sets || []).filter(id => topo.sets.some(s => s.id === id));
      mode = saved.length ? 'custom' : 'auto';
      sel = new Set(saved.length ? saved : (topo.auto_game_sets || []));
      if (Array.isArray(cfg.key_cores) && cfg.key_cores.length === 3) keyCores = cfg.key_cores.map(Number);
      renderTopo();
      renderPolicy(policyData);
      if (lastCs) paint(lastCs);
    } catch (e) { fail(e); }
  }

  function setMode(m) {
    if (m === 'custom' && topo && sel.size === 0) sel = new Set(topo.auto_game_sets || []);
    mode = m;
    renderTopo();
  }

  function sortedSets() {
    return topo ? [...topo.sets].sort((a, b) => (a.group - b.group) || (a.logical - b.logical)) : [];
  }

  function renderTopo() {
    if (!topo) return;
    let kind = t('kind_' + topo.kind);
    if (topo.kind === 'tiered_cores') {
      const tiers = new Set((topo.sets || []).map(s => s.efficiency_class)).size;
      kind = t(tiers >= 3 ? 'kind_tiered_3' : 'kind_tiered_2');
    }
    $('topoKind').textContent = kind;
    $('topoKind2').textContent = kind;
    $('topoBig').textContent = String(topo.logical_count) + ' · ' + kind;
    const l3 = (topo.l3_groups || []).map(g => `${g.size_mib} MiB`).join(' · ') || '—';
    const chips =
      `<span class="kchip"><b>${topo.logical_count}</b>&nbsp;${t('meta_logical')}</span>` +
      `<span class="kchip">${t('meta_l3')}: <b>${l3}</b></span>` +
      `<span class="kchip">${t('meta_groups')}: <b>${topo.groups}</b></span>` +
      `<span class="kchip acc">${t('meta_plan')}</span>`;
    $('dashTopo').innerHTML = chips;
    $('topoMeta').innerHTML = chips;

    const sets = sortedSets();
    const autoGame = new Set(topo.auto_game_sets || []);
    const autoBg = new Set(topo.auto_bg_sets || []);
    $('coregrid').style.gridTemplateColumns = `repeat(${sets.length > 8 ? 8 : 4}, 1fr)`;
    $('coregrid').innerHTML = sets.map(s => {
      const on = mode === 'custom' ? sel.has(s.id) : autoGame.has(s.id);
      const bg = mode === 'auto' && autoBg.has(s.id);
      return `<button class="corebtn${on ? ' on' : ''}${bg ? ' bg' : ''}" data-id="${s.id}" aria-pressed="${on}" aria-label="${t('core_tile_tip', { c: s.core_index, l: s.logical })}" title="${t('core_tile_tip', { c: s.core_index, l: s.logical })}">${s.logical}<small>#${s.core_index}</small></button>`;
    }).join('');
    $('coregrid').querySelectorAll('.corebtn').forEach(b => b.onclick = () => {
      if (mode !== 'custom') setMode('custom');
      const id = Number(b.dataset.id);
      if (sel.has(id)) sel.delete(id); else sel.add(id);
      renderTopo();
    });
    $('mode').querySelectorAll('button').forEach(b => b.classList.toggle('on', b.dataset.mode === mode));
    const n = mode === 'custom' ? sel.size : autoGame.size;
    const chosen = mode === 'custom' ? sets.filter(s => sel.has(s.id)) : sets.filter(s => autoGame.has(s.id));
    const phys = new Set(chosen.map(s => (s.group || 0) + ':' + s.core_index)).size;
    $('selCount').textContent = t('sel_count', { n: chosen.length, c: phys });
    $('bindChips').innerHTML =
      `<span class="kchip acc">${t(mode === 'custom' ? 'mode_custom' : 'mode_auto')}</span>` +
      `<span class="kchip">${t('game_cores')}: <b>${chosen.length}</b></span>` +
      `<span class="kchip">${t('legend_bg')}: <b>${autoBg.size}</b></span>` +
      `<span class="kchip">${t('meta_logical')}: <b>${sets.length}</b></span>`;
    $('bindModeHint').textContent = mode === 'custom' ? t('bind_hint_custom')
      : (autoGame.size ? t('bind_hint_auto') : t('bind_hint_none'));
    $('bindHint').textContent = mode === 'custom' ? t('bind_hint_custom')
      : (autoGame.size ? t('bind_hint_auto') : t('bind_hint_none'));
    renderKeyRows();
    ['core0', 'invert', 'all', 'clear'].forEach(id => { $(id).disabled = mode !== 'custom'; });
  }

  function editSel(fn) {
    if (mode !== 'custom') { setMode('custom'); if (sel.size === 0) sel = new Set(topo.auto_game_sets || []); }
    fn(sortedSets());
    renderTopo();
  }

  function physCores() {
    if (!topo) return [];
    const m = new Map();
    topo.sets.forEach(s => { m.set(s.core_index, (m.get(s.core_index) || 0) + 1); });
    return [...m.entries()].sort((a, b) => a[0] - b[0]).map(([core, threads]) => ({ core, threads }));
  }

  function renderKeyRows() {
    if (!topo) return;
    const cores = physCores();
    const labels = ['key_first', 'key_second', 'key_third'];
    $('keyrows').innerHTML = labels.map((lk, i) => {
      const cur = keyCores[i];
      const btns = [`<button data-slot="${i}" data-core="-1" class="${cur < 0 ? 'on' : ''}">${t('key_auto')}</button>`]
        .concat(cores.map(c => `<button data-slot="${i}" data-core="${c.core}" class="${cur === c.core ? 'on' : ''}">${t('key_core', { n: c.core })}${c.threads > 1 ? `<small>×${c.threads}</small>` : ''}</button>`));
      return `<div class="keyline"><b>${t(lk)}</b><div class="seg keyseg">${btns.join('')}</div></div>`;
    }).join('');
    $('keyrows').querySelectorAll('button').forEach(b => b.onclick = () => {
      keyCores[Number(b.dataset.slot)] = Number(b.dataset.core);
      renderKeyRows();
    });
  }

  $('mode').querySelectorAll('button').forEach(b => b.onclick = () => setMode(b.dataset.mode));
  $('all').onclick = () => editSel(sets => { sel = new Set(sets.map(s => s.id)); });
  $('clear').onclick = () => editSel(() => { sel = new Set(); });
  $('invert').onclick = () => editSel(sets => { const all = sets.map(s => s.id); sel = new Set(all.filter(id => !sel.has(id))); });
  $('core0').onclick = () => editSel(sets => {
    if (!sets.length) return;
    const minCore = Math.min(...sets.map(s => s.core_index));
    sets.filter(s => s.core_index === minCore).forEach(s => sel.delete(s.id));
  });

  // ---- whitelist page & policy comparison ----
  const esc = s => String(s == null ? '' : s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  const exeFromPath = p => String(p || '').split(/[\\/]/).pop().trim().toLowerCase();
  // Comma/semicolon separated names or paths; append ".exe" when omitted and
  // reject empty basenames such as a bare ".exe".
  const normExeList = v => String(v || '').split(/[,;]+/).map(x => exeFromPath(x))
    .filter(x => x && x !== '.exe')
    .map(x => x.endsWith('.exe') ? x : x + '.exe')
    .filter(x => /^[^\\/:*?"<>|]+\.exe$/.test(x));
  // Remember scanned executable paths so whitelisted games can be launched later
  // (even after CoreTuner restarts and the in-memory scan list is gone).
  function rememberGamePaths(list) {
    if (!Array.isArray(list) || !list.length) return false;
    const gp = { ...(cfg.game_paths || {}) };
    let changed = false;
    for (const g of list) {
      if (g && g.exe && g.path && gp[g.exe] !== g.path) { gp[g.exe] = g.path; changed = true; }
    }
    if (changed) cfg.game_paths = gp;
    return changed;
  }

  // Case-insensitive filter: every whitespace-separated term must appear as typed
  // (substring). Only when nothing matches as typed, fall back to in-order letters
  // (e.g. "hdv" finds "helldivers2.exe") so typing stays forgiving without noise.
  const isSubseq = (term, text) => {
    const chars = [...term]; let i = 0;
    for (const ch of text) { if (ch === chars[i]) i++; if (i >= chars.length) return true; }
    return chars.length === 0;
  };
  const normSearch = s => String(s || '').toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '');
  // 2 = exact (substring / normalized substring), 1 = subsequence match, 0 = none.
  function searchScore(label) {
    if (!wlQuery) return 0;
    const terms = wlQuery.split(/\s+/).filter(Boolean);
    const qNorm = normSearch(wlQuery);
    const label2 = String(label || '').toLowerCase();
    const lNorm = normSearch(label2);
    if ((qNorm && lNorm.includes(qNorm)) || terms.every(term => label2.includes(term))) return 2;
    if (terms.every(term => isSubseq(term, label2)) || (qNorm && isSubseq(qNorm, lNorm))) return 1;
    return 0;
  }
  function filterBySearch(list, labelOf) {
    if (!wlQuery) return { list, similar: 0 };
    const exact = [], similar = [];
    for (const item of list) {
      const score = searchScore(labelOf(item));
      if (score === 2) exact.push(item);
      else if (score === 1) similar.push(item);
    }
    return exact.length ? { list: exact, similar: 0 } : { list: similar, similar: similar.length };
  }

  function wlToast(msg) { toast(msg); }

  async function saveWhitelist() {
    try {
      cfg = await invoke('set_config', { cfg });
      await invoke('apply_now');
      await refreshPolicy();
      renderWhitelistPage();
      return true;
    } catch (e) { fail(e); return false; }
  }

  async function toggleWhitelist(field, exe, add, path) {
    if (!exe) return;
    const prev = JSON.parse(JSON.stringify(cfg));
    const wasRecent = wlRecent.has(exe);
    const list = (cfg[field] || []).slice();
    const i = list.indexOf(exe);
    if (add && i < 0) list.push(exe);
    if (!add && i >= 0) list.splice(i, 1);
    list.sort();
    cfg[field] = list;
    if (field === 'processes') {
      const gp = { ...(cfg.game_paths || {}) };
      const local = localAppFor(exe);
      const usePath = path || (local && local.path) || '';
      if (add && usePath && !gp[exe]) gp[exe] = usePath;
      if (!add) delete gp[exe];
      cfg.game_paths = gp;
      if (add) wlRecent.add(exe); else wlRecent.delete(exe);
    }
    // Optimistically re-render first so the list reacts immediately; the
    // slower apply_now / policy refresh runs afterwards.
    renderWhitelistPage();
    const ok = await saveWhitelist();
    if (!ok) {
      cfg = prev;
      if (wasRecent) wlRecent.add(exe); else wlRecent.delete(exe);
      renderWhitelistPage();
    }
    wlToast(t(add ? 'whitelist_added' : 'whitelist_removed') + ': ' + exe);
  }

  async function addWhitelistValues(field, values) {
    const prev = JSON.parse(JSON.stringify(cfg));
    const list = (cfg[field] || []).slice();
    let changed = false;
    for (const v of values) {
      if (v && list.indexOf(v) < 0) {
        list.push(v); changed = true;
        if (field === 'processes') wlRecent.add(v);
      }
    }
    if (!changed) return false;
    list.sort();
    cfg[field] = list;
    renderWhitelistPage();
    const ok = await saveWhitelist();
    if (!ok) { cfg = prev; renderWhitelistPage(); return false; }
    return true;
  }

  async function manualAdd(field, inputId) {
    const vals = normExeList($(inputId).value);
    if (!vals.length) { wlToast(t('whitelist_invalid')); return; }
    let pathChanged = false;
    if (field === 'processes' && localApps) {
      const gp = { ...(cfg.game_paths || {}) };
      for (const v of vals) {
        if (!gp[v]) { const a = localAppFor(v); if (a && a.path) { gp[v] = a.path; pathChanged = true; } }
      }
      if (pathChanged) cfg.game_paths = gp;
    }
    const changed = await addWhitelistValues(field, vals);
    if (!changed && pathChanged) {
      try { cfg = await invoke('set_config', { cfg }); renderWhitelistPage(); } catch (e) { fail(e); }
    }
    $(inputId).value = '';
    wlToast((changed ? t('whitelist_added') : t('whitelist_exists')) + ': ' + vals.join(', '));
  }

  async function pickAndAdd(field) {
    try {
      const path = await invoke('pick_game_exe');
      if (!path) return;
      const exe = exeFromPath(path);
      if (!exe || !exe.endsWith('.exe')) { fail('Not an .exe file'); return; }
      if (field === 'processes' && path) cfg.game_paths = { ...(cfg.game_paths || {}), [exe]: path };
      const changed = await addWhitelistValues(field, [exe]);
      if (!changed && field === 'processes' && path) {
        try { cfg = await invoke('set_config', { cfg }); renderWhitelistPage(); } catch (e) { fail(e); }
      }
      wlToast((changed ? t('whitelist_added') : t('whitelist_exists')) + ': ' + exe);
    } catch (e) { fail(e); }
  }

  async function launchGame(exe, btn) {
    if (!exe) return;
    if (btn) btn.disabled = true;
    try {
      let path = (cfg.game_paths || {})[exe] || null;
      let launchExe = exe;
      if (!path) {
        const picked = await invoke('pick_game_exe');
        if (!picked) return;
        const pickedExe = exeFromPath(picked);
        if (!pickedExe || !pickedExe.endsWith('.exe')) {
          wlToast(t('launch_wrong_path', { exe }));
          return;
        }
        launchExe = pickedExe;
        if (pickedExe !== exe) {
          const list = (cfg.processes || []).slice();
          if (!list.includes(pickedExe)) list.push(pickedExe);
          list.sort();
          cfg.processes = list;
        }
        path = picked;
        cfg.game_paths = { ...(cfg.game_paths || {}), [pickedExe]: path };
        try { cfg = await invoke('set_config', { cfg }); renderWhitelistPage(); } catch (e) { fail(e); return; }
      }
      await invoke('launch_game', { exe: launchExe, path });
      wlToast(t('launch_ok', { exe: launchExe }));
      setTimeout(() => { refreshPolicy(); }, 1200);
    } catch (e) {
      const msg = String(e || '');
      wlToast(/No path is known/i.test(msg) ? t('launch_no_path') : (t('launch_failed') + (msg ? ': ' + msg : '')));
    } finally {
      if (btn) btn.disabled = false;
    }
  }

  async function runScan() {
    if (wlBusy) return;
    wlBusy = true;
    if ($('scanStatus')) $('scanStatus').textContent = t('scanning');
    try {
      scanned = await invoke('scan_games');
      scannedOnce = true;
      if (rememberGamePaths(scanned)) {
        try { cfg = await invoke('set_config', { cfg }); } catch (_) {}
      }
    } catch (e) { fail(e); scanned = scanned || []; }
    wlBusy = false;
    renderWhitelistPage();
    if (scannedOnce) toast(scanned && scanned.length ? t('games_found', { n: scanned.length }) : t('games_none'));
  }

  async function runBgScan() {
    if (bgBusy) return;
    bgBusy = true;
    try {
      bgScanned = await invoke('scan_background');
      bgScannedOnce = true;
    } catch (e) { fail(e); bgScanned = bgScanned || []; }
    bgBusy = false;
    renderWhitelistPage();
    if (bgScannedOnce) toast(bgScanned && bgScanned.length ? t('bg_found', { n: bgScanned.length }) : t('bg_empty'));
  }

  async function refreshPolicy() {
    try { policyData = await invoke('policy_state'); } catch (_) { return; }
    renderPolicy(policyData);
  }

  function renderPolicy(ps) {
    if (!ps || !$('policyCard')) return;
    policyData = ps;
    const card = $('policyCard');
    let label = t('policy_disabled');
    if (ps.scheduler_enabled) label = ps.on_battery ? t('policy_battery') : (ps.game_running ? t('policy_active', { g: ps.running_games.join(', ') }) : t('policy_enabled_idle'));
    $('policyState').textContent = label;
    card.classList.toggle('live', !!ps.active);
    if (!topo) return;
    const sets = sortedSets();
    const game = new Set(ps.game_sets || []);
    const bg = new Set(ps.bg_sets || []);
    let note = '';
    if (!ps.scheduler_enabled) note = t('policy_hint_disabled');
    else if (ps.has_game_policy) note = (ps.mode === 'custom' ? t('policy_hint_custom') : t('policy_hint_auto')) + (ps.bg_sets && ps.bg_sets.length ? ' · ' + t('policy_bg_note') + ': ' + ps.bg_sets.length : '');
    else note = t('policy_none_bind') + (ps.bg_sets && ps.bg_sets.length ? ' · ' + t('policy_bg_note') + ': ' + ps.bg_sets.length : '');
    const shape = (ps.active ? '1' : '0') + '|' + (ps.game_sets || []).join(',') + '|' + (ps.bg_sets || []).join(',');
    const key = shape + '|' + note;
    if (key === lastPolicyKey) return;
    const animate = shape !== lastPolicyShape;
    lastPolicyKey = key;
    lastPolicyShape = shape;
    $('beforeGrid').innerHTML = sets.map(s => `<span class="csq" title="${esc(t('core_tile_tip', { c: s.core_index, l: s.logical }))}">${s.logical}</span>`).join('');
    $('afterGrid').innerHTML = sets.map(s => {
      const g = game.has(s.id), b = bg.has(s.id);
      const cls = 'csq' + (g ? ' g' : '') + (b ? ' b' : '');
      return `<span class="${cls}" title="${esc(t('core_tile_tip', { c: s.core_index, l: s.logical }))}">${s.logical}</span>`;
    }).join('');
    $('policyNote').textContent = note;
    if (animate) {
      card.classList.remove('activating');
      void card.offsetWidth;
      card.classList.add('activating');
      setTimeout(() => card.classList.remove('activating'), 500);
    }
  }

  function localAppFor(exe) {
    return (localApps || []).find(a => a && a.exe === exe) || null;
  }

  function healGamePaths() {
    if (!localApps || !localApps.length) return false;
    const gp = { ...(cfg.game_paths || {}) };
    const procs = cfg.processes || [];
    let changed = false;
    for (const a of localApps) {
      if (a && a.exe && a.path && procs.includes(a.exe) && !gp[a.exe]) {
        gp[a.exe] = a.path;
        changed = true;
      }
    }
    if (changed) cfg.game_paths = gp;
    return changed;
  }

  async function runLocalScan() {
    if (localAppsLoading || localApps) return;
    localAppsLoading = true;
    try {
      localApps = await invoke('scan_local_apps');
      if (healGamePaths()) {
        try { cfg = await invoke('set_config', { cfg }); } catch (_) {}
      }
    } catch (e) { fail(e); localApps = localApps || []; }
    localAppsLoading = false;
    renderWhitelistPage();
  }

  function renderWhitelistPage() {
    if (!$('wlList')) return;
    const procs = cfg.processes || [], bg = cfg.bg_processes || [];
    // Current whitelists stay fully visible; the search box only filters the
    // candidate lists below, and manually added entries are merged into them.
    $('wlCount').textContent = t('wl_count', { n: procs.length });
    $('bgCount').textContent = t('bg_count', { n: bg.length }) + (bgScanned ? ' · ' + t('bg_found', { n: bgScanned.length }) : '');
    const bwc = $('bindWlCount');
    if (bwc) bwc.textContent = t('wl_count', { n: procs.length }) + ' · ' + t('bg_proc_count', { n: bg.length });
    const scannedList = scanned || [];
    const localList = localApps || [];
    const localByExe = new Map(localList.map(a => [a.exe, a]));
    // Local app names win over scanner names so the whitelist shows e.g.
    // "永劫无间" instead of the raw exe name once the local index arrives.
    const gameByExe = new Map(scannedList.map(g => [g.exe, g]));
    for (const g of localList) gameByExe.set(g.exe, g);
    const wlLabel = n => {
      const g = gameByExe.get(n);
      const local = localByExe.get(n);
      return [n, g && g.name, local && local.pinyin, local && local.initials, (cfg.game_paths || {})[n], g && g.path]
        .filter(Boolean).join(' ');
    };
    // Whitelist entries are never hidden by the search box; matches and
    // session-recent additions float to the top instead.
    const orderedProcs = procs
      .map(n => ({ n, score: wlQuery ? searchScore(wlLabel(n)) : 0, recent: wlRecent.has(n) }))
      .sort((a, b) => {
        if (wlQuery && b.score !== a.score) return b.score - a.score;
        if (a.recent !== b.recent) return a.recent ? -1 : 1;
        return a.n.localeCompare(b.n, undefined, { sensitivity: 'base' });
      });
    $('wlList').innerHTML = orderedProcs.length
      ? orderedProcs.map(({ n, score }) => {
          const g = gameByExe.get(n);
          const title = g && g.name && g.name.toLowerCase() !== n ? g.name : n;
          const sub = g && g.name && g.name.toLowerCase() !== n ? `<small>${esc(n)}</small>` : '';
          const hasPath = !!(cfg.game_paths && cfg.game_paths[n]);
          const tip = esc(t(hasPath ? 'launch_tip' : 'launch_no_path'));
          const cls = score === 2 ? 'wlrow match' : score === 1 ? 'wlrow sim' : 'wlrow';
          return `<div class="${cls}"><span class="wlname" title="${esc(n)}">${esc(title)}${sub}</span><button class="wlrun" data-exe="${esc(n)}" title="${tip}" aria-label="${esc(t('launch_tip'))}">${esc(t('launch'))}</button><button class="wldel" data-exe="${esc(n)}" aria-label="${esc(t('remove'))}">×</button></div>`;
        }).join('')
      : `<span class="hint">${esc(t('wl_empty'))}</span>`;
    $('wlList').querySelectorAll('.wldel').forEach(b => b.onclick = () => toggleWhitelist('processes', b.dataset.exe, false));
    $('wlList').querySelectorAll('.wlrun').forEach(b => b.onclick = () => launchGame(b.dataset.exe, b));
    $('bgList').innerHTML = bg.length
      ? bg.map(n => `<span class="kchip">${esc(n)}<button class="wldel" data-exe="${esc(n)}" aria-label="${esc(t('remove'))}">×</button></span>`).join('')
      : `<span class="hint">${esc(t('bg_empty'))}</span>`;
    $('bgList').querySelectorAll('.wldel').forEach(b => b.onclick = () => toggleWhitelist('bg_processes', b.dataset.exe, false));

    const extraGames = procs.filter(p => !scannedList.some(g => g.exe === p) && !localByExe.has(p))
      .map(p => ({ name: p, exe: p, path: '', source: 'manual', size: 0 }));
    const gameItems = [...extraGames, ...scannedList, ...localList.filter(a => !scannedList.some(g => g.exe === a.exe))];
    const scanS = filterBySearch(gameItems, g => [g.name, g.exe, g.path || '', g.pinyin || '', g.initials || ''].join(' '));
    const bgScannedList = bgScanned || [];
    const extraBg = bg.filter(p => !bgScannedList.some(g => (g.exe || g.name) === p))
      .map(p => ({ name: p, exe: p, path: '', source: 'manual', size: 0 }));
    const bgItems = [...extraBg, ...bgScannedList];
    const bgScanS = filterBySearch(bgItems, g => g.exe || g.name);
    const similar = scanS.similar + bgScanS.similar;
    const si = $('wlSearchInfo');
    if (si) si.textContent = wlQuery && similar ? t('wl_search_similar', { n: similar }) : '';
    const noneText = t('wl_search_none');

    if ($('bgGameList')) {
      if (bgItems.length) {
        $('bgGameList').innerHTML = bgScanS.list.length
          ? bgScanS.list.map(g => {
              const exe = g.exe || g.name;
              const on = bg.indexOf(exe) >= 0;
              const src = t(g.source === 'manual' ? 'source_manual' : 'source_running') || g.source;
              const same = !g.name || g.name.toLowerCase() === exe.toLowerCase();
              const tail = same ? `<span class="sub">${esc(src)}</span>` : `<span class="sub">${esc(exe)} · ${esc(src)}</span>`;
              return `<div class="opt"><span><b class="gname">${esc(same ? exe : g.name)}</b> ${tail}</span><input type="checkbox" data-exe="${esc(exe)}" ${on ? 'checked' : ''}></div>`;
            }).join('')
          : `<div class="fieldhint">${esc(noneText)}</div>`;
        $('bgGameList').querySelectorAll('input[type=checkbox]').forEach(cb => cb.onchange = () => toggleWhitelist('bg_processes', cb.dataset.exe, cb.checked));
      } else {
        $('bgGameList').innerHTML = '';
      }
    }
    $('scanStatus').textContent = (scanned ? t('games_found', { n: scanned.length }) : '') + (localApps ? (scanned ? ' · ' : '') + t('local_found', { n: localApps.length }) : '');
    if (gameItems.length) {
      $('gameList').innerHTML = scanS.list.length
        ? scanS.list.map(g => {
            const on = procs.indexOf(g.exe) >= 0;
            const src = t('source_' + g.source) || g.source;
            const lpath = g.source === 'local' && g.path ? `<span class="sub lpath" title="${esc(g.path)}">${esc(g.path)}</span>` : '';
            return `<div class="opt"><span><b class="gname">${esc(g.name)}</b> <span class="sub">${esc(g.exe)} · ${esc(src)}</span>${lpath}</span><input type="checkbox" data-exe="${esc(g.exe)}" data-path="${esc(g.path || '')}" ${on ? 'checked' : ''}></div>`;
          }).join('')
        : `<div class="fieldhint">${esc(noneText)}</div>`;
      $('gameList').querySelectorAll('input[type=checkbox]').forEach(cb => cb.onchange = () => toggleWhitelist('processes', cb.dataset.exe, cb.checked, cb.dataset.path));
    } else {
      $('gameList').innerHTML = scanned ? `<div class="fieldhint">${esc(t('games_none'))}</div>` : '';
    }
  }

  // language + theme: static texts via i18n.js, dynamic ones re-rendered here
  function relabel() {
    applyPrefs(cfg);
    $('lang').innerHTML = `<option value="auto">${t('t_auto')}</option>` + Object.entries(LANGS).map(([k, n]) => `<option value="${k}">${n}</option>`).join('');
    $('lang').value = cfg.lang;
    document.querySelectorAll('#theme button').forEach(b => { b.textContent = t('t_' + b.dataset.v); b.classList.toggle('on', b.dataset.v === cfg.theme); });
    $('recFps').checked = !!cfg.record_fps;
    $('recSched').checked = !!cfg.record_sched;
    if (st) renderStatus(st);
    if (lastCs) paint(lastCs);
    renderTopo();
    renderWhitelistPage();
    lastPolicyKey = '';
    renderPolicy(policyData);
    drawRecordCharts();
  }

  async function saveCfg() {
    try {
      cfg = await invoke('set_config', { cfg: { ...cfg,
        guard: $('guard').checked, background: $('bg').checked,
        scheduler_enabled: $('sched').checked,
        avoid_core0: $('avoid0').checked,
        custom_sets: mode === 'custom' ? [...sel] : [],
        key_cores: keyCores,
        lang: $('lang').value } });
      relabel();
      renderWhitelistPage();
      toast(t('toast_saved'));
    } catch (e) { fail(e); }
  }

  $('sw').onclick = () => call('set_unpark', { on: !st.unparked }).then(r => {
    if (r) toast(r.unparked ? t('toast_unpark_on') : t('toast_parked'));
  });
  $('bindSummary').onclick = () => showPage('bind');
  $('bindSummary').onkeydown = e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); showPage('bind'); } };
  $('guard').onchange = saveCfg;
  $('bg').onchange = saveCfg;
  $('sched').onchange = saveCfg;
  $('avoid0').onchange = saveCfg;
  $('lang').onchange = saveCfg;
  $('refresh').onclick = async () => { await tick(); await call('status'); await loadTopo(); toast(t('toast_refresh')); };

  $('gotoWhitelist').onclick = () => showPage('whitelist');
  $('wlSearch').oninput = e => {
    clearTimeout(wlSearchTimer);
    const v = e.target.value || '';
    wlSearchTimer = setTimeout(() => { wlQuery = v.trim().toLowerCase(); renderWhitelistPage(); }, 100);
  };
  $('scanGames').onclick = () => runScan();
  $('scanBg').onclick = () => runBgScan();
  $('pickGameExe').onclick = () => pickAndAdd('processes');
  $('pickBgExe').onclick = () => pickAndAdd('bg_processes');
  $('addAllGames').onclick = async () => {
    if (!scanned || !scanned.length) { wlToast(t('games_none')); return; }
    const changed = await addWhitelistValues('processes', scanned.map(g => g.exe));
    if (changed) wlToast(t('whitelist_saved'));
  };
  $('removeAllGames').onclick = async () => {
    if (!(cfg.processes || []).length) return;
    cfg.processes = [];
    await saveWhitelist();
    wlToast(t('whitelist_removed'));
  };
  $('addGameManual').onclick = () => manualAdd('processes', 'gameInput');
  $('addBgManual').onclick = () => manualAdd('bg_processes', 'bgInput');
  $('gameInput').onkeydown = e => { if (e.key === 'Enter') manualAdd('processes', 'gameInput'); };
  $('bgInput').onkeydown = e => { if (e.key === 'Enter') manualAdd('bg_processes', 'bgInput'); };

  $('resched').onclick = async () => {
    try {
      await invoke('restore_scheduling');
      cfg.custom_sets = [];
      cfg.key_cores = [-1, -1, -1];
      sel = new Set();
      keyCores = [-1, -1, -1];
      mode = 'auto';
      await saveCfg();
      await loadTopo();
      $('applyMsg').textContent = t('restored');
      setTimeout(() => { $('applyMsg').textContent = ''; }, 2500);
      toast(t('restored'));
    } catch (e) { fail(e); }
  };
  $('saveApply').onclick = async () => {
    if (!topo) return;
    if (mode === 'custom' && sel.size === 0) { fail(t('need_core')); return; }
    await saveCfg();
    try {
      await invoke('apply_now');
      await loadTopo();
      $('applyMsg').textContent = t('applied');
      setTimeout(() => { $('applyMsg').textContent = ''; }, 2500);
      toast(t('applied'));
    } catch (e) { fail(e); }
  };
  document.querySelectorAll('#theme button').forEach(b => b.onclick = () => { cfg.theme = b.dataset.v; saveCfg(); });
  $('auto').onchange = () => invoke('set_autostart', { on: $('auto').checked })
    .then(() => toast($('auto').checked ? t('toast_autostart_on') : t('toast_autostart_off')))
    .catch(e => { fail(e); $('auto').checked = !$('auto').checked; });

  $('gear').onclick = () => showPage('settings');
  $('recFps').onchange = e => setRecordFlag('record_fps', e.target.checked);
  $('recSched').onchange = e => setRecordFlag('record_sched', e.target.checked);
  window.addEventListener('resize', () => { if (page === 'dashboard') drawRecordCharts(); });
  $('min').onclick = () => win.minimize();
  $('max').onclick = () => { win.toggleMaximize().catch(e => fail(e)); };
  $('close').onclick = () => win.close();

  window.__TAURI__.event.listen('status', e => renderStatus(e.payload)); // from the tray menu / guard
  relabel();
  invoke('get_config').then(c => {
    cfg = c;
    $('guard').checked = c.guard; $('bg').checked = c.background;
    $('sched').checked = !!c.scheduler_enabled;
    $('avoid0').checked = !!c.avoid_core0;
    $('recFps').checked = !!c.record_fps;
    $('recSched').checked = !!c.record_sched;
    if (Array.isArray(c.key_cores) && c.key_cores.length === 3) keyCores = c.key_cores.map(Number);
    relabel();
    renderWhitelistPage();
    loadTopo();
    refreshPolicy();
  });
  invoke('get_autostart').then(v => $('auto').checked = v);
  call('status');
  { const sc = document.querySelector('.content'); if (sc) sc.scrollTop = 0; }
  // slower when the window is not focused: nobody is reading it that closely
  (function loop() { tick().finally(() => setTimeout(loop, document.hasFocus() ? 1000 : 3000)); })();
