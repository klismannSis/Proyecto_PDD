import { useState } from 'react'
import { CirclePlus, CircleCheck } from 'lucide-react'
import { api, GRUPOS } from '../api.js'

function enDias(n) {
  const d = new Date()
  d.setDate(d.getDate() + n)
  const p = (x) => String(x).padStart(2, '0')
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`
}

export default function Registro() {
  const [grupo, setGrupo] = useState('O-')
  const [vence, setVence] = useState(enDias(35))
  const [volumen, setVolumen] = useState(450)
  const [donante, setDonante] = useState('')
  const [error, setError] = useState('')
  const [creadas, setCreadas] = useState([])

  async function guardar(e) {
    e.preventDefault()
    setError('')
    try {
      const u = await api.crearUnidad({ grupo, vence, volumen_ml: Number(volumen), donante })
      setCreadas((c) => [u, ...c])
      setDonante('')
    } catch (err) {
      setError(err.message)
    }
  }

  return (
    <div className="grid g-side">
      <form className="card stack" onSubmit={guardar}>
        <div>
          <h2>Ingreso de unidad</h2>
          <p className="sub" style={{ marginBottom: 0 }}>Glóbulos rojos empaquetados. El backend valida el texto antes de convertirlo a los tipos verificados (pieza T1).</p>
        </div>
        <div>
          <label className="f">Grupo sanguíneo</label>
          <div className="chips">
            {GRUPOS.map((g) => (
              <button type="button" key={g} className={`chip ${grupo === g ? 'on' : ''}`} onClick={() => setGrupo(g)}>{g}</button>
            ))}
          </div>
        </div>
        <div className="grid g2">
          <div>
            <label className="f">Fecha de vencimiento</label>
            <input className="input" type="date" value={vence} onChange={(e) => setVence(e.target.value)} required />
          </div>
          <div>
            <label className="f">Volumen (ml)</label>
            <input className="input" type="number" min="100" max="600" value={volumen} onChange={(e) => setVolumen(e.target.value)} />
          </div>
        </div>
        <div>
          <label className="f">Donante (código)</label>
          <input className="input" placeholder="Ej. Donante 015" value={donante} onChange={(e) => setDonante(e.target.value)} />
        </div>
        <div className="row">
          {[7, 21, 35, 42].map((d) => (
            <button type="button" key={d} className="btn ghost" style={{ padding: '6px 10px', fontSize: 12.5 }} onClick={() => setVence(enDias(d))}>+{d} días</button>
          ))}
        </div>
        {error && <div className="err">{error}</div>}
        <button className="btn blood full"><CirclePlus size={16} /> Registrar unidad</button>
      </form>

      <div className="card">
        <h2>Registradas en esta sesión</h2>
        <p className="sub">Aparecen de inmediato en el inventario y en la selección de transfusiones.</p>
        {creadas.length === 0 ? (
          <div className="empty">Aún no registró unidades.</div>
        ) : (
          <table>
            <thead><tr><th>Código</th><th>Grupo</th><th>Vence</th><th>Volumen</th><th>Donante</th><th></th></tr></thead>
            <tbody>
              {creadas.map((u) => (
                <tr key={u.id}>
                  <td className="mono">{u.codigo}</td>
                  <td><span className="blood-tag">{u.grupo}</span></td>
                  <td>{u.vence}</td>
                  <td>{u.volumen_ml} ml</td>
                  <td>{u.donante || '—'}</td>
                  <td><CircleCheck size={16} className="ok" /></td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  )
}
