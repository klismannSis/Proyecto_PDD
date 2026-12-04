import { useEffect, useState } from 'react'
import { Check, CircleCheck, CircleX, FlaskConical } from 'lucide-react'
import { api, GRUPOS } from '../api.js'

function Selector({ valor, onChange }) {
  return (
    <div className="chips">
      {GRUPOS.map((g) => (
        <button type="button" key={g} className={`chip ${valor === g ? 'on' : ''}`} onClick={() => onChange(g)}>{g}</button>
      ))}
    </div>
  )
}

function Fila({ ok, titulo, detalle }) {
  return (
    <div className={`check ${ok ? 'pass' : 'fail'}`}>
      {ok ? <CircleCheck size={16} className="ok" /> : <CircleX size={16} className="no" />}
      <div><b>{titulo}</b><span>{detalle}</span></div>
    </div>
  )
}

export default function Compatibilidad({ hoy }) {
  const [m, setM] = useState(null)
  const [donante, setDonante] = useState('A+')
  const [receptor, setReceptor] = useState('O+')
  const [vence, setVence] = useState(() => {
    const d = new Date(); d.setDate(d.getDate() + 14)
    const p = (x) => String(x).padStart(2, '0')
    return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`
  })
  const [ev, setEv] = useState(null)
  const [error, setError] = useState('')

  useEffect(() => { api.matriz().then(setM).catch((e) => setError(e.message)) }, [])
  useEffect(() => {
    setError('')
    api.evaluar({ donante, receptor, vence, hoy: hoy || null }).then(setEv).catch((e) => setError(e.message))
  }, [donante, receptor, vence, hoy])

  return (
    <div className="grid g2" style={{ alignItems: 'start' }}>
      <div className="card">
        <h2>Matriz de compatibilidad de glóbulos rojos</h2>
        <p className="sub">Cada celda la calcula el backend llamando a las funciones verificadas. Haga clic en una celda para evaluarla.</p>
        {!m ? <div className="empty">Cargando…</div> : (
          <>
            <div className="axis" style={{ marginBottom: 4 }}>Receptor (paciente) →</div>
            <table className="matrix">
              <thead>
                <tr><th className="axis">Donante ↓</th>{m.grupos.map((g) => <th key={g}>{g}</th>)}</tr>
              </thead>
              <tbody>
                {m.filas.map((f) => (
                  <tr key={f.donante}>
                    <th>{f.donante}</th>
                    {f.receptores.map((ok, i) => (
                      <td key={i}>
                        <div
                          className={`cell ${ok ? 'y' : 'n'}`}
                          style={{ cursor: 'pointer', outline: donante === f.donante && receptor === m.grupos[i] ? '2px solid var(--ink)' : 'none' }}
                          onClick={() => { setDonante(f.donante); setReceptor(m.grupos[i]) }}
                          title={`${f.donante} → ${m.grupos[i]}`}
                        >{ok ? <Check size={16} /> : '·'}</div>
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
            <p className="note" style={{ marginTop: 14 }}>
              Se observan los lemas demostrados: la fila <b>O-</b> es toda verde (L1: donante universal),
              la columna <b>AB+</b> es toda verde (L2: receptor universal) y ninguna unidad Rh+ llega a un paciente Rh- (L3).
            </p>
          </>
        )}
      </div>

      <div className="card stack">
        <div>
          <h2><FlaskConical size={16} style={{ verticalAlign: -2 }} /> Simulador de reglas</h2>
          <p className="sub" style={{ marginBottom: 0 }}>Evalúe un caso puntual. Cada regla es una función con su propio contrato <code>ensures</code>.</p>
        </div>
        <div><label className="f">Unidad del donante</label><Selector valor={donante} onChange={setDonante} /></div>
        <div><label className="f">Paciente receptor</label><Selector valor={receptor} onChange={setReceptor} /></div>
        <div>
          <label className="f">Vencimiento de la unidad {ev && <span>(hoy: {ev.hoy})</span>}</label>
          <input className="input" type="date" value={vence} onChange={(e) => setVence(e.target.value)} />
        </div>
        {error && <div className="err">{error}</div>}
        {ev && (
          <div className="stack" style={{ gap: 8 }}>
            <Fila ok={ev.chequeo.abo} titulo="R1 · Compatibilidad ABO" detalle={`abo_compatible(${donante.replace(/[+-]/, '')}, ${receptor.replace(/[+-]/, '')})`} />
            <Fila ok={ev.chequeo.rh} titulo="R2 · Compatibilidad Rh" detalle={`rh_compatible(${donante.slice(-1)}, ${receptor.slice(-1)})`} />
            <Fila ok={ev.chequeo.vigente} titulo="R3 · Vigencia" detalle={`hoy (${ev.hoy}) < vence (${vence})`} />
            <div className={`result ${ev.chequeo.apta ? 'yes' : 'none'}`} style={{ padding: 14 }}>
              <b>R4 · {ev.chequeo.apta ? 'Transfusión segura' : 'Transfusión NO permitida'}</b>
              <div className="note">puede_transfundir() ⇔ R1 ∧ R2 ∧ R3 — demostrado para todas las combinaciones.</div>
            </div>
          </div>
        )}
      </div>
    </div>
  )
}
