// Mirada Neón 3D v2: sigue el puntero y expone --px/--py/--gx/--gy al tema Glass,
// e inclina cada tarjeta según la posición del cursor dentro de ella (--crx/--cry).
const rootEl = document.documentElement
let rafId = 0
let tx = 0
let ty = 0

window.addEventListener(
  'pointermove',
  (e) => {
    tx = (e.clientX / window.innerWidth) * 2 - 1
    ty = (e.clientY / window.innerHeight) * 2 - 1
    if (!rafId) {
      rafId = requestAnimationFrame(() => {
        rafId = 0
        rootEl.style.setProperty('--px', tx.toFixed(3))
        rootEl.style.setProperty('--py', ty.toFixed(3))
        rootEl.style.setProperty('--gx', (((tx + 1) / 2) * 100).toFixed(1) + '%')
        rootEl.style.setProperty('--gy', (((ty + 1) / 2) * 100).toFixed(1) + '%')
      })
    }
  },
  { passive: true },
)

// Inclinación por tarjeta: delegación de eventos, sin observers.
const TILT_SEL = '.quick-card, .callout, .mods-page .card'
document.addEventListener('pointermove', (e) => {
  const el = (e.target as HTMLElement | null)?.closest?.(TILT_SEL) as HTMLElement | null
  document.querySelectorAll<HTMLElement>('.glass-tilting').forEach((n) => {
    if (n !== el) {
      n.classList.remove('glass-tilting')
      n.style.removeProperty('--crx')
      n.style.removeProperty('--cry')
    }
  })
  if (!el) return
  const r = el.getBoundingClientRect()
  const cx = ((e.clientX - r.left) / r.width) * 2 - 1
  const cy = ((e.clientY - r.top) / r.height) * 2 - 1
  el.classList.add('glass-tilting')
  el.style.setProperty('--crx', cx.toFixed(3))
  el.style.setProperty('--cry', cy.toFixed(3))
})

/* Fondo animado: video de la v1 (ella centrada) tras el cristal, con los
   velos encima para que se atenúe igual que la foto. Si el video no carga,
   queda la foto fija del body. Se pausa con la ventana oculta. */
import bgVideoUrl from './assets/mirada-neon.mp4'

const bgVideo = document.createElement('video')
bgVideo.className = 'bg-video'
bgVideo.src = bgVideoUrl
bgVideo.muted = true
bgVideo.loop = true
bgVideo.autoplay = true
bgVideo.playsInline = true
bgVideo.setAttribute('aria-hidden', 'true')

const bgVeils = document.createElement('div')
bgVeils.className = 'bg-veils'
bgVeils.setAttribute('aria-hidden', 'true')

document.body.prepend(bgVeils)
document.body.prepend(bgVideo)

if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
  bgVideo.autoplay = false
  bgVideo.pause()
}
document.addEventListener('visibilitychange', () => {
  if (document.hidden) {
    bgVideo.pause()
  } else if (!window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    void bgVideo.play().catch(() => undefined)
  }
})
