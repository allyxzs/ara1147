# ARA 1147 · Diario de Salud Bucal

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![ARA 1147 demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1147 logo" width="96" align="left">

**Cada diente tiene una historia — un mapa FDI violeta que muestra cómo evolucionan los síntomas.**

ARA 1147 es un diario por diente: registros con fecha, número FDI (11–48), síntoma e intensidad (0–10) se convierten en evolución por diente (primero → último, máximo, tendencia), alertas de empeoramiento y una señal clara de 'acude a un dentista' cuando la intensidad llega a 7 o aparece hinchazón/fiebre/trauma. Rust, solo biblioteca estándar, todo local.

<br clear="left">

![Captura de la interfaz](assets/print.png)

## Qué hace

- **Mapa dental FDI** — los 32 dientes permanentes, numerados, toca para seleccionar; el calor de la demo destaca el diente 36.
- **Evolución por diente** — intensidad inicial vs última, máximo, registros y tendencia (mejorando/estable/empeorando).
- **Detección de empeoramiento** — subida de ≥3 puntos o intensidad ≥7 se señala por diente.
- **Honestidad ante señales de alerta** — hinchazón, fiebre o trauma generan recomendación urgente.
- **Validación** — números FDI inválidos e intensidades fuera de 0–10 se rechazan, no se adivinan.
- **Página trilingüe** — EN predeterminado, selector PT/ES, preferencia guardada.

![Gráfico generado por el agente](assets/grafico.svg)

## Ejemplo real (demo determinista)

```console
$ ./bin/ara1147 demo
ARA 1147 Oral Health Diary — demo (fictional diary, 2026-12-17)
Entries: 8 · Teeth tracked: 3 · Max intensity: 7/10
Worsening: tooth 36 (4 -> 7)
Recommendations: see_dentist_promptly, tooth_36_worsening, keep_diary
```

Analiza tus propios datos desde un archivo JSON (ver `exemplo/diario.json`):

```console
./bin/ara1147 analyze exemplo/diario.json
```

## Cómo ejecutarlo

```console
./bin/ara1147 serve     # http://127.0.0.1:11470
./bin/ara1147 demo
./bin/ara1147 analyze exemplo/diario.json
./bin/ara1147 grafico assets/grafico.svg
make check
```

El inglés es el idioma predeterminado de la interfaz; portugués y español están a un clic (selector EN/PT/ES, preferencia guardada en el navegador). La CLI acepta `--lang en|pt|es` donde imprime orientaciones.

## API

- `GET /` — interfaz web trilingüe (EN predeterminado, PT, ES)
- `GET /api/health` → `{"ok":true,"agente":"ara1147","porta":11470}`
- `GET /api/demo` — demo ficticia determinista en JSON
- `POST /api/analyze` — registros del diario en JSON → evolución por diente, empeoramientos, recomendaciones

## Pruebas

Ejecuta `make check`: corre toda la suite (núcleo, health/demo HTTP, paridad del diccionario trilingüe — mismas claves en EN/PT/ES — y los tres README enlazados), regenera el gráfico y lo compara byte a byte, y ejecuta la demo y el archivo de ejemplo. Sin red.

## Privacidad

Local y privado por diseño: el servidor escucha solo en `127.0.0.1`, sin cuenta, sin telemetría, sin CDN y sin llamadas externas. Tus registros nunca salen de esta máquina; nada se guarda salvo que guardes el JSON tú mismo.

## Límites honestos

Esto es un compañero de organización/educación, **no es consejo médico ni un diagnóstico**. No puede examinarte, leer radiografías ni reemplazar a un dentista. **Dolor, hinchazón, fiebre, trauma, un diente roto o sangrado que no se detiene: acude pronto a un dentista** (urgencias si la hinchazón se extiende o cuesta respirar/tragar). Los umbrales aquí son heurísticas simples de reflexión, no reglas clínicas.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
