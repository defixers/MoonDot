/**
 * Windows dev helper.
 *
 * Files created inside restricted/sandboxed environments can inherit a Low
 * integrity label. A Low-integrity moondot.exe cannot let WebView2 write to
 * the Medium-integrity %LOCALAPPDATA% profile directory, and Tauri then exits
 * with "Failed to setup app: 拒绝访问 (os error 5)" while creating the window.
 *
 * Before the dev server starts, pre-build the debug binary (if missing) and
 * raise the target directory to Medium. On a normal Windows checkout this is
 * a no-op. On other platforms it also does nothing.
 */
import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

function hasLowLabel(path) {
  try {
    const output = execFileSync('icacls', [path], {
      encoding: 'utf8',
      windowsHide: true,
      stdio: ['ignore', 'pipe', 'ignore'],
    })
    return /Low Mandatory Level/i.test(output)
  } catch {
    return false
  }
}

if (process.platform === 'win32') {
  const root = join(dirname(fileURLToPath(import.meta.url)), '..')
  const target = join(root, 'src-tauri', 'target', 'debug')
  const exe = join(target, 'moondot.exe')
  const manifest = join(root, 'src-tauri', 'Cargo.toml')

  const probes = [exe, target].filter(existsSync)
  if (probes.length > 0 && !probes.some(hasLowLabel)) {
    process.exit(0)
  }

  mkdirSync(target, { recursive: true })

  if (!existsSync(exe)) {
    console.log('[dev-prepare] building debug binary before WebView2 starts...')
    execFileSync('cargo', ['build', '--manifest-path', manifest], {
      cwd: root,
      stdio: 'inherit',
      windowsHide: true,
    })
  }

  try {
    execFileSync(
      'icacls',
      [target, '/setintegritylevel', 'medium', '/T', '/C', '/Q'],
      { stdio: 'ignore', windowsHide: true },
    )
    console.log('[dev-prepare] raised src-tauri/target/debug to Medium integrity')
  } catch {
    console.warn(
      '[dev-prepare] could not update the integrity label; if the window fails to start, run icacls manually.',
    )
  }
}
