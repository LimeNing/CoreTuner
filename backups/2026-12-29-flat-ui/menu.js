  const { invoke } = window.__TAURI__.core;
  const $ = id => document.getElementById(id);
  // the popup is reused while warm, so re-read language, theme and state on every show
  const load = () => Promise.all([invoke('get_config'), invoke('status')]).then(([c, s]) => {
    applyPrefs(c);
    $('tg').classList.toggle('on', s.unparked);
    $('st').textContent = t(s.unparked ? 'm_on' : 'm_off');
    $('st').classList.toggle('on', s.unparked);
  });
  load();
  window.__TAURI__.event.listen('refresh', load);
  $('open').onclick = () => invoke('open_main');
  $('toggle').onclick = () => invoke('tray_toggle');
  $('quit').onclick = () => invoke('quit_app');