import { reportPreview, sendReport } from '../api/diagnostics'
import { setNotice } from '../feedback'
import { t } from '../i18n'
import { state } from '../state'
import { views } from '../views'
import { esc } from '../ui'

export async function startReportFlow(kind: 'manual' | 'crash'): Promise<void> {
  const config = state.config
  // La vista previa sale del mismo constructor que usa el envio automatico:
  // lo que se ve aqui es exactamente lo que se manda, ya limpio.
  const preview = await reportPreview(config)

  const crashSummary = kind === 'crash' && state.process?.crash
    ? `${state.process.crash.exitCode != null ? '0x' + state.process.crash.exitCode.toString(16).toUpperCase().padStart(8, '0') : ''} ${state.process.crash.faultingModule || ''} ${state.process.crash.likelyCause}`
    : undefined

  const dialog = document.createElement('dialog')
  dialog.className = 'save-confirm report-dialog'
  dialog.setAttribute('aria-labelledby', 'report-heading')
  dialog.innerHTML = `
    <h2 id="report-heading">${esc(t('Report issue'))}</h2>
    <p>${esc(t('This is exactly what will be sent. Paths and addresses are already removed.'))}</p>
    <pre class="report-preview">${esc(preview)}</pre>
    <div class="version-actions">
      <button type="button" class="btn sm" data-report-cancel>${esc(t('Cancel'))}</button>
      <button type="button" class="btn sm primary" data-report-send>${esc(t('Send report'))}</button>
    </div>`
  document.body.append(dialog)

  const sendBtn = dialog.querySelector<HTMLButtonElement>('[data-report-send]')!
  const cancelBtn = dialog.querySelector<HTMLButtonElement>('[data-report-cancel]')!
  cancelBtn.onclick = () => dialog.close()
  sendBtn.onclick = async () => {
    sendBtn.disabled = true
    cancelBtn.disabled = true
    try {
      const folio = await sendReport(config, kind, crashSummary, preview)
      dialog.close()
      setNotice(t('Report sent. Folio: {0}', folio))
      views.updateChrome()
    } catch (error) {
      sendBtn.disabled = false
      cancelBtn.disabled = false
      setNotice(error, true)
      views.updateChrome()
    }
  }
  dialog.addEventListener('close', () => dialog.remove(), { once: true })
  dialog.showModal()
  cancelBtn.focus()
}
