import { invoke } from '@tauri-apps/api/core'
import type { Config, LogLine, ProcessStatus } from '../types'

export interface Crash {
  id: string
  /** Unsigned process status, or null when the OS supplied no exit code. */
  exitCode: number | null
  faultingModule: string | null
  likelyCause: string
  nextSteps: string[]
  confidence: 'likely' | 'unknown'
}

/** Payload of process-status. Only unsuccessful, uncancelled Play exits have a card. */
export interface DiagnosticStatus extends ProcessStatus {
  crash: Crash | null
}

/** process-log emits batches. source remains stdout, stderr or launcher. */
export interface DiagnosticLogLine extends LogLine {
  category: 'launcher' | 'game' | 'shaders'
  level: 'info' | 'warn' | 'error'
}

export function buildDiagnostics(config: Config, linesPerSource = 40): Promise<string> {
  return invoke<string>('build_diagnostics', { config, linesPerSource })
}

/** Call from Copy diagnostics or Copy report. Surface clipboard failures to the user. */
export async function copyDiagnostics(config: Config, linesPerSource = 40): Promise<void> {
  await navigator.clipboard.writeText(await buildDiagnostics(config, linesPerSource))
}

export function sendReport(config: Config, kind: 'manual' | 'crash' | 'auto', crash?: string, report?: string): Promise<string> {
  return invoke<string>('send_report', { config, kind, crash, report })
}

export function reportPreview(config: Config): Promise<string> {
  return invoke<string>('report_preview', { config })
}
