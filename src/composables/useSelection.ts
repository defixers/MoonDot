import { computed, ref } from 'vue'

/**
 * Multi-select state for track lists.
 *
 * The caller supplies the current row order so Shift ranges always follow what
 * the user actually sees (filtered + sorted), never the raw library order.
 * Every mutation replaces the `Set` so Vue can track it shallowly.
 */
export function useSelection(rows: () => string[]) {
  const selected = ref<Set<string>>(new Set())
  /** Last clicked row; Shift extends from here until the selection is cleared. */
  const anchor = ref<string | null>(null)

  const count = computed(() => selected.value.size)
  const ids = computed(() => [...selected.value])

  function has(id: string): boolean {
    return selected.value.has(id)
  }

  function clear() {
    selected.value = new Set()
    anchor.value = null
  }

  function toggle(id: string) {
    const next = new Set(selected.value)
    if (next.has(id)) next.delete(id)
    else next.add(id)
    selected.value = next
    anchor.value = id
  }

  function selectRange(id: string) {
    const order = rows()
    const to = order.indexOf(id)
    if (to < 0) return
    const from = anchor.value === null ? -1 : order.indexOf(anchor.value)
    if (from < 0) {
      toggle(id)
      return
    }
    const [start, end] = from <= to ? [from, to] : [to, from]
    const next = new Set(selected.value)
    for (let index = start; index <= end; index += 1) next.add(order[index])
    selected.value = next
  }

  function selectAll() {
    selected.value = new Set(rows())
    anchor.value = null
  }

  return { selected, count, ids, has, clear, toggle, selectRange, selectAll }
}
