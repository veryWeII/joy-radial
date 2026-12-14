import { createApp } from 'vue'
import BreakCurtainView from './BreakCurtainView.vue'
import BreakAlertCard from './BreakAlertCard.vue'

function applyTransparentOverlayReset(pointerEventsNone: boolean) {
  const rootStyle = document.documentElement.style
  const bodyStyle = document.body.style
  const appEl = document.getElementById('app')

  for (const style of [rootStyle, bodyStyle]) {
    style.margin = '0'
    style.padding = '0'
    style.width = '100vw'
    style.height = '100vh'
    style.overflow = 'hidden'
    style.background = 'transparent'
    style.backgroundColor = 'transparent'
    style.userSelect = 'none'
    style.webkitUserSelect = 'none'
    if (pointerEventsNone) {
      style.pointerEvents = 'none'
    }
  }

  if (appEl) {
    appEl.style.margin = '0'
    appEl.style.padding = '0'
    appEl.style.width = '100vw'
    appEl.style.height = '100vh'
    appEl.style.overflow = 'hidden'
    appEl.style.background = 'transparent'
    appEl.style.backgroundColor = 'transparent'
    if (pointerEventsNone) {
      appEl.style.pointerEvents = 'none'
    }
  }
}

const params = new URLSearchParams(window.location.search)
const view = params.get('view')
const isCardView = view === 'card'

applyTransparentOverlayReset(!isCardView)

const RootComponent = isCardView ? BreakAlertCard : BreakCurtainView
createApp(RootComponent).mount('#app')
