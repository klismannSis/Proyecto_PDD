// Paso 3/7 del ciclo PDD: verifica formalmente el núcleo con Verus.
// Uso:  npm run verificar        (o  node scripts/verificar.mjs)
import { writeFileSync } from 'node:fs'
import { encontrarVerus, verificarArchivo, versionVerus, ahora } from './verus.mjs'

const ARCHIVO = 'verified/src/lib.rs'
const verus = encontrarVerus()

console.log(`\n▶ Verificando ${ARCHIVO} con Verus (${verus})\n`)
const r = verificarArchivo(verus, ARCHIVO)
process.stdout.write(r.salida)

const resultado = {
  fecha: ahora(),
  comando: `verus --crate-type=lib ${ARCHIVO}`,
  version: versionVerus(verus),
  ok: r.ok,
  verificados: r.verificados,
  errores: r.errores ?? 'n/d',
}
writeFileSync('pdd/resultado_verus.json', JSON.stringify(resultado, null, 2) + '\n')

if (r.ok) {
  console.log(`\n✅ VERIFICADO: ${r.verificados} funciones/lemas demostrados, 0 errores.`)
  console.log('   Resultado guardado en pdd/resultado_verus.json\n')
} else {
  console.log(`\n❌ La verificación FALLÓ (${r.errores ?? '?'} errores). Revise la salida de arriba.\n`)
  process.exit(1)
}
