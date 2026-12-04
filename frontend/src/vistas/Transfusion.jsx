import { useState } from 'react'
import { ShieldCheck, CircleCheck, CircleX, Syringe, Lock } from 'lucide-react'
import { api, GRUPOS } from '../api.js'

function Marca({ v }) {
  return v ? <CircleCheck size={16} className="ok" /> : <CircleX size={16} className="no" />
}

function Check({ ok, titulo, regla }) {
  return (
    <div className={`check ${ok ? 'pass' : 'fail'}`}>
      <Marca v={ok} />
      <div><b>{titulo}</b><span>{regla}</span></div>
    </div>
  )
}

export default function Transfusion({ hoy }) {
  const [paciente, setPaciente] = useState('')
  const [grupo, setGrupo] = useState('A+')
  const [res, setRes] = useState(null)
  const [error, setError] = useState('')
  const [cargando, setCargando] = useState(false)

  async function solicitar(e) {
    e.preventDefault()
    setError('')
    if (!paciente.trim()) { setError('Ingrese el nombre o código del paciente.'); return }
    setCargando(true)
    try {
      setRes(await api.transfundir({ paciente, grupo, hoy: hoy || null }))
    } catch (err) {
      setError(err.message)
    } finally {
      setCargando(false)
    }
  }

  return (
    <div className="grid g-side">
      <form className="card stack" onSubmit={solicitar}>
        <div>
          <h2>Nueva solicitud</h2>
          <p className="sub" style={{ marginBottom: 0 }}>El sistema elige la bolsa; el personal no puede forzar una incompatible.</p>
        </div>
        <div>
          <label className="f">Paciente</label>
          <input className="input" placeholder="Ej. HC-20931 · Juan Pérez" value={paciente} onChange={(e) => setPaciente(e.target.value)} />
        </div>
        <div>
          <label className="f">Grupo sanguíneo del paciente</label>
          <div className="chips">
            {GRUPOS.map((g) => (
              <button type="button" key={g} className={`chip ${grupo === g ? 'on' : ''}`} onClick={() => setGrupo(g)}>{g}</button>
            ))}
          </div>
        </div>
        {error && <div className="err">{error}</div>}
        <button className="btn blood full" disabled={cargando}><Syringe size={16} /> {cargando ? 'Evaluando…' : 'Buscar unidad segura'}</button>
        <div className="proof-box">
          <div className="t"><Lock size={14} /> Contrato demostrado por Verus</div>
          <pre>{`pub fn seleccionar_unidad(inv, abo, rh, hoy)
  -> (r: Option<usize>)
  `}<span className="kw">ensures</span>{` seleccion_correcta(inv@, abo, rh, hoy, r)

Some(i) ⇒ inv[i] es segura ∧ vence primero
None    ⇒ ninguna unidad era segura`}</pre>
        </div>
      </form>

      <div className="stack">
        {!res && (
          <div className="card empty">
            <ShieldCheck size={30} style={{ color: 'var(--proof)' }} /><br />
            Elija el grupo del paciente y presione <b>Buscar unidad segura</b>.<br />
            Verá qué unidad se asigna y por qué las demás fueron descartadas.
          </div>
        )}

        {res && res.asignada && (
          <div className="result yes">
            <div className="row" style={{ justifyContent: 'space-between' }}>
              <div className="row">
                <span className="blood-tag big">{res.unidad.grupo}</span>
                <div>
                  <h3>Unidad {res.unidad.codigo} asignada</h3>
                  <div className="note">Paciente {res.transfusion.paciente} ({res.transfusion.grupo_paciente}) · vence {res.unidad.vence} · {res.unidad.volumen_ml} ml</div>
                </div>
              </div>
              <span className="pill proof"><ShieldCheck size={12} /> Verificado formalmente</span>
            </div>
            <div className="checks">
              <Check ok={res.chequeo.abo} titulo="ABO compatible" regla="R1 · abo_compatible()" />
              <Check ok={res.chequeo.rh} titulo="Rh compatible" regla="R2 · rh_compatible()" />
              <Check ok={res.chequeo.vigente} titulo="Vigente" regla="R3 · vigente()" />
            </div>
            <div className="proof-box"><div className="t"><ShieldCheck size={14} /> Garantía</div>{res.garantia}</div>
          </div>
        )}

        {res && !res.asignada && (
          <div className="result none">
            <h3>Sin unidad segura disponible</h3>
            <p className="note">{res.motivo} Se recomienda solicitar unidades a otro banco.</p>
            <div className="proof-box"><div className="t"><ShieldCheck size={14} /> Garantía</div>{res.garantia}</div>
          </div>
        )}

        {res && (
          <div className="card">
            <h2>Evaluación del inventario ({res.evaluacion.length} unidades disponibles)</h2>
            <p className="sub">Cada fila se evalúa con las funciones verificadas. Entre las aptas se elige la que vence primero (FEFO, regla R5).</p>
            <table>
              <thead><tr><th>Código</th><th>Grupo</th><th>Vence</th><th>ABO</th><th>Rh</th><th>Vigente</th><th>Resultado</th></tr></thead>
              <tbody>
                {res.evaluacion.map((e) => (
                  <tr key={e.id} className={e.elegida ? 'hl' : !e.chequeo.apta ? 'dim' : ''}>
                    <td className="mono">{e.codigo}</td>
                    <td><span className="blood-tag">{e.grupo}</span></td>
                    <td>{e.vence}</td>
                    <td><Marca v={e.chequeo.abo} /></td>
                    <td><Marca v={e.chequeo.rh} /></td>
                    <td><Marca v={e.chequeo.vigente} /></td>
                    <td>{e.elegida ? <span className="pill proof">Elegida (FEFO)</span> : e.chequeo.apta ? <span className="pill gray">Apta</span> : <span className="pill bad">Descartada</span>}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  )
}
