try {
  var p = JSON.parse(localStorage.getItem('xrss.preferences') || '{}')
  var m = p.theme_mode || 'system'
  var d = m === 'dark' || (m !== 'light' && matchMedia('(prefers-color-scheme:dark)').matches)
  var cached = JSON.parse(localStorage.getItem('xrss.theme_color_cache') || '{}')
  if (d) {
    document.documentElement.dataset.theme = 'dark'
    if (p.amoled_dark) {
      document.documentElement.dataset.amoled = 'true'
    }
  }
  var mt = document.querySelector('meta[name="theme-color"]')
  if (mt) {
    var color = d ? (p.amoled_dark ? '#000000' : cached.dark) : cached.light
    if (typeof color === 'string' && /^#[0-9a-f]{6}$/i.test(color)) {
      mt.content = color
    } else if (d) {
      mt.content = p.amoled_dark ? '#000000' : '#1d2023'
    }
  }
  if (p.app_icon && /^(cobalt|porcelain|obsidian|amber)$/.test(p.app_icon)) {
    var fl = document.querySelector('link[rel="icon"]')
    if (fl) fl.setAttribute('href', '/icons/' + p.app_icon + '.svg')
  }
} catch (e) {
  // ignore storage errors
}
