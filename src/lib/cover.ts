import { ref, watch, type Ref } from 'vue'
import { api } from './api'
import type { CoverData } from '../types'

const cache = new Map<string, CoverData | null>()
const pending = new Map<string, Promise<CoverData | null>>()

/** Bumped after tag edits so mounted cover views reload the file. */
export const coverVersion = ref(0)

function loadCover(path: string): Promise<CoverData | null> {
  if (cache.has(path)) return Promise.resolve(cache.get(path) ?? null)
  const existing = pending.get(path)
  if (existing) return existing

  const request = api
    .cover(path)
    .then((cover) => {
      cache.set(path, cover)
      return cover
    })
    .catch(() => {
      cache.set(path, null)
      return null
    })
    .finally(() => {
      pending.delete(path)
    })

  pending.set(path, request)
  return request
}

/** Load cover art for the media session without mounting a component. */
export function getCover(path: string): Promise<CoverData | null> {
  return loadCover(path)
}

/** Drop cached art for one file (or everything) after the tags changed. */
export function invalidateCover(path?: string) {
  if (path) {
    cache.delete(path)
    pending.delete(path)
  } else {
    cache.clear()
    pending.clear()
  }
  coverVersion.value += 1
}

/** Reactive cover art for the given track path, cached per session. */
export function useCover(path: Ref<string | null | undefined>) {
  const cover = ref<CoverData | null>(null)
  let token = 0

  watch(
    [path, coverVersion],
    async ([value]) => {
      const current = ++token
      if (!value) {
        cover.value = null
        return
      }
      if (!cache.has(value)) pending.delete(value)
      const result = await loadCover(value)
      if (current === token) cover.value = result
    },
    { immediate: true },
  )

  return cover
}
