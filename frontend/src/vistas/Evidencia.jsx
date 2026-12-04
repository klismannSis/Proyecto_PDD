import { useEffect, useState } from 'react'
import { ShieldCheck, Bug, Lock, TestTube, CircleCheck, CircleX, Clock, Terminal } from 'lucide-react'
import { api } from '../api.js'

const TIPO = {
  formal: { cls: 'proof', txt: 'Verificado formalmente', icon: ShieldCheck },
  lema: { cls: 'proof', txt: 'Lema demostrado', icon: ShieldCheck },
  test: { cls: 'gray', txt: 'Comprobado con tests', icon: TestTube },
  confiado: { cls: 'trust', txt: 'Confiado + test', icon: Lock },
}

function Pendiente({ comando }) {
  return (
    <div className="check" style={{ background: '#faf8f5' }}>
      <Clock size={16} style={{ color: 'var(--muted)' }} />
      <div><b>Aún no ejecutado en esta máquina</b><span>Ejecute <code>{comando}</code> en la raíz del proyecto y recargue.</span></div>
    </div>
  )
}

export default function Evidencia() {
  const [d, setD] = useState(null)
  const [error, setError] = useState('')
  useEffect(() => { api.pdd().then(setD).catch((e) => setError(e.message)) }, [])

  if (error) return <div className="err">{error}</div>
  if (!d) return <div className="empty">Cargando…</div>

  const t = d.trazabilidad || {}
  const mut = d.mutantes
  const ver = d.verificacion
  const reqs = t.requisitos || []
  const cuenta = (tipo) => reqs.filter((r) => r.tipo === tipo).length

  return (
    <div className="stack">
      <div className="card">
        <h2>Ciclo Proof-Driven Development aplicado</h2>
        <p className="sub">Los 7 pasos del flujo de PDD Kit (Microsoft Research). Cada paso dejó un artefacto en el repositorio.</p>
        <div className="cycle">
          {(t.ciclo || []).map((p) => (
            <div className="step" key={p.n}>
              <div className="n">{p.n}</div>
              <b>{p.titulo}</b>
              <span>{p.descripcion}</span>
              <code>{p.artefacto}</code>
            </div>
          ))}
        </div>
      </div>

      <div className="grid g3">
        <div className="card">
          <h2><ShieldCheck size={16} style={{ verticalAlign: -2, color: 'var(--proof)' }} /> Verificación Verus</h2>
          <p className="sub">Resultado de <code>npm run verificar</code></p>
          {ver ? (
            <div className="stack" style={{ gap: 8 }}>
              <div className={`check ${ver.ok ? 'pass' : 'fail'}`}>
                {ver.ok ? <CircleCheck size={16} className="ok" /> : <CircleX size={16} className="no" />}
                <div><b>{ver.verificados} verificados, {ver.errores} errores</b><span>{ver.fecha}</span></div>
              </div>
              <div className="note mono">{ver.version}</div>
            </div>
          ) : <Pendiente comando="npm run verificar" />}
        </div>

        <div className="card">
          <h2><Bug size={16} style={{ verticalAlign: -2, color: 'var(--blood)' }} /> Mutation testing</h2>
          <p className="sub">Bugs plantados a propósito: Verus debe rechazar cada uno.</p>
          {mut ? (
            <div className="stack" style={{ gap: 8 }}>
              <div className={`check ${mut.rechazados === mut.total ? 'pass' : 'fail'}`}>
                {mut.rechazados === mut.total ? <CircleCheck size={16} className="ok" /> : <CircleX size={16} className="no" />}
                <div><b>{mut.rechazados} de {mut.total} mutantes rechazados</b><span>{mut.rechazados === mut.total ? 'La especificación sí restringe el código: no es "vibe verification".' : 'Algún mutante sobrevivió: la spec es débil.'}</span></div>
              </div>
              <div className="note">{mut.fecha}</div>
            </div>
          ) : <Pendiente comando="npm run mutantes" />}
        </div>

        <div className="card">
          <h2><Terminal size={16} style={{ verticalAlign: -2 }} /> Composición de la evidencia</h2>
          <p className="sub">Cuánto está demostrado y cuánto se confía.</p>
          <div className="stack" style={{ gap: 8, fontSize: 13 }}>
            <div className="row" style={{ justifyContent: 'space-between' }}><span className="pill proof">Requisitos formales</span><b>{cuenta('formal')}</b></div>
            <div className="row" style={{ justifyContent: 'space-between' }}><span className="pill proof">Lemas de seguridad</span><b>{cuenta('lema')}</b></div>
            <div className="row" style={{ justifyContent: 'space-between' }}><span className="pill trust">Piezas confiadas (TCB)</span><b>{cuenta('confiado')}</b></div>
            <div className="row" style={{ justifyContent: 'space-between' }}><span className="pill gray">Solo tests</span><b>{cuenta('test')}</b></div>
          </div>
        </div>
      </div>

      {mut && (
        <div className="card">
          <h2>Mutantes</h2>
          <p className="sub">Cada mutante cambia una línea del código verificado. Si Verus lo acepta, la especificación tiene un hueco.</p>
          <table>
            <thead><tr><th>Id</th><th>Ataca</th><th>Bug plantado</th><th>Resultado</th></tr></thead>
            <tbody>
              {mut.mutantes.map((m) => (
                <tr key={m.id}>
                  <td className="mono">{m.id}</td>
                  <td><span className="pill dark">{m.requisito}</span></td>
                  <td>{m.descripcion}</td>
                  <td>{m.resultado === 'rechazado' ? <span className="pill proof"><CircleCheck size={12} /> Rechazado por Verus</span> : <span className="pill bad"><CircleX size={12} /> {m.resultado}</span>}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <div className="card">
        <h2>Matriz de trazabilidad: intención → evidencia</h2>
        <p className="sub">Cada requisito del documento de intención queda etiquetado como verificado formalmente o comprobado empíricamente, igual que en el pull request de PDD Kit.</p>
        <table>
          <thead><tr><th>Id</th><th>Requisito (intención aprobada)</th><th>Evidencia</th><th>Tipo</th></tr></thead>
          <tbody>
            {reqs.map((r) => {
              const T = TIPO[r.tipo] || TIPO.test
              return (
                <tr key={r.id}>
                  <td className="mono"><b>{r.id}</b></td>
                  <td>{r.intencion}</td>
                  <td className="mono" style={{ fontSize: 12 }}>{r.evidencia}</td>
                  <td><span className={`pill ${T.cls}`}><T.icon size={12} /> {T.txt}</span></td>
                </tr>
              )
            })}
          </tbody>
        </table>
      </div>
    </div>
  )
}
