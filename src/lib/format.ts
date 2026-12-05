/** Small display helpers shared by the player UI. */

export function formatTime(seconds: number | null | undefined): string {
  if (seconds == null || !Number.isFinite(seconds) || seconds < 0) return '--:--'
  const total = Math.floor(seconds)
  const hours = Math.floor(total / 3600)
  const minutes = Math.floor((total % 3600) / 60)
  const secs = total % 60
  if (hours > 0) {
    return `${hours}:${String(minutes).padStart(2, '0')}:${String(secs).padStart(2, '0')}`
  }
  return `${minutes}:${String(secs).padStart(2, '0')}`
}

export function formatCount(count: number): string {
  if (count >= 10000) return `${(count / 10000).toFixed(1)} 万`
  return String(count)
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '—'
  const units = ['B', 'KB', 'MB', 'GB']
  let value = bytes
  let unit = 0
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024
    unit += 1
  }
  return `${value.toFixed(unit === 0 ? 0 : 1)} ${units[unit]}`
}

export function qualityLabel(track: {
  format: string
  lossless: boolean
  bitDepth?: number | null
  sampleRate?: number | null
}): string {
  if (track.lossless) {
    if (track.bitDepth && track.sampleRate) {
      return `${track.bitDepth}bit · ${(track.sampleRate / 1000).toFixed(1)}kHz`
    }
    return track.format
  }
  return track.format
}

export function folderLabel(path: string): string {
  const parts = path.split(/[\\/]/).filter(Boolean)
  return parts[parts.length - 1] ?? path
}

export function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value))
}
