# size_lru

Almacene en caché obxectos de tamaño variable segundo un orzamento en bytes. LHD, baseándose no intervalo de acceso máis recente e no historial de acertos, descarta con prioridade as entradas cun menor número esperado de acertos por byte.

O almacenamento de obxectos pode empregar a caché para gardar metadatos ou fragmentos de acceso frecuente. As claves da caché deben incluír a versión do obxecto e a posición do fragmento, para evitar ler contido antigo tras unha escritura que o substitúe.

## Uso

O código completo e executábel está dispoñible en [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Antes da eliminación, pódese ler o valor que vai ser retirado
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Eliminada key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // Escriba outra entrada para activar a eliminación
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parámetros de tamaño

O `size` de `set` indica o número de bytes ocupado polo propio valor. A caché engade automaticamente a cada rexistro un sobrecusto fixo de `ENTRY_OVERHEAD` (96 bytes) e inclúeo no orzamento.

Cando un único rexistro, incluído o sobrecusto, excede o orzamento, non se escribe. Se a clave xa existe, elimínase a entrada antiga e actívase a retroalimentación.

O orzamento só limita o total contabilizado das entradas. O espazo reservado polo contenedor, as tá

## Callback de eliminación

`OnRm` actívase antes de eliminar ou retirar un elemento; mediante `cache.peek(key)` pódese ler o valor a piques de ser eliminado. O callback só recibe unha referencia de soa lectura ao caché e non pode modificar o seu estado. As sobreescritas que caben sen desbordar o orzamento non activan o callback.

Cando non se precise un callback, utilícese `Lhd::new(max)`; o callback predeterminado `NoOnRm` non realiza ningunha acción adicional.

## Interfaz

- `Lhd::new(max)`: crea un caché cun orzamento de bytes especificado.
- `Lhd::with_on_rm(max, on_rm)`: crea un caché cun callback de eliminación.
- `get(&mut self, key)`: lê un valor e actualiza as estatísticas de acertos.
- `peek(&self, key)`: lê un valor sen actualizar as estatísticas de acertos.
- `set(&mut self, key, val, size)`: escribe ou actualiza unha entrada; se se supera o orzamento, elimínase algunha entrada.
- `rm(&mut self, key)`: elimina unha entrada pola clave.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)` e `is_empty(&self)`: permiten consultar ou axustar dinamicamente o orzamento de bytes (ao reducilos, elimínanse inmediatamente entradas segundo LHD e actívase `OnRm`), así como consultar o número de entradas e se o caché está baleiro.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: mostraxe multiplataforma de memoria libre (en Linux combina cgroup v2 e `/proc/meminfo`; en macOS le `host_statistics64`) e controlador de axuste adaptativo con limitación nos extremos superior e inferior, reparto equitativo por fragmentos e anti-rebote con histerese.
- `SizeLru`: interface xeral de caché, xa implementada tanto en `Lhd` como en `NoCache`.
- `NoCache`: caché de operación baleira, que permite desactivar a caché en código xenérico ou servir como referencia base.
- `ENTRY_OVERHEAD`: constante do sobrecusto fixo por rexistro.

## Deseño

- Separación entre metadatos quentes e carga fría. Ao realizar a eliminación por mostraxe, só se percorre o array de metadatos (16 bytes por entrada), o que reduce os fallos de liña de caché.
- O índice empaqueta un hash de 32 bits e un slot de 32 bits nun único `u64`; a clave só se garda na carga, evitando clonacións repetidas. A sondaxe lineal combínase con eliminacións por desprazamento posterior, sen acumulación de tumbas.
- A carga garda o valor hash da clave, de modo que ao eliminar ou mover a entrada final non sexa necesario reescanear a ruta do obxecto.
- No arranque en frío compártese unha táboa de densidade de so lectura. Cada categoría de idade asigna, segundo sexa necesario, arrays de acertos, eliminacións e densidade. A atenuación periódica só procesa as categorías activadas.
- Para cachés pequenas nómanse os candidatos mediante percorrido; para cachés grandes, mostraxe aleatoria, comparando como máximo 256 entradas. Pódese deter en canto se atope unha densidade nula. Ao ampliar unha entrada existente, retírase antes do

## Complexidade

Cando a distribución do hash é uniforme e a lonxitude das claves é fixa, o tempo esperado de consulta e eliminación é O(1). Cando unha escritura elimina e entradas, o tempo amortizado esperado é O(1 + e). As claves longas tamén incrementan o custo de cálculo do hash e de comparación; as devolucións de chamada, a destrución e as actualizacións estatísticas periódicas tamén afectan a latencia por operación.

A memoria ocupada polos arrays continuos e polos índices é proporcional ao número máximo histórico de entradas e conserva a capacidade despois das eliminacións. Cada array estatístico ocupa 16 KiB; cando están todos activados, cada instancia ocupa en total 672 KiB.

Depende de [fastrand](https://crates.io/crates/fastrand) para a mostraxe e de [ihash](https://crates.io/crates/ihash) para calcular o hash.

## Antecedentes

En 1966, László Bélády propuxo a política óptima de substitución de caché MIN/OPT: eliminar a entrada que se accederá máis tarde no futuro. Esta política require coñecer por adiantado as solicitudes futuras, polo que non se pode implementar directamente.

En 2018, Nathan Beckmann e outros publicaron en NSDI [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), no que modelan a substitución de caché como un problema de optimización que busca maximizar o número de acertos cunha memoria fixa. Estiman o número esperado de acertos a partir do historial de accesos e divídeno polo tamaño das entradas para obter a densidade de acertos, coa que se selecciona o obxecto a eliminar.
