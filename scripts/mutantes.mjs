// Paso 5 del ciclo PDD: mutation testing de la especificación.
// Planta un bug por mutante en una copia temporal de verified/src/lib.rs
// y comprueba que Verus RECHACE cada copia. Un mutante que sobrevive
// significa que la especificación no restringe esa parte del código.
//
// Uso:  npm run mutantes        (o  node scripts/mutantes.mjs)
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { encontrarVerus, verificarArchivo, ahora } from './verus.mjs'

const ORIGINAL = 'verified/src/lib.rs'
const { mutantes } = JSON.parse(readFileSync('mutants/mutantes.json', 'utf8'))
const fuente = readFileSync(ORIGINAL, 'utf8').replace(/\r\n/g, '\n')
const verus = encontrarVerus()
const carpeta = path.join(tmpdir(), 'hemoproof-mutantes')
mkdirSync(carpeta, { recursive: true })

console.log('\n▶ Paso 0: el original debe verificar…')
const base = verificarArchivo(verus, ORIGINAL)
if (!base.ok) {
  process.stdout.write(base.salida)
  console.error('\n❌ El archivo original no verifica; corrija eso antes de probar mutantes.\n')
  process.exit(1)
}
console.log(`  ✓ original: ${base.verificados} verificados, 0 errores\n`)

const resultados = []
for (const m of mutantes) {
  const apariciones = fuente.split(m.buscar).length - 1
  if (apariciones !== 1) {
    console.log(`  ⚠ ${m.id}: el texto a reemplazar aparece ${apariciones} veces (debe ser 1)`)
    resultados.push({ ...m, resultado: 'no aplicable', detalle: `texto encontrado ${apariciones} veces` })
    continue
  }
  const archivo = path.join(carpeta, `${m.id}.rs`)
  writeFileSync(archivo, fuente.replace(m.buscar, m.reemplazar))
  const r = verificarArchivo(verus, archivo)
  const errorPrincipal = (r.salida.split('\n').find((l) => l.startsWith('error')) || '').trim()
  const rechazado = !r.ok
  console.log(`  ${rechazado ? '✓' : '✗'} ${m.id} [${m.requisito}] ${m.descripcion}`)
  console.log(`      → ${rechazado ? `RECHAZADO por Verus: ${errorPrincipal}` : 'SOBREVIVIÓ (la spec no detecta este bug)'}`)
  resultados.push({
    id: m.id, requisito: m.requisito, descripcion: m.descripcion,
    resultado: rechazado ? 'rechazado' : 'sobrevivió', detalle: errorPrincipal,
  })
}

const rechazados = resultados.filter((r) => r.resultado === 'rechazado').length
const salida = { fecha: ahora(), total: resultados.length, rechazados, mutantes: resultados }
writeFileSync('mutants/resultados.json', JSON.stringify(salida, null, 2) + '\n')

console.log(`\n${rechazados === resultados.length ? '✅' : '❌'} ${rechazados} de ${resultados.length} mutantes rechazados.`)
console.log('   Resultado guardado en mutants/resultados.json\n')
if (rechazados !== resultados.length) process.exit(1)
