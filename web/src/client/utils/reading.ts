/**
 * Extracts the first usable image URL from an HTML string for ReadYou-style thumbnail cards.
 */
export function extractFirstImage(html: string): string | null {
  const match = html.match(/<img\b[^>]*\ssrc\s*=\s*["']([^"']+)["']/i)
  if (!match || !match[1]) return null
  const url = match[1].trim()
  if (
    url.startsWith('https://') ||
    url.startsWith('http://') ||
    url.startsWith('/_app/') ||
    url.startsWith('/api/')
  ) {
    return url
  }
  return null
}

/**
 * Strips HTML tags into clean plain text (used for card excerpts and Web Speech TTS).
 */
export function htmlToPlainText(html: string): string {
  if (!html) return ''
  if (typeof DOMParser !== 'undefined') {
    const doc = new DOMParser().parseFromString(html, 'text/html')
    return (doc.body.textContent ?? '').replace(/\s+/g, ' ').trim()
  }
  return html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim()
}

const SKIP_BIONIC_TAGS = new Set(['CODE', 'PRE', 'SCRIPT', 'STYLE', 'B', 'STRONG', 'KBD', 'SAMP'])

/**
 * Applies ReadYou / Jiffy-Reader-inspired Bionic Reading emphasis to HTML text nodes:
 * bolds the fixation prefix of Latin words while keeping markup structure intact.
 */
export function applyBionicReading(html: string): string {
  if (!html || typeof DOMParser === 'undefined') return html
  const doc = new DOMParser().parseFromString(html, 'text/html')

  const walk = (node: Node): void => {
    if (node.nodeType === Node.ELEMENT_NODE) {
      const el = node as Element
      if (SKIP_BIONIC_TAGS.has(el.tagName)) return
      const children = Array.from(el.childNodes)
      for (const child of children) {
        walk(child)
      }
      return
    }
    if (node.nodeType === Node.TEXT_NODE && node.nodeValue && node.parentNode) {
      const text = node.nodeValue
      if (!/[A-Za-zÀ-ÖØ-öø-ÿ]{2,}/.test(text)) return
      const frag = doc.createDocumentFragment()
      const parts = text.split(/([A-Za-zÀ-ÖØ-öø-ÿ]+)/)
      for (const part of parts) {
        if (!part) continue
        if (/^[A-Za-zÀ-ÖØ-öø-ÿ]{2,}$/.test(part)) {
          const splitAt = part.length <= 3 ? 1 : Math.ceil(part.length * 0.45)
          const b = doc.createElement('b')
          b.className = 'font-semibold text-on-surface'
          b.textContent = part.slice(0, splitAt)
          frag.appendChild(b)
          frag.appendChild(doc.createTextNode(part.slice(splitAt)))
        } else {
          frag.appendChild(doc.createTextNode(part))
        }
      }
      node.parentNode.replaceChild(frag, node)
    }
  }

  walk(doc.body)
  return doc.body.innerHTML
}

/**
 * Prepares sanitized article HTML for reading:
 * - Wraps top-level <table> elements in an isolated horizontal-scroll container so wide tables
 *   never cause whole-page horizontal overflow while remaining cleanly readable.
 * - Hardens existing <a href> links (new-tab + noopener) and tags media-only links so only
 *   actual link text receives underline styling (never auto-linking plain text).
 * - Optionally applies Bionic Reading emphasis in the same DOM pass.
 */
export function enhanceArticleHtml(
  html: string,
  options: { bionicReading?: boolean } = {},
): string {
  if (!html || typeof DOMParser === 'undefined') return html
  const doc = new DOMParser().parseFromString(html, 'text/html')

  const tables = Array.from(doc.body.querySelectorAll('table'))
  for (const table of tables) {
    // Only wrap outermost tables (skip nested layout tables inside another table).
    if (table.parentElement?.closest('table, .xrss-table-wrap')) continue
    // Strip fixed pixel width attributes that prevent responsive table sizing.
    table.removeAttribute('width')

    // Classify simple columns by max content length so short columns (dates/tags) stay single-line
    // and medium/long columns keep readable min-widths instead of getting crushed into vertical strips.
    const rows = Array.from(table.querySelectorAll('tr'))
    const colMaxLen: number[] = []
    for (const row of rows) {
      let colIdx = 0
      for (const cell of Array.from(row.children)) {
        if (cell.tagName !== 'TD' && cell.tagName !== 'TH') continue
        const span = Math.max(1, Number.parseInt(cell.getAttribute('colspan') || '1', 10) || 1)
        if (span === 1) {
          const textLen = (cell.textContent || '').replace(/\s+/g, ' ').trim().length
          colMaxLen[colIdx] = Math.max(colMaxLen[colIdx] ?? 0, textLen)
        }
        colIdx += span
      }
    }
    for (const row of rows) {
      let colIdx = 0
      for (const cell of Array.from(row.children)) {
        if (cell.tagName !== 'TD' && cell.tagName !== 'TH') continue
        const span = Math.max(1, Number.parseInt(cell.getAttribute('colspan') || '1', 10) || 1)
        if (span === 1) {
          const maxLen = colMaxLen[colIdx] ?? 0
          if (maxLen > 0 && maxLen <= 12) {
            cell.classList.add('xrss-col-compact')
          } else if (maxLen <= 28) {
            cell.classList.add('xrss-col-medium')
          } else {
            cell.classList.add('xrss-col-wide')
          }
        }
        colIdx += span
      }
    }

    const wrap = doc.createElement('div')
    wrap.className = 'xrss-table-wrap'
    table.parentNode?.insertBefore(wrap, table)
    wrap.appendChild(table)
  }

  // Harden existing <a> elements without altering plain text
  const anchors = Array.from(doc.body.querySelectorAll('a[href]'))
  for (const a of anchors) {
    const href = (a.getAttribute('href') || '').trim()
    if (/^https?:\/\//i.test(href)) {
      a.setAttribute('target', '_blank')
      a.setAttribute('rel', 'noopener noreferrer')
    }
    const text = (a.textContent || '').trim()
    const hasMedia = Boolean(a.querySelector('img, video, svg, picture'))
    if (hasMedia && !text) {
      a.classList.add('xrss-link-media')
    }
  }

  if (options.bionicReading) {
    const walk = (node: Node): void => {
      if (node.nodeType === Node.ELEMENT_NODE) {
        const el = node as Element
        if (SKIP_BIONIC_TAGS.has(el.tagName)) return
        const children = Array.from(el.childNodes)
        for (const child of children) {
          walk(child)
        }
        return
      }
      if (node.nodeType === Node.TEXT_NODE && node.nodeValue && node.parentNode) {
        const text = node.nodeValue
        if (!/[A-Za-zÀ-ÖØ-öø-ÿ]{2,}/.test(text)) return
        const frag = doc.createDocumentFragment()
        const parts = text.split(/([A-Za-zÀ-ÖØ-öø-ÿ]+)/)
        for (const part of parts) {
          if (!part) continue
          if (/^[A-Za-zÀ-ÖØ-öø-ÿ]{2,}$/.test(part)) {
            const splitAt = part.length <= 3 ? 1 : Math.ceil(part.length * 0.45)
            const b = doc.createElement('b')
            b.className = 'font-semibold text-on-surface'
            b.textContent = part.slice(0, splitAt)
            frag.appendChild(b)
            frag.appendChild(doc.createTextNode(part.slice(splitAt)))
          } else {
            frag.appendChild(doc.createTextNode(part))
          }
        }
        node.parentNode.replaceChild(frag, node)
      }
    }
    walk(doc.body)
  }

  return doc.body.innerHTML
}
