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
const SKIP_AUTOLINK_TAGS = new Set(['A', 'CODE', 'PRE', 'SCRIPT', 'STYLE', 'KBD', 'SAMP', 'TEXTAREA'])
const BARE_URL_RE = /https?:\/\/[^\s<>"'`\u3000\uFF0C\u3002\uFF1B\uFF1A\uFF01\uFF1F\u3001\u3010\u3011\u300A\u300B\uFF08\uFF09\u201C\u201D\u2018\u2019]+/g

function trimUrlTrailingPunctuation(raw: string): { url: string; trailing: string } {
  let url = raw
  let trailing = ''
  while (url.length > 0) {
    const last = url[url.length - 1]!
    if (/[.,;:!?]/.test(last)) {
      trailing = last + trailing
      url = url.slice(0, -1)
      continue
    }
    if (last === ')' && (url.match(/\(/g)?.length ?? 0) < (url.match(/\)/g)?.length ?? 0)) {
      trailing = last + trailing
      url = url.slice(0, -1)
      continue
    }
    if (last === ']' && (url.match(/\[/g)?.length ?? 0) < (url.match(/\]/g)?.length ?? 0)) {
      trailing = last + trailing
      url = url.slice(0, -1)
      continue
    }
    break
  }
  return { url, trailing }
}

function looksLikeRawUrlText(text: string): boolean {
  const clean = text.trim()
  return /^https?:\/\/\S+$/i.test(clean)
}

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
 * - Converts bare http(s) URLs in text nodes into clickable styled links and classifies existing
 *   links (raw URL chip vs rich link text vs media-only link).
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
    const wrap = doc.createElement('div')
    wrap.className = 'xrss-table-wrap'
    table.parentNode?.insertBefore(wrap, table)
    wrap.appendChild(table)
  }

  // Classify & harden existing <a> elements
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
    } else if (!hasMedia && looksLikeRawUrlText(text)) {
      a.classList.add('xrss-link-url')
    }
  }

  // Auto-link bare http(s) URLs in plain text nodes
  const linkifyWalk = (node: Node): void => {
    if (node.nodeType === Node.ELEMENT_NODE) {
      const el = node as Element
      if (SKIP_AUTOLINK_TAGS.has(el.tagName)) return
      const children = Array.from(el.childNodes)
      for (const child of children) {
        linkifyWalk(child)
      }
      return
    }
    if (node.nodeType === Node.TEXT_NODE && node.nodeValue && node.parentNode) {
      const text = node.nodeValue
      if (!text.includes('http://') && !text.includes('https://')) return
      BARE_URL_RE.lastIndex = 0
      let match: RegExpExecArray | null
      let lastIdx = 0
      let matched = false
      const frag = doc.createDocumentFragment()
      while ((match = BARE_URL_RE.exec(text)) !== null) {
        const { url, trailing } = trimUrlTrailingPunctuation(match[0])
        if (!url) continue
        matched = true
        if (match.index > lastIdx) {
          frag.appendChild(doc.createTextNode(text.slice(lastIdx, match.index)))
        }
        const a = doc.createElement('a')
        a.href = url
        a.target = '_blank'
        a.rel = 'noopener noreferrer'
        a.className = 'xrss-link-url'
        a.textContent = url
        frag.appendChild(a)
        if (trailing) {
          frag.appendChild(doc.createTextNode(trailing))
        }
        lastIdx = match.index + match[0].length
      }
      if (!matched) return
      if (lastIdx < text.length) {
        frag.appendChild(doc.createTextNode(text.slice(lastIdx)))
      }
      node.parentNode.replaceChild(frag, node)
    }
  }
  linkifyWalk(doc.body)

  if (options.bionicReading) {
    const walk = (node: Node): void => {
      if (node.nodeType === Node.ELEMENT_NODE) {
        const el = node as Element
        if (SKIP_BIONIC_TAGS.has(el.tagName) || el.classList.contains('xrss-link-url')) return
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
