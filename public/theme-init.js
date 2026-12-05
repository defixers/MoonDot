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
  } catch (error) {
    document.documentElement.dataset.theme = 'dark'
    document.documentElement.style.colorScheme = 'dark'
  }
})()
