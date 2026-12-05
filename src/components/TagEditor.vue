<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import {
  ImagePlus,
  LoaderCircle,
  Music2,
  Trash2,
} from 'lucide-vue-next'
import BaseModal from './BaseModal.vue'
import { api } from '../lib/api'
import { invalidateCover } from '../lib/cover'
import { formatBytes, qualityLabel } from '../lib/format'
import { useLibraryStore } from '../stores/library'
import { usePlayerStore } from '../stores/player'
import { useUiStore } from '../stores/ui'
import type { CoverData, EditableTags, TagUpdate, Track } from '../types'

const props = defineProps<{
  track: Track
}>()

const emit = defineEmits<{
  close: []
}>()

const ui = useUiStore()
const library = useLibraryStore()
const player = usePlayerStore()

const loading = ref(true)
const saving = ref(false)
const error = ref('')
const tags = ref<EditableTags | null>(null)

const form = reactive({
  title: '',
  artist: '',
  album: '',
  albumArtist: '',
  genre: '',
  year: '',
  trackNo: '',
  trackTotal: '',
  discNo: '',
  discTotal: '',
  comment: '',
  lyrics: '',
})

const embeddedCover = ref<CoverData | null>(null)
const coverSource = ref<'none' | 'embedded' | 'sidecar'>('none')
const hasEmbeddedCover = ref(false)
const coverAction = ref<'keep' | 'clear' | 'set'>('keep')
const pendingCoverPath = ref<string | null>(null)
const pendingCoverUrl = ref<string | null>(null)

const canWrite = computed(() => tags.value?.canWrite === true)
const displayCover = computed(
  () => pendingCoverUrl.value ?? embeddedCover.value?.dataUrl ?? null,
)
const canRemoveCover = computed(
  () =>
    coverAction.value === 'set' ||
    (hasEmbeddedCover.value && coverAction.value !== 'clear'),
)

const coverNote = computed(() => {
  if (coverAction.value === 'set') return '新封面将在保存后写入音频文件。'
  if (coverAction.value === 'clear') return '保存后会移除内嵌封面。'
  if (coverSource.value === 'embedded') return '当前封面来自音频内嵌标签。'
  if (coverSource.value === 'sidecar') return '当前封面来自同目录图片，不会写入音频。'
  return '暂无封面，可添加 JPG、PNG、WebP、GIF 或 BMP。'
})

function messageOf(error: unknown): string {
  if (error instanceof Error) return error.message
  return String(error)
}

function toNumber(value: string): number | null {
  const parsed = Number.parseInt(value.trim(), 10)
  return Number.isFinite(parsed) && parsed > 0 ? parsed : null
}

function fillForm(snapshot: EditableTags) {
  form.title = snapshot.title ?? ''
  form.artist = snapshot.artist ?? ''
  form.album = snapshot.album ?? ''
  form.albumArtist = snapshot.albumArtist ?? ''
  form.genre = snapshot.genre ?? ''
  form.year = snapshot.year ? String(snapshot.year) : ''
  form.trackNo = snapshot.trackNo ? String(snapshot.trackNo) : ''
  form.trackTotal = snapshot.trackTotal ? String(snapshot.trackTotal) : ''
  form.discNo = snapshot.discNo ? String(snapshot.discNo) : ''
  form.discTotal = snapshot.discTotal ? String(snapshot.discTotal) : ''
  form.comment = snapshot.comment ?? ''
  form.lyrics = snapshot.lyrics ?? ''
}

async function load() {
  loading.value = true
  error.value = ''
  try {
    const [snapshot, cover] = await Promise.all([
      api.tags.read(props.track.path),
      api.cover(props.track.path).catch(() => null),
    ])
    tags.value = snapshot
    fillForm(snapshot)
    embeddedCover.value = cover
    coverSource.value = cover?.source ?? 'none'
    hasEmbeddedCover.value = snapshot.hasEmbeddedCover
  } catch (cause) {
    error.value = messageOf(cause)
  } finally {
    loading.value = false
  }
}

async function chooseCover() {
  let picked: string | null = null
  try {
    const result = await open({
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
    picked = typeof result === 'string' ? result : null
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

function buildPayload(): TagUpdate {
  return {
    path: props.track.path,
    title: form.title.trim(),
    artist: form.artist.trim(),
    album: form.album.trim(),
    albumArtist: form.albumArtist.trim(),
    genre: form.genre.trim(),
    comment: form.comment.trim(),
    lyrics: form.lyrics.trim(),
    year: toNumber(form.year),
    trackNo: toNumber(form.trackNo),
    trackTotal: toNumber(form.trackTotal),
    discNo: toNumber(form.discNo),
    discTotal: toNumber(form.discTotal),
    cover:
      coverAction.value === 'keep'
        ? { action: 'keep' }
        : coverAction.value === 'clear'
          ? { action: 'clear' }
          : { action: 'set', path: pendingCoverPath.value ?? '' },
  }
}

async function save() {
  if (!tags.value || !canWrite.value || saving.value) return
  if (coverAction.value === 'set' && !pendingCoverPath.value) return
  saving.value = true
  error.value = ''
  try {
    const updated = await api.tags.save(buildPayload())
    library.updateTrack(updated)
    player.refreshTrack(updated)
    if (coverAction.value !== 'keep') invalidateCover(props.track.path)
    ui.toast('标签已保存', 'success')
    emit('close')
  } catch (cause) {
    error.value = messageOf(cause)
    ui.toast(`保存标签失败：${messageOf(cause)}`, 'error', 5000)
  } finally {
    saving.value = false
  }
}

function onKeydown(event: KeyboardEvent) {
  if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
    event.preventDefault()
    void save()
  }
}

onMounted(() => {
  void load()
  window.addEventListener('keydown', onKeydown)
})

onUnmounted(() => {
  window.removeEventListener('keydown', onKeydown)
})
</script>

<template>
  <BaseModal
    title="编辑标签"
    :subtitle="track.path"
    :width="880"
    @close="emit('close')"
  >
    <div v-if="loading" class="tag-loading">
      <LoaderCircle :size="18" class="spin" />
      <span>正在读取标签…</span>
    </div>

    <div v-else-if="error && !tags" class="tag-error">
      <p>{{ error }}</p>
      <button class="btn btn-soft btn-sm" @click="load">重试</button>
    </div>

    <div v-else class="tag-editor">
      <aside class="cover-column">
        <div class="cover-frame" :class="{ empty: !displayCover }">
          <img v-if="displayCover" :src="displayCover" alt="封面预览" />
          <div v-else class="cover-placeholder">
            <Music2 :size="42" />
            <span>无封面</span>
          </div>
        </div>

        <div class="cover-actions">
          <button class="btn btn-soft btn-sm" :disabled="saving" @click="chooseCover">
            <ImagePlus :size="14" />
            选择图片
          </button>
          <button
            v-if="canRemoveCover"
            class="btn btn-ghost btn-sm cover-remove"
            :disabled="saving"
            @click="removeCover"
          >
            <Trash2 :size="14" />
            移除
          </button>
        </div>

        <p class="cover-note">{{ coverNote }}</p>

        <dl class="file-meta">
          <div>
            <dt>格式</dt>
            <dd>{{ track.format }}{{ track.lossless ? ' · 无损' : '' }}</dd>
          </div>
          <div>
            <dt>音质</dt>
            <dd>{{ qualityLabel(track) }}</dd>
          </div>
          <div>
            <dt>大小</dt>
            <dd>{{ formatBytes(track.size) }}</dd>
          </div>
          <div>
            <dt>标签类型</dt>
            <dd>{{ tags?.tagType || '—' }}</dd>
          </div>
        </dl>
      </aside>

      <div class="fields-column">
        <div class="form-grid">
          <label class="form-field form-field-wide">
            <span>标题</span>
            <input v-model="form.title" placeholder="留空则使用文件名" />
          </label>

          <label class="form-field">
            <span>艺术家</span>
            <input v-model="form.artist" placeholder="未知艺术家" />
          </label>

          <label class="form-field">
            <span>专辑</span>
            <input v-model="form.album" placeholder="未知专辑" />
          </label>

          <label class="form-field">
            <span>专辑艺术家</span>
            <input v-model="form.albumArtist" placeholder="可选" />
          </label>

          <label class="form-field">
            <span>流派</span>
            <input v-model="form.genre" placeholder="可选" />
          </label>

          <div class="numbers-row">
            <label class="form-field">
              <span>年份</span>
              <input v-model="form.year" inputmode="numeric" placeholder="2026" />
            </label>
            <label class="form-field">
              <span>音轨</span>
              <input v-model="form.trackNo" inputmode="numeric" placeholder="1" />
            </label>
            <label class="form-field">
              <span>总数</span>
              <input v-model="form.trackTotal" inputmode="numeric" placeholder="12" />
            </label>
            <label class="form-field">
              <span>碟片</span>
              <input v-model="form.discNo" inputmode="numeric" placeholder="1" />
            </label>
            <label class="form-field">
              <span>总数</span>
              <input v-model="form.discTotal" inputmode="numeric" placeholder="2" />
            </label>
          </div>

          <label class="form-field form-field-wide">
            <span>注释</span>
            <input v-model="form.comment" placeholder="可选" />
          </label>

          <label class="form-field form-field-wide">
            <span>内嵌歌词</span>
            <textarea
              v-model="form.lyrics"
              rows="5"
              placeholder="可粘贴 LRC 或纯文本歌词；留空则移除内嵌歌词"
            />
          </label>
        </div>

        <p v-if="tags && !tags.canWrite" class="write-warning">
          此文件当前无法写入标签（可能是只读文件，或该格式不支持标签）。
        </p>
        <p v-if="error" class="save-error">{{ error }}</p>
      </div>
    </div>

    <template #footer>
      <span class="footer-hint">
        写入音频文件本身，不生成副本
      </span>
      <button class="btn btn-ghost" :disabled="saving" @click="emit('close')">
        取消
      </button>
      <button
        class="btn btn-primary"
        :disabled="saving || loading || !canWrite"
        @click="save"
      >
        <LoaderCircle v-if="saving" :size="14" class="spin" />
        {{ saving ? '保存中…' : '保存' }}
      </button>
    </template>
  </BaseModal>
</template>

<style scoped>
.tag-loading,
.tag-error {
  min-height: 220px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  color: var(--text-secondary);
  font-size: var(--text-sm);
}

.tag-loading {
  flex-direction: row;
}

.spin {
  animation: spin 0.9s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

.tag-editor {
  display: grid;
  grid-template-columns: 212px minmax(0, 1fr);
  gap: 26px;
  padding-top: 4px;
}

.cover-column {
  min-width: 0;
}

.cover-frame {
  position: relative;
  width: 100%;
  aspect-ratio: 1;
  overflow: hidden;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--bg-input);
  box-shadow: var(--shadow-md);
}

.cover-frame img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.cover-frame.empty {
  border-style: dashed;
}

.cover-placeholder {
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 9px;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
}

.cover-actions {
  display: flex;
  gap: 8px;
  margin-top: 10px;
}

.cover-actions .btn {
  flex: 1;
  padding: 0 9px;
}

.cover-remove {
  color: var(--danger);
}

.cover-note {
  margin-top: 10px;
  color: var(--text-tertiary);
  font-size: 11px;
  line-height: 1.55;
}

.file-meta {
  display: grid;
  gap: 7px;
  margin: 18px 0 0;
  padding-top: 14px;
  border-top: 1px solid var(--border);
  font-size: 11px;
}

.file-meta div {
  display: flex;
  justify-content: space-between;
  gap: 10px;
}

.file-meta dt {
  color: var(--text-tertiary);
}

.file-meta dd {
  margin: 0;
  min-width: 0;
  overflow: hidden;
  color: var(--text-secondary);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.fields-column {
  min-width: 0;
}

.form-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px 14px;
}

.form-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}

.form-field > span {
  color: var(--text-tertiary);
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.04em;
}

.form-field input,
.form-field textarea {
  width: 100%;
  border: 1px solid transparent;
  border-radius: var(--radius-sm);
  background: var(--bg-input);
  color: var(--text-primary);
  font-size: var(--text-sm);
  transition:
    border-color var(--duration-fast) var(--ease),
    background var(--duration-fast) var(--ease);
}

.form-field input {
  height: 34px;
  padding: 0 11px;
}

.form-field textarea {
  min-height: 104px;
  padding: 9px 11px;
  line-height: 1.65;
  resize: vertical;
}

.form-field input:focus,
.form-field textarea:focus {
  border-color: var(--accent);
  background: var(--bg-elevated);
  outline: none;
  box-shadow: 0 0 0 3px var(--accent-soft);
}

.form-field input::placeholder,
.form-field textarea::placeholder {
  color: var(--text-tertiary);
}

.form-field-wide {
  grid-column: 1 / -1;
}

.numbers-row {
  grid-column: 1 / -1;
  display: grid;
  grid-template-columns: 1.15fr repeat(4, minmax(0, 1fr));
  gap: 10px;
}

.write-warning,
.save-error {
  margin-top: 12px;
  padding: 9px 12px;
  border-radius: var(--radius-sm);
  font-size: var(--text-xs);
  line-height: 1.5;
}

.write-warning {
  background: var(--bg-hover);
  color: var(--text-tertiary);
}

.save-error {
  background: var(--danger-soft);
  color: var(--danger);
}

.footer-hint {
  margin-right: auto;
  color: var(--text-tertiary);
  font-size: 11px;
}

@media (max-width: 760px) {
  .tag-editor {
    grid-template-columns: 1fr;
  }

  .cover-frame {
    max-width: 220px;
  }
}
</style>
