# ARA 1147 · Diário de Saúde Bucal

[English](README.md) · **Português** · [Español](README.es.md)

![ARA 1147 demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1147 logo" width="96" align="left">

**Cada dente tem uma história — um mapa FDI violeta que mostra como os sintomas evoluem.**

O ARA 1147 é um diário por dente: registros com data, número FDI (11–48), sintoma e intensidade (0–10) viram evolução por dente (primeiro → último, máximo, tendência), alertas de piora e um sinal claro de 'procure um dentista' quando a intensidade chega a 7 ou surge inchaço/febre/trauma. Rust, só biblioteca padrão, tudo local.

<br clear="left">

![Print da interface](assets/print.png)

## O que faz

- **Mapa dental FDI** — os 32 dentes permanentes, numerados, toque para selecionar; o calor da demo destaca o dente 36.
- **Evolução por dente** — intensidade inicial vs última, máximo, registros e tendência (melhorando/estável/piorando).
- **Detecção de piora** — alta de ≥3 pontos ou intensidade ≥7 é apontada por dente.
- **Honestidade com sinais de alerta** — inchaço, febre ou trauma geram recomendação urgente.
- **Validação** — números FDI inválidos e intensidades fora de 0–10 são rejeitados, não adivinhados.
- **Página trilíngue** — EN padrão, seletor PT/ES, preferência salva.

![Gráfico gerado pelo agente](assets/grafico.svg)

## Exemplo real (demo determinística)

```console
$ ./bin/ara1147 demo
ARA 1147 Oral Health Diary — demo (fictional diary, 2026-12-17)
Entries: 8 · Teeth tracked: 3 · Max intensity: 7/10
Worsening: tooth 36 (4 -> 7)
Recommendations: see_dentist_promptly, tooth_36_worsening, keep_diary
```

Analise seus próprios dados de um arquivo JSON (veja `exemplo/diario.json`):

```console
./bin/ara1147 analyze exemplo/diario.json
```

## Como rodar

```console
./bin/ara1147 serve     # http://127.0.0.1:11470
./bin/ara1147 demo
./bin/ara1147 analyze exemplo/diario.json
./bin/ara1147 grafico assets/grafico.svg
make check
```

O inglês é o idioma padrão da interface; português e espanhol estão a um clique (seletor EN/PT/ES, preferência salva no navegador). A CLI aceita `--lang en|pt|es` onde imprime orientações.

## API

- `GET /` — interface web trilíngue (EN padrão, PT, ES)
- `GET /api/health` → `{"ok":true,"agente":"ara1147","porta":11470}`
- `GET /api/demo` — demo fictícia determinística em JSON
- `POST /api/analyze` — registros do diário em JSON → evolução por dente, pioras, recomendações

## Testes

Rode `make check`: executa toda a suíte (núcleo, health/demo HTTP, paridade do dicionário trilíngue — mesmas chaves em EN/PT/ES — e os três READMEs linkados), regenera o gráfico e compara byte a byte, e roda a demo e o arquivo de exemplo. Sem rede.

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1`, sem conta, sem telemetria, sem CDN e sem chamada externa. Seus registros nunca saem desta máquina; nada é guardado a menos que você salve o JSON.

## Limites honestos

Isto é um companheiro de organização/educação, **não é aconselhamento médico nem diagnóstico**. Não examina você, não lê radiografias e não substitui um dentista. **Dor, inchaço, febre, trauma, dente quebrado ou sangramento que não para: procure um dentista prontamente** (urgência se o inchaço se espalhar ou houver dificuldade para respirar/engolir). Os limiares aqui são heurísticas simples de reflexão, não regras clínicas.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
