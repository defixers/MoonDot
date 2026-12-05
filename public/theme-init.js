;(function () {
  try {
    var raw = localStorage.getItem('moondot.ui')
    var saved = raw ? JSON.parse(raw) : {}
    var mode = saved.themeMode
    if (mode !== 'light' && mode !== 'dark') mode = 'system'
    var dark =
      mode === 'dark' ||
      (mode === 'system' &&
        window.matchMedia('(prefers-color-scheme: dark)').matches)
    document.documentElement.dataset.theme = dark ? 'dark' : 'light'
    document.documentElement.style.colorScheme = dark ? 'dark' : 'light'

    var density = saved.density
    if (density !== 'compact' && density !== 'spacious') density = 'standard'
    document.documentElement.dataset.density = density

    var accent = typeof saved.accent === 'string' ? saved.accent.trim().toLowerCase() : ''
    if (/^#[0-9a-f]{6}$/.test(accent)) {
      var channels = [1, 3, 5].map(function (offset) {
        return parseInt(accent.slice(offset, offset + 2), 16)
      })
      var effective = channels.map(function (channel) {
        return dark ? Math.round(channel + (255 - channel) * 0.18) : channel
      })
      var linear = effective.map(function (channel) {
        var value = channel / 255
        return value <= 0.03928 ? value / 12.92 : Math.pow((value + 0.055) / 1.055, 2.4)
      })
      var luminance = 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]
      document.documentElement.dataset.accent = 'custom'
      document.documentElement.style.setProperty('--accent-base', accent)
      document.documentElement.style.setProperty(
        '--accent-contrast',
        luminance > 0.56 ? '#061a14' : '#ffffff',
      )
    }
  } catch (error) {
    document.documentElement.dataset.theme = 'dark'
    document.documentElement.dataset.density = 'standard'
    document.documentElement.style.colorScheme = 'dark'
  }
})()
