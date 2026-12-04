// Utilidades compartidas para ejecutar Verus desde Node (Windows, Linux y macOS).
import { spawnSync } from 'node:child_process'
import { existsSync, readdirSync } from 'node:fs'
import path from 'node:path'

const esWindows = process.platform === 'win32'

/** Encuentra el ejecutable de Verus: variable VERUS, carpetas típicas o el PATH. */
export function encontrarVerus() {
  const candidatos = [
    process.env.VERUS,
    esWindows && 'C:\\verus\\verus.exe',
    esWindows && 'C:\\verus\\verus-x86-win\\verus.exe',
    !esWindows && path.join(process.env.HOME || '', 'verus', 'verus'),
    !esWindows && path.join(process.env.HOME || '', 'verus', 'verus-x86-linux', 'verus'),
  ].filter(Boolean)
  // También busca la carpeta descomprimida en Descargas (verus-<versión>-x86-win\verus-x86-win)
  const descargas = path.join(process.env.USERPROFILE || process.env.HOME || '', 'Downloads')
  if (existsSync(descargas)) {
    for (const d of readdirSync(descargas).filter((n) => n.startsWith('verus-')).sort().reverse()) {
      for (const sub of ['verus-x86-win', 'verus-x86-linux', '.']) {
        candidatos.push(path.join(descargas, d, sub, esWindows ? 'verus.exe' : 'verus'))
      }
    }
  }
  for (const c of candidatos) if (existsSync(c)) return c
  return esWindows ? 'verus.exe' : 'verus' // se intenta con el PATH
}

const sinColores = (s) => s.replace(/\x1b\[[0-9;]*m/g, '')

/** Verifica un archivo .rs como biblioteca. Devuelve { ok, verificados, errores, salida }. */
export function verificarArchivo(verus, archivo) {
  const r = spawnSync(verus, ['--crate-type=lib', archivo], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 })
  if (r.error) {
    throw new Error(`No se pudo ejecutar Verus (${verus}): ${r.error.message}\n` +
      `Instale Verus o indique su ruta, por ejemplo:  set VERUS=C:\\ruta\\verus.exe`)
  }
  const salida = sinColores(`${r.stdout || ''}${r.stderr || ''}`)
  const m = salida.match(/verification results::\s*(\d+)\s+verified,\s*(\d+)\s+errors?/)
  const verificados = m ? Number(m[1]) : 0
  const errores = m ? Number(m[2]) : null
  return { ok: r.status === 0 && errores === 0, codigo: r.status, verificados, errores, salida }
}

export function versionVerus(verus) {
  const r = spawnSync(verus, ['--version'], { encoding: 'utf8' })
  if (r.error) return 'desconocida'
  return sinColores(`${r.stdout || ''}${r.stderr || ''}`).split('\n').map((l) => l.trim()).filter(Boolean).slice(0, 2).join(' · ')
}

export const ahora = () => new Date().toLocaleString('es-PE', { dateStyle: 'medium', timeStyle: 'short' })
