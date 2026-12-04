// Cliente de la API del backend Rust.
async function pedir(ruta, opciones = {}) {
  const r = await fetch(ruta, {
    headers: { 'Content-Type': 'application/json' },
    ...opciones,
  })
  const datos = await r.json().catch(() => ({}))
  if (!r.ok) throw new Error(datos.error || `Error ${r.status}`)
  return datos
}

const qs = (hoy) => (hoy ? `?hoy=${encodeURIComponent(hoy)}` : '')

export const api = {
  salud: () => pedir('/api/salud'),
  unidades: (hoy) => pedir(`/api/unidades${qs(hoy)}`),
  crearUnidad: (u) => pedir('/api/unidades', { method: 'POST', body: JSON.stringify(u) }),
  transfundir: (s) => pedir('/api/transfusiones', { method: 'POST', body: JSON.stringify(s) }),
  historial: () => pedir('/api/transfusiones'),
  matriz: () => pedir('/api/matriz'),
  evaluar: (e) => pedir('/api/evaluar', { method: 'POST', body: JSON.stringify(e) }),
  pdd: () => pedir('/api/pdd'),
  reiniciar: () => pedir('/api/demo/reiniciar', { method: 'POST' }),
}

export const GRUPOS = ['O-', 'O+', 'A-', 'A+', 'B-', 'B+', 'AB-', 'AB+']
