try {
  var p = JSON.parse(localStorage.getItem('xrss.preferences') || '{}')
  var m = p.theme_mode || 'system'
  var d = m === 'dark' || (m !== 'light' && matchMedia('(prefers-color-scheme:dark)').matches)
  var root = document.documentElement
  if (d) {
    root.classList.add('dark')
    root.dataset.theme = 'dark'
    root.style.colorScheme = 'dark'
  } else {
    root.classList.remove('dark')
    root.dataset.theme = 'light'
    root.style.colorScheme = 'light'
  }
  var accentMap = {
    neutral: 'neutral',
    blue: 'blue',
    green: 'green',
    violet: 'violet',
    orange: 'orange',
    rose: 'rose',
    amber: 'amber',
    '#0b57d0': 'blue',
    '#006a6a': 'green',
    '#1b6d3f': 'green',
    '#6750a4': 'violet',
    '#a83c26': 'orange',
    '#8f5400': 'amber',
    '#9c3663': 'rose',
  }
  var rawAccent = typeof p.theme_seed === 'string' ? p.theme_seed.trim().toLowerCase() : 'neutral'
  root.dataset.accent = accentMap[rawAccent] || 'neutral'
  var mt = document.querySelector('meta[name="theme-color"]')
  if (mt) {
    mt.content = d ? '#09090b' : '#ffffff'
  }
  if (p.app_icon && /^(cobalt|porcelain|obsidian|amber)$/.test(p.app_icon)) {
    var fl = document.querySelector('link[rel="icon"]')
    if (fl) fl.setAttribute('href', '/icons/' + p.app_icon + '.svg')
  }
} catch (e) {
  // ignore storage errors
}
