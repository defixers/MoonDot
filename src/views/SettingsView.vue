<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import {
  Check,
  Database,
  Folder,
  FolderPlus,
  LoaderCircle,
  Monitor,
  Moon,
  RefreshCw,
  Sun,
  Trash2,
} from 'lucide-vue-next'
import MoonLogo from '../components/MoonLogo.vue'
import { api } from '../lib/api'
import { useLibraryStore } from '../stores/library'
import { useUiStore } from '../stores/ui'
import type { AppInfo, Density, ThemeMode } from '../types'

const library = useLibraryStore()
const ui = useUiStore()
const appInfo = ref<AppInfo | null>(null)

const themeOptions: {
  value: ThemeMode
  label: string
  icon: typeof Sun
}[] = [
  { value: 'system', label: '跟随系统', icon: Monitor },
  { value: 'light', label: '亮色', icon: Sun },
  { value: 'dark', label: '暗色', icon: Moon },
]

const accentPresets: { name: string; value: string | null; color: string }[] = [
  { name: '玉石（默认）', value: null, color: '#2f9e82' },
  { name: '天青', value: '#3b8ea5', color: '#3b8ea5' },
  { name: '靛蓝', value: '#5c6bc0', color: '#5c6bc0' },
  { name: '黛紫', value: '#8b6fb3', color: '#8b6fb3' },
  { name: '赭橙', value: '#c07a4a', color: '#c07a4a' },
  { name: '绯红', value: '#c25f6e', color: '#c25f6e' },
]

const densityOptions: { value: Density; label: string }[] = [
  { value: 'compact', label: '紧凑' },
  { value: 'standard', label: '标准' },
  { value: 'spacious', label: '宽松' },
]

const accentIsCustom = computed(
  () => !!ui.accent && !accentPresets.some((preset) => preset.value === ui.accent),
)

function onAccentInput(event: Event) {
  const target = event.target as HTMLInputElement
  ui.setAccent(target.value)
}

const shortcuts = [
  { keys: 'Space', label: '播放 / 暂停' },
  { keys: 'Ctrl + ←', label: '上一首' },
  { keys: 'Ctrl + →', label: '下一首' },
  { keys: '← / →', label: '快退 / 快进 5 秒' },
  { keys: 'M', label: '静音 / 取消静音' },
  { keys: 'Ctrl + F', label: '搜索曲库' },
]

onMounted(async () => {
  try {
    appInfo.value = await api.appInfo()
  } catch {
    // Keep the static fallback text when the backend is unavailable.
  }
})

async function removeFolder(folder: string) {
  const confirmed = await ui.confirm({
    title: `移除「${library.folderName(folder)}」？`,
    message: '只会从曲库中移除，不会删除电脑中的音乐文件。',
    confirmText: '移除',
    danger: true,
  })
  if (!confirmed) return
  await library.removeFolder(folder)
  if (ui.view.kind === 'folder' && ui.view.id === folder) {
    ui.navigate({ kind: 'library', title: '全部音乐' })
  }
}

async function rebuildIndex() {
  const confirmed = await ui.confirm({
    title: '重建曲库索引？',
    message:
      '会忽略缓存，重新读取全部音乐文件的标签与时长。用于索引异常，或文件内容改动但大小和时间没有变化的情况。',
    confirmText: '重建',
  })
  if (!confirmed) return
  await library.rebuild()
}
</script>

<template>
  <section class="settings-view scroll-area">
    <div class="settings-inner">
      <header class="settings-head">
        <span class="eyebrow">偏好</span>
        <h1>设置</h1>
      </header>

      <section class="settings-section">
        <div class="section-head">
          <h2>外观</h2>
        </div>
        <div class="theme-options">
          <button
            v-for="option in themeOptions"
            :key="option.value"
            class="theme-option"
            :class="{ 'is-active': ui.themeMode === option.value }"
            @click="ui.setTheme(option.value)"
          >
            <span class="theme-icon">
              <component :is="option.icon" :size="17" />
            </span>
            <span class="theme-copy">
              <span class="theme-label">{{ option.label }}</span>
            </span>
            <Check v-if="ui.themeMode === option.value" :size="15" class="theme-check" />
          </button>
        </div>

        <div class="preference-card card">
          <div class="preference-row">
            <div class="preference-copy">
              <span class="preference-label">主题色</span>
              <span class="preference-hint">会随明暗主题自动调整深浅</span>
            </div>
            <div class="accent-control">
              <button
                v-for="preset in accentPresets"
                :key="preset.name"
                class="accent-swatch"
                :class="{ 'is-active': ui.accent === preset.value }"
                :style="{ background: preset.color }"
                :title="preset.name"
                :aria-label="preset.name"
                @click="ui.setAccent(preset.value)"
              />
              <label
                class="accent-picker"
                :class="{ 'is-active': accentIsCustom }"
                title="自定义主题色"
              >
                <input
                  type="color"
                  :value="ui.accent ?? '#2f9e82'"
                  aria-label="自定义主题色"
                  @input="onAccentInput"
                />
                <span
                  class="accent-picker-dot"
                  :style="{ background: ui.accent ?? '#2f9e82' }"
                />
              </label>
            </div>
          </div>
          <div class="preference-row">
            <div class="preference-copy">
              <span class="preference-label">界面密度</span>
              <span class="preference-hint">影响列表行高与页面留白</span>
            </div>
            <div class="density-segmented">
              <button
                v-for="option in densityOptions"
                :key="option.value"
                :class="{ 'is-active': ui.density === option.value }"
                @click="ui.setDensity(option.value)"
              >
                {{ option.label }}
              </button>
            </div>
          </div>
        </div>
      </section>

      <section class="settings-section">
        <div class="section-head">
          <h2>音乐库</h2>
        </div>

        <div class="card">
          <div v-if="library.data.folders.length === 0" class="folder-empty">
            <Folder :size="22" />
            <p>暂无音乐文件夹。</p>
          </div>

          <div v-else class="folder-list">
            <div v-for="folder in library.data.folders" :key="folder" class="folder-row">
              <span class="folder-icon"><Folder :size="16" /></span>
              <span class="folder-copy">
                <span class="folder-name">{{ library.folderName(folder) }}</span>
                <span class="folder-path text-ellipsis" :title="folder">{{ folder }}</span>
              </span>
              <span class="folder-count">{{ library.folderTrackCountDeep(folder) }} 首</span>
              <button
                class="icon-btn folder-remove"
                title="移除文件夹"
                :disabled="library.scanning"
                @click="removeFolder(folder)"
              >
                <Trash2 :size="14" />
              </button>
            </div>
          </div>

          <div v-if="library.scanning" class="scan-line">
            <LoaderCircle :size="14" class="spin" />
            <span>
              正在扫描… {{ library.scanPercent }}%<template v-if="library.scanProgress?.reused">
                · 复用 {{ library.scanProgress.reused }} 首</template
              >
            </span>
            <div class="scan-bar">
              <span :style="{ width: `${library.scanPercent}%` }" />
            </div>
          </div>

          <div class="folder-actions">
            <button class="btn btn-soft" :disabled="library.scanning" @click="library.addFolder()">
              <FolderPlus :size="15" />
              添加文件夹
            </button>
            <button
              class="btn btn-ghost"
              :disabled="library.scanning || library.data.folders.length === 0"
              @click="library.rescan()"
            >
              <RefreshCw :size="15" :class="{ spin: library.scanning }" />
              重新扫描
            </button>
            <button
              class="btn btn-ghost"
              :disabled="library.scanning || library.data.folders.length === 0"
              title="忽略缓存，重新读取全部音乐文件"
              @click="rebuildIndex"
            >
              <Database :size="15" />
              重建曲库索引
            </button>
            <span class="library-total">{{ library.data.tracks.length }} 首歌曲</span>
          </div>
        </div>

        <p class="format-note">
          支持 MP3、FLAC、WAV、OGG、M4A 等；同目录 .cue 自动分轨；可选 FFmpeg 支持 WMA、APE 等格式。
        </p>
      </section>

      <section class="settings-section">
        <div class="section-head">
          <h2>播放</h2>
        </div>
        <div class="card preference-card">
          <div class="preference-row">
            <div class="preference-copy">
              <span class="preference-label">记住播放进度</span>
              <span class="preference-hint">
                退出后再次打开，恢复上次的曲目、队列与进度；恢复时保持暂停，不会自动出声。
              </span>
            </div>
            <button
              class="switch"
              :class="{ 'is-on': ui.rememberProgress }"
              role="switch"
              :aria-checked="ui.rememberProgress"
              title="记住播放进度"
              @click="ui.setRememberProgress(!ui.rememberProgress)"
            >
              <span class="switch-thumb" />
            </button>
          </div>
        </div>
      </section>

      <section class="settings-section">
        <div class="section-head">
          <h2>快捷键</h2>
        </div>
        <div class="card shortcut-card">
          <div v-for="shortcut in shortcuts" :key="shortcut.keys" class="shortcut-row">
            <span class="shortcut-label">{{ shortcut.label }}</span>
            <kbd>{{ shortcut.keys }}</kbd>
          </div>
        </div>
      </section>

      <section class="settings-section">
        <div class="section-head">
          <h2>关于</h2>
        </div>
        <div class="card about-card">
          <div class="about-head">
            <MoonLogo :size="48" />
            <div class="about-title">
              <h3>MoonDot <span>月句</span></h3>
            </div>
          </div>

          <dl class="about-meta">
            <div>
              <dt>版本</dt>
              <dd>{{ appInfo?.version ?? '0.1.0' }}</dd>
            </div>
            <div>
              <dt>作者</dt>
              <dd>{{ appInfo?.author ?? '归尘回梦' }}</dd>
            </div>
            <div>
              <dt>开源协议</dt>
              <dd>{{ appInfo?.license ?? 'MIT License' }}</dd>
            </div>
            <div>
              <dt>技术栈</dt>
              <dd>Tauri 2 · Vue 3 · Rust</dd>
            </div>
          </dl>

          <p class="about-note">
            本地处理，不上传数据。
          </p>
        </div>
      </section>
    </div>
  </section>
</template>

<style scoped>
.settings-view {
  flex: 1;
  min-height: 0;
  overflow: auto;
  padding: var(--view-pad-top) var(--page-px) 40px;
}

.settings-inner {
  width: 100%;
  max-width: 760px;
  margin: 0 auto;
}

.settings-head {
  padding: 2px 2px 22px;
}

.eyebrow {
  display: block;
  margin-bottom: 5px;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  font-weight: 600;
  letter-spacing: 0.12em;
}

.settings-head h1 {
  font-family: var(--font-display);
  font-size: var(--text-xl);
  font-weight: 650;
  letter-spacing: -0.02em;
}

.settings-head p {
  margin-top: 6px;
  color: var(--text-tertiary);
  font-size: var(--text-sm);
}

.settings-section {
  margin-bottom: var(--section-gap);
}

.section-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  padding: 0 2px 10px;
}

.section-head h2 {
  font-family: var(--font-display);
  font-size: var(--text-md);
  font-weight: 650;
}

.section-head span {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
}

.card {
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--bg-elevated);
  box-shadow: var(--shadow-sm);
  overflow: hidden;
}

.theme-options {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
}

.theme-option {
  position: relative;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 13px 13px;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--bg-elevated);
  text-align: left;
  transition:
    border-color var(--duration-fast) var(--ease),
    background var(--duration-fast) var(--ease);
}

.theme-option:hover {
  border-color: var(--border-strong);
}

.theme-option.is-active {
  border-color: color-mix(in srgb, var(--accent) 50%, transparent);
  background: var(--accent-softer);
}

.theme-icon {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  border-radius: var(--radius-sm);
  background: var(--bg-hover);
  color: var(--text-secondary);
  flex: none;
}

.theme-option.is-active .theme-icon {
  background: var(--accent-soft);
  color: var(--accent-strong);
}

.theme-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.theme-label {
  color: var(--text-primary);
  font-size: var(--text-sm);
  font-weight: 600;
}

.theme-hint {
  color: var(--text-tertiary);
  font-size: 10px;
  white-space: nowrap;
}

.theme-check {
  margin-left: auto;
  color: var(--accent);
  flex: none;
}

.preference-card {
  margin-top: 10px;
}

.preference-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 18px;
  padding: 13px 15px;
}

.preference-row + .preference-row {
  border-top: 1px solid var(--border);
}

.preference-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.preference-label {
  color: var(--text-primary);
  font-size: var(--text-sm);
  font-weight: 600;
}

.preference-hint {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
}

.accent-control {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: none;
}

.accent-swatch {
  width: 24px;
  height: 24px;
  border: 0;
  border-radius: 50%;
  padding: 0;
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.14);
  transition: transform var(--duration-fast) var(--ease);
}

.accent-swatch:hover {
  transform: scale(1.08);
}

.accent-swatch.is-active {
  box-shadow:
    0 0 0 2px var(--bg-elevated),
    0 0 0 4px var(--accent);
}

.accent-picker {
  position: relative;
  width: 26px;
  height: 26px;
  padding: 2px;
  border-radius: 50%;
  background: conic-gradient(
    #d95d5d,
    #d9a05d,
    #c7c25d,
    #6fbf7d,
    #5da8d9,
    #7d6fd9,
    #d95d9e,
    #d95d5d
  );
  cursor: pointer;
  flex: none;
  opacity: 0.58;
  transition:
    opacity var(--duration-fast) var(--ease),
    transform var(--duration-fast) var(--ease);
}

.accent-picker:hover,
.accent-picker.is-active {
  opacity: 1;
}

.accent-picker:hover {
  transform: scale(1.08);
}

.accent-picker input {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  opacity: 0;
  cursor: pointer;
}

.accent-picker.is-active {
  box-shadow:
    0 0 0 2px var(--bg-elevated),
    0 0 0 4px var(--accent);
}

.accent-picker-dot {
  display: block;
  width: 100%;
  height: 100%;
  border: 2px solid var(--bg-elevated);
  border-radius: 50%;
}

.density-segmented {
  display: inline-flex;
  gap: 2px;
  padding: 3px;
  border-radius: var(--radius-sm);
  background: var(--bg-input);
  flex: none;
}

.density-segmented button {
  padding: 5px 12px;
  border-radius: 6px;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  transition:
    background var(--duration-fast) var(--ease),
    color var(--duration-fast) var(--ease);
}

.density-segmented button:hover {
  color: var(--text-secondary);
}

.density-segmented button.is-active {
  background: var(--bg-elevated);
  color: var(--text-primary);
  box-shadow: var(--shadow-sm);
}

.folder-empty {
  display: flex;
  align-items: flex-start;
  gap: 11px;
  padding: 18px;
  color: var(--text-tertiary);
  font-size: var(--text-sm);
  line-height: 1.6;
}

.folder-empty svg {
  margin-top: 1px;
  flex: none;
}

.folder-list {
  display: flex;
  flex-direction: column;
}

.folder-row {
  display: flex;
  align-items: center;
  gap: 11px;
  padding: 11px 14px;
  border-bottom: 1px solid var(--border);
}

.folder-row:last-child {
  border-bottom: 0;
}

.folder-icon {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  border-radius: var(--radius-sm);
  background: var(--bg-hover);
  color: var(--text-tertiary);
  flex: none;
}

.folder-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  flex: 1;
}

.folder-name {
  color: var(--text-primary);
  font-size: var(--text-sm);
  font-weight: 500;
}

.folder-path {
  color: var(--text-tertiary);
  font-size: 10px;
}

.folder-count {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  flex: none;
}

.folder-remove {
  width: 26px;
  height: 26px;
  flex: none;
}

.folder-remove:hover:not(:disabled) {
  background: var(--danger-soft);
  color: var(--danger);
}

.scan-line {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 9px 14px;
  border-top: 1px solid var(--border);
  color: var(--text-secondary);
  font-size: var(--text-xs);
}

.scan-line .spin {
  color: var(--accent);
}

.scan-bar {
  flex: 1;
  height: 3px;
  border-radius: var(--radius-full);
  background: var(--bg-hover);
  overflow: hidden;
}

.scan-bar span {
  display: block;
  height: 100%;
  background: var(--accent);
  transition: width 240ms var(--ease);
}

.folder-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  padding: 12px 14px;
  border-top: 1px solid var(--border);
  background: color-mix(in srgb, var(--bg-hover) 36%, transparent);
}

.library-total {
  margin-left: auto;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
}

.switch {
  position: relative;
  width: 38px;
  height: 22px;
  padding: 0;
  border-radius: var(--radius-full);
  background: var(--bg-input);
  box-shadow: inset 0 0 0 1px var(--border);
  flex: none;
  transition:
    background var(--duration-fast) var(--ease),
    box-shadow var(--duration-fast) var(--ease);
}

.switch.is-on {
  background: var(--accent);
  box-shadow: none;
}

.switch-thumb {
  position: absolute;
  top: 3px;
  left: 3px;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: #fff;
  box-shadow: var(--shadow-sm);
  transition: transform var(--duration-fast) var(--ease);
}

.switch.is-on .switch-thumb {
  transform: translateX(16px);
}

.format-note {
  margin-top: 9px;
  padding: 0 2px;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  line-height: 1.6;
}

.shortcut-card {
  padding: 4px 14px;
}

.shortcut-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 9px 0;
  border-bottom: 1px solid var(--border);
}

.shortcut-row:last-child {
  border-bottom: 0;
}

.shortcut-label {
  color: var(--text-secondary);
  font-size: var(--text-sm);
}

kbd {
  padding: 3px 7px;
  border: 1px solid var(--border);
  border-radius: var(--radius-xs);
  background: var(--bg-hover);
  color: var(--text-tertiary);
  font-family: var(--font-sans);
  font-size: 10px;
  font-weight: 600;
  white-space: nowrap;
}

.about-card {
  padding: 18px;
}

.about-head {
  display: flex;
  align-items: center;
  gap: 14px;
  padding-bottom: 16px;
  border-bottom: 1px solid var(--border);
}

.about-title h3 {
  display: flex;
  align-items: baseline;
  gap: 8px;
  font-family: var(--font-display);
  font-size: var(--text-lg);
  font-weight: 650;
  letter-spacing: -0.01em;
}

.about-title h3 span {
  color: var(--text-tertiary);
  font-family: var(--font-sans);
  font-size: var(--text-xs);
  font-weight: 500;
  letter-spacing: 0.2em;
}

.about-title p {
  margin-top: 4px;
  color: var(--text-tertiary);
  font-size: var(--text-sm);
}

.about-meta {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 14px 20px;
  margin: 16px 0 0;
}

.about-meta div {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.about-meta dt {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
}

.about-meta dd {
  margin: 0;
  color: var(--text-primary);
  font-size: var(--text-sm);
}

.about-note {
  margin-top: 18px;
  padding-top: 14px;
  border-top: 1px solid var(--border);
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  line-height: 1.7;
}

.spin {
  animation: spin 0.9s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

@media (max-width: 900px) {
  .theme-options {
    grid-template-columns: 1fr;
  }
}
</style>
