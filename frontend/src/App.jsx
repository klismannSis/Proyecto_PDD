import { useEffect, useState } from 'react'
import {
  Droplet, LayoutDashboard, Syringe, CirclePlus, Grid3x3, History, ShieldCheck, CalendarDays, RefreshCw,
} from 'lucide-react'
import { api } from './api.js'
import Panel from './vistas/Panel.jsx'
import Transfusion from './vistas/Transfusion.jsx'
import Registro from './vistas/Registro.jsx'
import Compatibilidad from './vistas/Compatibilidad.jsx'
import Historial from './vistas/Historial.jsx'
import Evidencia from './vistas/Evidencia.jsx'

const VISTAS = [
  { id: 'panel', titulo: 'Inventario', icono: LayoutDashboard, desc: 'Estado del banco de sangre. La vigencia de cada unidad se calcula con la función verificada vigente().', C: Panel },
  { id: 'transfusion', titulo: 'Solicitar transfusión', icono: Syringe, desc: 'La unidad la elige seleccionar_unidad(), demostrada por Verus para cualquier inventario posible.', C: Transfusion },
  { id: 'registro', titulo: 'Registrar unidad', icono: CirclePlus, desc: 'Ingreso de nuevas bolsas de glóbulos rojos al inventario.', C: Registro },
  { id: 'matriz', titulo: 'Compatibilidad', icono: Grid3x3, desc: 'Matriz donante → receptor generada en vivo por las funciones verificadas abo_compatible() y rh_compatible().', C: Compatibilidad },
  { id: 'historial', titulo: 'Historial', icono: History, desc: 'Transfusiones registradas (cada bolsa se usa una sola vez: pieza T5).', C: Historial },
  { id: 'pdd', titulo: 'Evidencia PDD', icono: ShieldCheck, desc: 'El ciclo Proof-Driven Development completo: intención → especificación → prueba → mutantes → CI.', C: Evidencia },
]

export default function App() {
  const [vista, setVista] = useState('panel')
  const [hoySim, setHoySim] = useState('')
  const [hoyReal, setHoyReal] = useState('')
  const [version, setVersion] = useState(0) // fuerza recarga de vistas

  useEffect(() => {
    api.salud().then((s) => setHoyReal(s.hoy)).catch(() => {})
  }, [])

  const actual = VISTAS.find((v) => v.id === vista)
  const Vista = actual.C

  async function reiniciar() {
    if (!window.confirm('¿Reiniciar los datos de demostración? Se borran unidades y transfusiones.')) return
    await api.reiniciar()
    setVersion((v) => v + 1)
  }

  return (
    <div className="app">
      <aside className="side">
        <div className="brand">
          <div className="brand-mark"><Droplet size={20} fill="#fff" /></div>
          <div>
            <b>HemoProof</b>
            <span>Banco de sangre verificado</span>
          </div>
        </div>
        {VISTAS.map((v) => (
          <button key={v.id} className={`nav-btn ${vista === v.id ? 'on' : ''}`} onClick={() => setVista(v.id)}>
            <v.icono size={17} /> {v.titulo}
          </button>
        ))}
        <div className="side-foot">
          <div className="pill proof"><ShieldCheck size={12} /> Núcleo verificado con Verus</div>
          <div>Proof-Driven Development aplicado al flujo de transfusión de un banco de sangre.</div>
          <button className="nav-btn" style={{ marginTop: 10, padding: '8px 0' }} onClick={reiniciar}>
            <RefreshCw size={14} /> Reiniciar demo
          </button>
        </div>
      </aside>

      <main className="main">
        <div className="topbar">
          <div>
            <h1>{actual.titulo}</h1>
            <p>{actual.desc}</p>
          </div>
          <div className="clock" title="Pieza confiada T2: reloj del sistema. Puede simular otra fecha para la demostración.">
            <CalendarDays size={16} />
            <span>Hoy: <b className={hoySim ? 'sim' : ''}>{hoySim || hoyReal || '—'}</b>{hoySim && ' (simulada)'}</span>
            <input type="date" value={hoySim} onChange={(e) => setHoySim(e.target.value)} />
            {hoySim && <button className="btn ghost" style={{ padding: '5px 9px' }} onClick={() => setHoySim('')}>Real</button>}
          </div>
        </div>

        <Vista key={`${vista}-${version}`} hoy={hoySim} irA={setVista} />

        <div className="disclaimer">
          Prototipo académico · Datos ficticios · No usar para decisiones clínicas reales
        </div>
      </main>
    </div>
  )
}
