import { useEffect, useState } from 'react'
import { ArrowRight } from 'lucide-react'
import { api } from '../api.js'

export default function Historial() {
  const [lista, setLista] = useState(null)
  const [error, setError] = useState('')

  useEffect(() => { api.historial().then(setLista).catch((e) => setError(e.message)) }, [])

  if (error) return <div className="err">{error}</div>
  if (!lista) return <div className="empty">Cargando…</div>

  return (
    <div className="card">
      <h2>Transfusiones registradas</h2>
      <p className="sub">La base de datos impide registrar dos veces la misma unidad (restricción UNIQUE + transacción todo-o-nada, pieza T5).</p>
      {lista.length === 0 ? (
        <div className="empty">Todavía no hay transfusiones. Vaya a <b>Solicitar transfusión</b>.</div>
      ) : (
        <table>
          <thead><tr><th>#</th><th>Fecha</th><th>Paciente</th><th>Unidad → Paciente</th><th>Código de la unidad</th></tr></thead>
          <tbody>
            {lista.map((t) => (
              <tr key={t.id}>
                <td>{t.id}</td>
                <td>{t.fecha}</td>
                <td>{t.paciente}</td>
                <td>
                  <div className="row" style={{ gap: 6 }}>
                    <span className="blood-tag">{t.grupo_unidad}</span>
                    <ArrowRight size={14} />
                    <span className="blood-tag">{t.grupo_paciente}</span>
                  </div>
                </td>
                <td className="mono">{t.codigo_unidad}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  )
}
