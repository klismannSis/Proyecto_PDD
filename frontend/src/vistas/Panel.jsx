import { useEffect, useState } from 'react'
import { Droplets, ShieldCheck, Clock, TriangleAlert } from 'lucide-react'
import { api, GRUPOS } from '../api.js'

function EstadoUnidad({ u }) {
  if (u.estado === 'transfundida') return <span className="pill gray">Transfundida</span>
  if (!u.vigente) return <span className="pill bad">Vencida</span>
  if (u.dias_restantes <= 3) return <span className="pill trust">Por vencer</span>
  return <span className="pill proof">Vigente</span>
}

export default function Panel({ hoy, irA }) {
  const [datos, setDatos] = useState(null)
  const [error, setError] = useState('')

  useEffect(() => {
    api.unidades(hoy).then(setDatos).catch((e) => setError(e.message))
  }, [hoy])

  if (error) return <div className="err">No se pudo conectar con el backend: {error}. ¿Está corriendo <code>cargo run -p backend</code>?</div>
  if (!datos) return <div className="empty">Cargando inventario…</div>

  const disp = datos.unidades.filter((u) => u.estado === 'disponible')
  const vigentes = disp.filter((u) => u.vigente)
  const porVencer = vigentes.filter((u) => u.dias_restantes <= 3)
  const vencidas = disp.filter((u) => !u.vigente)
  const porGrupo = Object.fromEntries(GRUPOS.map((g) => [g, vigentes.filter((u) => u.grupo === g).length]))

  return (
    <div className="stack">
      <div className="grid g4">
        <div className="card stat"><div className="k"><Droplets size={14} /> Unidades disponibles</div><div className="v">{disp.length}</div></div>
        <div className="card stat teal"><div className="k"><ShieldCheck size={14} /> Vigentes (aptas por fecha)</div><div className="v">{vigentes.length}</div></div>
        <div className="card stat amber"><div className="k"><Clock size={14} /> Vencen en ≤ 3 días</div><div className="v">{porVencer.length}</div></div>
        <div className="card stat red"><div className="k"><TriangleAlert size={14} /> Vencidas (bloqueadas)</div><div className="v">{vencidas.length}</div></div>
      </div>

      <div>
        <div className="section-title">Stock vigente por grupo</div>
        <div className="grid g4">
          {GRUPOS.map((g) => (
            <div className="card group-card" key={g}>
              <span className="blood-tag">{g}</span>
              <span className={`num ${porGrupo[g] === 0 ? 'zero' : ''}`}>{porGrupo[g]}</span>
            </div>
          ))}
        </div>
      </div>

      <div className="card">
        <div className="row" style={{ justifyContent: 'space-between' }}>
          <div>
            <h2>Unidades en el banco</h2>
            <p className="sub">Ordenadas por fecha de vencimiento. Una unidad que vence hoy ya no es apta (regla R3, decidida en el paso 1 del ciclo PDD).</p>
          </div>
          <button className="btn blood" onClick={() => irA('transfusion')}>Solicitar transfusión</button>
        </div>
        <table>
          <thead>
            <tr><th>Código</th><th>Grupo</th><th>Vence</th><th>Días restantes</th><th>Volumen</th><th>Donante</th><th>Estado</th></tr>
          </thead>
          <tbody>
            {datos.unidades.map((u) => (
              <tr key={u.id} className={u.estado !== 'disponible' ? 'dim' : ''}>
                <td className="mono">{u.codigo}</td>
                <td><span className="blood-tag">{u.grupo}</span></td>
                <td>{u.vence}</td>
                <td className="days">{u.dias_restantes > 0 ? `${u.dias_restantes} d` : u.dias_restantes === 0 ? 'hoy' : `hace ${-u.dias_restantes} d`}</td>
                <td>{u.volumen_ml} ml</td>
                <td>{u.donante || '—'}</td>
                <td><EstadoUnidad u={u} /></td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  )
}
