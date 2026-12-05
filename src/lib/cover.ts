import { ref, watch, type Ref } from 'vue'
import { api } from './api'
import type { CoverData } from '../types'

const cache = new Map<string, CoverData | null>()
const pending = new Map<string, Promise<CoverData | null>>()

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

/** Reactive cover art for the given track path, cached per session. */
export function useCover(path: Ref<string | null | undefined>) {
  const cover = ref<CoverData | null>(null)
  let token = 0

  watch(
    path,
    async (value) => {
      const current = ++token
      if (!value) {
        cover.value = null
        return
      }
      const result = await loadCover(value)
      if (current === token) cover.value = result
    },
    { immediate: true },
  )

  return cover
}
