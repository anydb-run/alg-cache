# tinylfu

Filtro de admisión por frecuencia de memoria constante TinyLFU, baseado nun esbozo mínimo de contaxe, nun filtro de Bloom de porteiro e nun amortecemento periódico por bisección, que intercepta o tráfico de escaneado único cunha sobrecarga de memoria extremadamente baixa e mellora a taxa de acerto da caché.

Compatible con entornos sen biblioteca estándar; o amortecemento por bisección e o borrado aceleranse mediante instrucións vectoriais de [fearless_simd](https://crates.io/crates/fearless_simd), o hash de chave bruto é proporcionado por [ihash](https://crates.io/crates/ihash) e non hai ningún código non seguro en todo o fluxo.

${ ./bench.md }

## Demo de uso

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inicializa o filtro para uns 1024 elementos activos.
  let mut filter = TinyLfu::new(1024);

  // Registra chaves quentes varias veces e chaves frías unha soa.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Consulta a estimación de frecuencia dun elemento.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Só se admite cando a frecuencia do candidato sexa estritamente superior á do elemento expulsado.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Registra e consulta por lotes chaves con hash precalculado.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Bisecta o esbozo mediante instrucións vectoriais e bora o filtro de porteiro.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Descrición da interface

- `TinyLfu::new`: deduce automaticamente a anchura do esbozo, a anchura en bits do porteiro e o limiar de bisección segundo a escala esperada de chaves quentes.
- `TinyLfu::with_params`: especifica explicitamente a anchura do esbozo, a anchura en bits do porteiro e o limiar de amortecemento; redondea automaticamente cara arriba á seguinte potencia de dous e manexa de forma segura valores cero ou parámetros extremadamente pequenos; cando a anchura en bits do porteiro sexa cero, omítise o filtrado por porteiro; cando o limiar sexa cero, desactívase a bisección automática.
- `record_hash`, `record_key`: rexistra unha visita e devolve a estimación actual de frecuencia despois da saturación.
- `record_batch`: rexistra por lotes chaves con hash precalculado; nos intervalos sen activar a xanela de amortecemento utilízase a ruta rápida entrelazada.
- `estimate_hash`, `estimate_key`: consulta a estimación actual de frecuencia dun elemento.
- `estimate_batch`: consulta por lotes, de forma entrelazada, as estimacións de frecuencia do prefixo solapado de dous fragmentos.
- `admit_hash`, `admit_key`: devolve verdadeiro cando a frecuencia do candidato sexa estritamente superior á do elemento a expulsar.
- `reset`: bisecta uniformemente os contadores do esbozo mediante instrucións vectoriais, bora o filtro de porteiro e bisecta a contaxe de mostraxe.
- `clear`: bora o esbozo, o filtro de porteiro e a contaxe de mostraxe.
- `memory_bytes`: devolve o número de bytes en memoria dinámica ocupados polos búferes do esbozo e do porteiro.

## Puntos de deseño

- A contaxe de frecuencia emprega contadores saturados de catro bits cun tope fixo de quince, o que evita que as chaves de alto tráfico monopolicen durante longos períodos e mantén un ocupación de memoria mínima.
- Dentro de cada bloco de oito bytes agrúpanse catro filas de contadores; unha consulta e actualización individual caen na mesma liña de caché, e presentase externamente un array de bytes continuo para facilitar a bisección vectorial.
- O filtro de porteiro intercepta as chaves que aparecen por primeira vez, evitando que os datos dun escaneado unical contamine o esbozo principal; bórrase simultaneamente na bisección.
- Por defecto actícase o rasgo `std` para detectar dinamicamente o conxunto de instrucións vectoriais; ao desactivar os rasgos por defecto, rétese a unha ruta escalar puramente segura, cunha compatibilidade total con entornos sen biblioteca estándar.
