<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import {
  CheckCircle2,
  ClipboardCopy,
  ImagePlus,
  LoaderCircle,
  Lock,
  Music2,
  TriangleAlert,
  XCircle,
} from 'lucide-vue-next'
import BaseModal from './BaseModal.vue'
import { api } from '../lib/api'
import { invalidateCover } from '../lib/cover'
import { useLibraryStore } from '../stores/library'
import { usePlayerStore } from '../stores/player'
import { useUiStore } from '../stores/ui'
import type {
  BatchTagPatch,
  BatchTagProgress,
  BatchTagResult,
  Track,
} from '../types'

const props = defineProps<{
  tracks: Track[]
}>()

const emit = defineEmits<{
  close: []
}>()

const ui = useUiStore()
const library = useLibraryStore()
const player = usePlayerStore()

type Phase = 'preflight' | 'form' | 'progress' | 'result'

const phase = ref<Phase>('preflight')
const error = ref('')
const preflightDone = ref(0)
const preflight = reactive({ editable: 0, readOnly: 0, cue: 0 })

const form = reactive({
  album: { on: false, value: '' },
  albumArtist: { on: false, value: '' },
  genre: { on: false, value: '' },
  year: { on: false, value: '' },
  discNo: { on: false, value: '' },
  discTotal: { on: false, value: '' },
  comment: { on: false, value: '' },
  renumberTracks: false,
})

const coverAction = ref<'keep' | 'clear' | 'set'>('keep')
const pendingCoverPath = ref<string | null>(null)
const pendingCoverUrl = ref<string | null>(null)

const progress = ref<BatchTagProgress | null>(null)
const cancelling = ref(false)
const result = ref<BatchTagResult | null>(null)

const total = computed(() => props.tracks.length)
const hasChanges = computed(
  () =>
    form.album.on ||
    form.albumArtist.on ||
    form.genre.on ||
    form.year.on ||
    form.discNo.on ||
    form.discTotal.on ||
    form.comment.on ||
    coverAction.value !== 'keep' ||
    form.renumberTracks,
)
const canStart = computed(() => hasChanges.value && preflight.editable > 0)
const progressPercent = computed(() => {
  const value = progress.value
  if (!value || value.total <= 0) return 0
  return Math.round((value.done / value.total) * 100)
})
const issueCount = computed(
  () => (result.value?.skipped.length ?? 0) + (result.value?.failed.length ?? 0),
)

let unlisten: UnlistenFn | null = null

function messageOf(cause: unknown): string {
  if (cause instanceof Error) return cause.message
  return String(cause)
}

function fileName(path: string): string {
  const parts = path.split(/[\\/]/)
  return parts[parts.length - 1] || path
}

function numberValue(value: string): number {
  const parsed = Number.parseInt(value.trim(), 10)
  return Number.isFinite(parsed) && parsed > 0 ? parsed : 0
}

async function preflightTracks() {
  phase.value = 'preflight'
  preflightDone.value = 0
  preflight.editable = 0
  preflight.readOnly = 0
  preflight.cue = props.tracks.filter((track) => track.cue).length
  const writable = props.tracks.filter((track) => !track.cue)
  const chunkSize = 8
  for (let index = 0; index < writable.length; index += chunkSize) {
    const chunk = writable.slice(index, index + chunkSize)
    await Promise.all(
      chunk.map(async (track) => {
        try {
          const tags = await api.tags.read(track.path)
          if (tags.canWrite) preflight.editable += 1
          else preflight.readOnly += 1
        } catch {
          preflight.readOnly += 1
        }
      }),
    )
    preflightDone.value = Math.min(index + chunkSize, writable.length)
  }
  phase.value = 'form'
}

function buildPatch(): BatchTagPatch {
  const patch: BatchTagPatch = {}
  if (form.album.on) patch.album = form.album.value.trim()
  if (form.albumArtist.on) patch.albumArtist = form.albumArtist.value.trim()
  if (form.genre.on) patch.genre = form.genre.value.trim()
  if (form.year.on) patch.year = numberValue(form.year.value)
  if (form.discNo.on) patch.discNo = numberValue(form.discNo.value)
  if (form.discTotal.on) patch.discTotal = numberValue(form.discTotal.value)
  if (form.comment.on) patch.comment = form.comment.value.trim()
  if (form.renumberTracks) patch.renumberTracks = true
  if (coverAction.value === 'clear') patch.cover = { action: 'clear' }
  else if (coverAction.value === 'set' && pendingCoverPath.value) {
    patch.cover = { action: 'set', path: pendingCoverPath.value }
  }
  return patch
}

async function chooseCover() {
  let picked: string | null = null
  try {
    const pickedResult = await open({
      multiple: false,
      directory: false,
      title: '选择封面图片',
      filters: [
        {
          name: '图片',
          extensions: ['jpg', 'jpeg', 'png', 'webp', 'gif', 'bmp'],
        },
      ],
    })
    picked = typeof pickedResult === 'string' ? pickedResult : null
  } catch (cause) {
    ui.toast(messageOf(cause), 'error')
    return
  }
  if (!picked) return
  try {
    pendingCoverUrl.value = await api.tags.previewCover(picked)
    pendingCoverPath.value = picked
    coverAction.value = 'set'
  } catch (cause) {
    ui.toast(messageOf(cause), 'error', 4000)
  }
}

function removeCover() {
  coverAction.value = 'clear'
  pendingCoverPath.value = null
  pendingCoverUrl.value = null
}

function keepCover() {
  coverAction.value = 'keep'
  pendingCoverPath.value = null
  pendingCoverUrl.value = null
}

async function start() {
  if (!canStart.value || phase.value === 'progress') return
  const patch = buildPatch()
  phase.value = 'progress'
  error.value = ''
  cancelling.value = false
  progress.value = { done: 0, total: props.tracks.length, current: '' }
  try {
    unlisten = await listen<BatchTagProgress>('tags:batch-progress', (event) => {
      progress.value = event.payload
    })
    const outcome = await api.tags.batchSave(
      props.tracks.map((track) => track.path),
      patch,
    )
    result.value = outcome
    applyResult(outcome)
    phase.value = 'result'
  } catch (cause) {
    error.value = messageOf(cause)
    phase.value = 'form'
  } finally {
    unlisten?.()
    unlisten = null
  }
}

function applyResult(outcome: BatchTagResult) {
  for (const track of outcome.updated) {
    library.updateTrack(track)
    player.refreshTrack(track)
    invalidateCover(track.path)
  }
  const issues = outcome.skipped.length + outcome.failed.length
  const message = `批量编辑完成：成功 ${outcome.updated.length} 首${
    issues > 0 ? `，跳过 / 失败 ${issues} 首` : ''
  }`
  ui.toast(message, outcome.failed.length > 0 ? 'error' : 'success', 4000)
}

async function cancelBatch() {
  if (cancelling.value) return
  cancelling.value = true
  try {
    await api.tags.cancelBatch()
    ui.toast('正在停止，已写入的标签会保留', 'info', 4000)
  } catch (cause) {
    cancelling.value = false
    ui.toast(`取消失败：${messageOf(cause)}`, 'error', 4000)
  }
}

async function copyIssues() {
  const current = result.value
  if (!current) return
  const lines = [
    ...current.skipped.map((item) => `跳过\t${item.path}\t${item.reason}`),
    ...current.failed.map((item) => `失败\t${item.path}\t${item.error}`),
  ]
  if (lines.length === 0) return
  try {
    await navigator.clipboard.writeText(lines.join('\n'))
    ui.toast('清单已复制', 'success')
  } catch {
    ui.toast('无法写入剪贴板', 'error')
  }
}

function requestClose() {
  if (phase.value === 'progress') return
  emit('close')
}

function onKeydown(event: KeyboardEvent) {
  if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
    event.preventDefault()
    if (phase.value === 'form') void start()
  }
}

onMounted(() => {
  void preflightTracks()
  window.addEventListener('keydown', onKeydown)
})

onUnmounted(() => {
  window.removeEventListener('keydown', onKeydown)
  unlisten?.()
  unlisten = null
})
</script>

<template>
  <BaseModal
    title="批量编辑标签"
    :subtitle="`共 ${total} 首歌曲`"
    :width="760"
    @close="requestClose"
  >
    <div v-if="phase === 'preflight'" class="batch-loading">
      <LoaderCircle :size="18" class="spin" />
      <span>
        正在预检标签可写性
        <template v-if="total > preflight.cue">
          （{{ preflightDone }} / {{ total - preflight.cue }}）
        </template>
      </span>
    </div>

    <div v-else-if="phase === 'form'" class="batch-form">
      <div class="preflight-row">
        <span class="chip preflight-chip">
          <CheckCircle2 :size="13" />
          可写 {{ preflight.editable }} 首
        </span>
        <span v-if="preflight.readOnly > 0" class="chip preflight-chip warn">
          <Lock :size="13" />
          只读 / 不支持 {{ preflight.readOnly }} 首
        </span>
        <span v-if="preflight.cue > 0" class="chip preflight-chip">
          <Music2 :size="13" />
          CUE 分轨跳过 {{ preflight.cue }} 首
        </span>
      </div>

      <p v-if="preflight.editable === 0" class="batch-empty">
        选中的曲目都没有可写入的标签格式，暂时无法批量编辑。
      </p>

      <div class="form-grid">
        <label class="edit-field" :class="{ 'is-on': form.album.on }">
          <span class="field-toggle">
            <input v-model="form.album.on" type="checkbox" />
            专辑
          </span>
          <input
            v-model="form.album.value"
            :disabled="!form.album.on"
            placeholder="留空则清空专辑"
          />
        </label>

        <label class="edit-field" :class="{ 'is-on': form.albumArtist.on }">
          <span class="field-toggle">
            <input v-model="form.albumArtist.on" type="checkbox" />
            专辑艺术家
          </span>
          <input
            v-model="form.albumArtist.value"
            :disabled="!form.albumArtist.on"
            placeholder="留空则清空专辑艺术家"
          />
        </label>

        <label class="edit-field" :class="{ 'is-on': form.genre.on }">
          <span class="field-toggle">
            <input v-model="form.genre.on" type="checkbox" />
            流派
          </span>
          <input
            v-model="form.genre.value"
            :disabled="!form.genre.on"
            placeholder="留空则清空流派"
          />
        </label>

        <label class="edit-field" :class="{ 'is-on': form.year.on }">
          <span class="field-toggle">
            <input v-model="form.year.on" type="checkbox" />
            年份
          </span>
          <input
            v-model="form.year.value"
            :disabled="!form.year.on"
            inputmode="numeric"
            placeholder="留空则清空年份"
          />
        </label>

        <label class="edit-field" :class="{ 'is-on': form.discNo.on }">
          <span class="field-toggle">
            <input v-model="form.discNo.on" type="checkbox" />
            碟片号
          </span>
          <input
            v-model="form.discNo.value"
            :disabled="!form.discNo.on"
            inputmode="numeric"
            placeholder="留空则清空碟片号"
          />
        </label>

        <label class="edit-field" :class="{ 'is-on': form.discTotal.on }">
          <span class="field-toggle">
            <input v-model="form.discTotal.on" type="checkbox" />
            碟片总数
          </span>
          <input
            v-model="form.discTotal.value"
            :disabled="!form.discTotal.on"
            inputmode="numeric"
            placeholder="留空则清空碟片总数"
          />
        </label>

        <label class="edit-field form-field-wide" :class="{ 'is-on': form.comment.on }">
          <span class="field-toggle">
            <input v-model="form.comment.on" type="checkbox" />
            注释
          </span>
          <input
            v-model="form.comment.value"
            :disabled="!form.comment.on"
            placeholder="留空则清空注释"
          />
        </label>
      </div>

      <div class="batch-section">
        <span class="section-label">封面</span>
        <div class="cover-row">
          <div class="cover-preview" :class="{ empty: !pendingCoverUrl }">
            <img v-if="pendingCoverUrl" :src="pendingCoverUrl" alt="新封面预览" />
            <ImagePlus v-else :size="20" />
          </div>
          <div class="cover-actions">
            <button class="btn btn-soft btn-sm" @click="chooseCover">
              <ImagePlus :size="14" />
              选择图片
            </button>
            <button
              v-if="coverAction !== 'keep'"
              class="btn btn-ghost btn-sm cover-reset"
              @click="keepCover"
            >
              保留原封面
            </button>
            <button class="btn btn-ghost btn-sm cover-remove" @click="removeCover">
              移除全部封面
            </button>
          </div>
        </div>
        <p class="section-hint">
          设置或移除会作用于可写的曲目；只读格式与 CUE 分轨自动跳过。
        </p>
      </div>

      <label class="batch-section renumber-row">
        <input v-model="form.renumberTracks" type="checkbox" />
        <span>
          按当前列表顺序重排音轨号
          <span class="section-hint">按勾选顺序写入 1..N，只改音轨号，不改总数。</span>
        </span>
      </label>

      <p class="section-hint">
        只开启需要修改的字段，其余标签与 163 key 注释保持原样。写入前建议确认已备份重要文件。
      </p>

      <p v-if="error" class="batch-error">{{ error }}</p>
    </div>

    <div v-else-if="phase === 'progress'" class="batch-progress">
      <div class="progress-head">
        <LoaderCircle :size="16" class="spin" />
        <span>
          正在写入
          {{ progress?.done ?? 0 }} / {{ progress?.total ?? total }} 首
        </span>
      </div>
      <div class="progress-track">
        <span :style="{ width: `${progressPercent}%` }" />
      </div>
      <p class="progress-file text-ellipsis" :title="progress?.current">
        {{ progress?.current ? fileName(progress.current) : '准备中…' }}
      </p>
      <p class="section-hint">
        {{ cancelling ? '正在停止，等待当前文件完成…' : '可以随时停止，已写入的标签会保留。' }}
      </p>
    </div>

    <div v-else-if="phase === 'result'" class="batch-result">
      <div class="result-summary" :class="{ 'has-issues': issueCount > 0 }">
        <TriangleAlert v-if="issueCount > 0" :size="18" />
        <CheckCircle2 v-else :size="18" />
        <div>
          <p class="result-title">
            {{ result?.cancelled ? '已取消，部分完成' : '批量编辑完成' }}
          </p>
          <p class="result-counts">
            成功 {{ result?.updated.length ?? 0 }} 首 · 跳过 {{ result?.skipped.length ?? 0 }} 首
            · 失败 {{ result?.failed.length ?? 0 }} 首
          </p>
        </div>
      </div>

      <div v-if="issueCount > 0" class="issue-list scroll-area">
        <div v-for="item in result?.skipped" :key="`s-${item.path}`" class="issue-row">
          <XCircle :size="13" class="issue-icon" />
          <span class="issue-path text-ellipsis" :title="item.path">{{ item.path }}</span>
          <span class="issue-reason">{{ item.reason }}</span>
        </div>
        <div v-for="item in result?.failed" :key="`f-${item.path}`" class="issue-row">
          <XCircle :size="13" class="issue-icon danger" />
          <span class="issue-path text-ellipsis" :title="item.path">{{ item.path }}</span>
          <span class="issue-reason danger">{{ item.error }}</span>
        </div>
      </div>
      <p v-else class="section-hint">全部曲目的标签都已更新，正在播放页与列表会立即同步。</p>
    </div>

    <template #footer>
      <template v-if="phase === 'form'">
        <span class="footer-hint">写入音频文件本身，不生成副本</span>
        <button class="btn btn-ghost" @click="requestClose">取消</button>
        <button class="btn btn-primary" :disabled="!canStart" @click="start">
          开始写入
        </button>
      </template>
      <template v-else-if="phase === 'progress'">
        <span class="footer-hint">已写入的标签不会回滚</span>
        <button class="btn btn-ghost batch-stop" :disabled="cancelling" @click="cancelBatch">
          {{ cancelling ? '正在停止…' : '停止' }}
        </button>
      </template>
      <template v-else-if="phase === 'result'">
        <button
          v-if="issueCount > 0"
          class="btn btn-ghost btn-sm"
          @click="copyIssues"
        >
          <ClipboardCopy :size="14" />
          复制清单
        </button>
        <button class="btn btn-primary" @click="requestClose">完成</button>
      </template>
      <template v-else>
        <button class="btn btn-ghost" @click="requestClose">取消</button>
      </template>
    </template>
  </BaseModal>
</template>

<style scoped>
.batch-loading {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  min-height: 180px;
  color: var(--text-secondary);
  font-size: var(--text-sm);
}

.batch-form,
.batch-progress,
.batch-result {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding-top: 4px;
}

.preflight-row {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.preflight-chip {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  color: var(--text-secondary);
}

.preflight-chip.warn {
  color: var(--danger);
}

.batch-empty {
  padding: 10px 12px;
  border-radius: var(--radius-sm);
  background: var(--danger-soft);
  color: var(--danger);
  font-size: var(--text-xs);
}

.form-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px 14px;
}

.form-field-wide {
  grid-column: 1 / -1;
}

.edit-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}

.field-toggle {
  display: flex;
  align-items: center;
  gap: 7px;
  color: var(--text-tertiary);
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.04em;
  cursor: pointer;
}

.field-toggle input,
.renumber-row input {
  accent-color: var(--accent);
}

.edit-field.is-on .field-toggle {
  color: var(--text-primary);
}

.edit-field input:not([type='checkbox']) {
  width: 100%;
  height: 34px;
  padding: 0 11px;
  border: 1px solid transparent;
  border-radius: var(--radius-sm);
  background: var(--bg-input);
  color: var(--text-primary);
  font-size: var(--text-sm);
}

.edit-field input:not([type='checkbox']):focus {
  border-color: var(--accent);
  background: var(--bg-elevated);
  outline: none;
  box-shadow: 0 0 0 3px var(--accent-soft);
}

.edit-field input:disabled {
  opacity: 0.45;
}

.batch-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding-top: 12px;
  border-top: 1px solid var(--border);
}

.section-label {
  color: var(--text-tertiary);
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.04em;
}

.cover-row {
  display: flex;
  align-items: center;
  gap: 14px;
}

.cover-preview {
  display: grid;
  place-items: center;
  width: 72px;
  height: 72px;
  flex: none;
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
  background: var(--bg-input);
  color: var(--text-tertiary);
  overflow: hidden;
}

.cover-preview.empty {
  border-style: dashed;
}

.cover-preview img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.cover-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.cover-remove {
  color: var(--danger);
}

.renumber-row {
  flex-direction: row;
  align-items: flex-start;
  gap: 9px;
  color: var(--text-secondary);
  font-size: var(--text-sm);
  cursor: pointer;
}

.renumber-row .section-hint {
  display: block;
  margin-top: 3px;
}

.section-hint {
  color: var(--text-tertiary);
  font-size: 11px;
  line-height: 1.6;
}

.batch-error {
  padding: 9px 12px;
  border-radius: var(--radius-sm);
  background: var(--danger-soft);
  color: var(--danger);
  font-size: var(--text-xs);
}

.progress-head {
  display: flex;
  align-items: center;
  gap: 9px;
  color: var(--text-secondary);
  font-size: var(--text-sm);
}

.progress-head .spin {
  color: var(--accent);
}

.progress-track {
  height: 5px;
  border-radius: var(--radius-full);
  background: var(--bg-hover);
  overflow: hidden;
}

.progress-track span {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--accent);
  transition: width 160ms var(--ease);
}

.progress-file {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
}

.result-summary {
  display: flex;
  gap: 12px;
  padding: 14px;
  border-radius: var(--radius-sm);
  background: var(--accent-softer);
  color: var(--accent-strong);
}

.result-summary.has-issues {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.result-title {
  font-size: var(--text-sm);
  font-weight: 600;
}

.result-counts {
  margin-top: 3px;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
}

.issue-list {
  max-height: 240px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  overflow: auto;
}

.issue-row {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  padding: 5px 8px;
  border-radius: var(--radius-xs);
  background: var(--bg-input);
  font-size: var(--text-xs);
}

.issue-icon {
  flex: none;
  color: var(--text-tertiary);
}

.issue-icon.danger {
  color: var(--danger);
}

.issue-path {
  flex: 1;
  min-width: 0;
  color: var(--text-secondary);
}

.issue-reason {
  flex: none;
  max-width: 46%;
  color: var(--text-tertiary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.issue-reason.danger {
  color: var(--danger);
}

.batch-stop {
  color: var(--danger);
}

.footer-hint {
  margin-right: auto;
  color: var(--text-tertiary);
  font-size: 11px;
}
</style>
