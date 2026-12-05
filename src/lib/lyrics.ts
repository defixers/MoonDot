/** Minimal but tolerant LRC parser used by the lyrics panel. */

export interface LyricLine {
  time: number
  text: string
}

export interface ParsedLyrics {
  lines: LyricLine[]
  /** True when the source has no timestamps at all. */
  plain: boolean
}

const TIME_TAG = /\[(\d{1,3}):(\d{1,2})(?:[.:](\d{1,3}))?\]/g
const META_TAG = /^\[(ti|ar|al|by|offset|re|ve|length):(.*)\]$/i

function parseTime(minutes: string, seconds: string, fraction?: string): number {
  let value = Number(minutes) * 60 + Number(seconds)
  if (fraction) {
    value += Number(fraction) / Math.pow(10, fraction.length)
  }
  return value
}

export function parseLyrics(raw: string): ParsedLyrics | null {
  if (!raw || !raw.trim()) return null

  const text = raw.replace(/\r\n?/g, '\n').replace(/\uFEFF/g, '')
  const lines: LyricLine[] = []
  const plainLines: string[] = []
  let offset = 0

  for (const original of text.split('\n')) {
    const meta = original.trim().match(META_TAG)
    if (meta) {
      if (meta[1].toLowerCase() === 'offset') {
        const parsed = Number(meta[2].trim())
        if (Number.isFinite(parsed)) offset = parsed / 1000
      }
      continue
    }

    const matches = [...original.matchAll(TIME_TAG)]
    const content = original
      .replace(TIME_TAG, '')
      .replace(/<\d{1,3}:\d{1,2}(?:[.:]\d{1,3})?>/g, '')
      .trim()

    if (matches.length > 0) {
      if (!content) continue
      for (const match of matches) {
        const seconds = parseTime(match[1], match[2], match[3])
        lines.push({ time: Math.max(0, seconds - offset), text: content })
      }
    } else if (content) {
      plainLines.push(content)
    }
  }

  if (lines.length > 0) {
    lines.sort((a, b) => a.time - b.time)
    return { lines, plain: false }
  }

  if (plainLines.length > 0) {
    return {
      lines: plainLines.map((line) => ({ time: 0, text: line })),
      plain: true,
    }
  }

  return null
}

/** Index of the line that should be active at `position`, or -1. */
export function activeLyricIndex(lines: LyricLine[], position: number): number {
  if (lines.length === 0 || lines[0].time > position) return -1
  let low = 0
  let high = lines.length - 1
  let result = 0
  while (low <= high) {
    const mid = Math.floor((low + high) / 2)
    if (lines[mid].time <= position) {
      result = mid
      low = mid + 1
    } else {
      high = mid - 1
    }
  }
  return result
}
