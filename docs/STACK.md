# Stack

## Recomendação

**Rust + cpal + nnnoiseless, com UI em Tauri.**

| Peça | Escolha | Motivo |
|------|---------|--------|
| Linguagem | Rust | Sem GC: latência previsível no callback de áudio, segurança de memória |
| Áudio | `cpal` | Acesso a WASAPI (compartilhado e exclusivo), multiplataforma, leve |
| Supressão de ruído | `nnnoiseless` | Port em Rust puro do RNNoise: sem dependência de C, fácil de compilar |
| DSP | Código próprio (biquads, compressor) | Pequeno e controlável; evita crates grandes |
| Presets | `serde` + `serde_json` | Formato simples e versionável |
| UI | Tauri (WebView2) | Pouca RAM e instalador pequeno; UI em HTML/CSS/JS |
| Medidor | Atômicos + canal de eventos do Tauri | Sem locks no caminho do áudio |

## Alternativas consideradas

- **C#/.NET + NAudio**: bom e produtivo, mas GC pode causar pausas no áudio e o footprint de RAM é maior.
- **C++ + JUCE/RtAudio**: excelente para áudio, porém mais pesado de manter e menos seguro.
- **Electron**: descartado pelo consumo de RAM.

## Dependências planejadas

```toml
cpal = "0.15"
nnnoiseless = { version = "0.5", default-features = false }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
# tauri entra no marco da interface
```

Versões a confirmar quando cada marco começar. O esqueleto atual **não** usa dependências.

## Windows específico

- WASAPI modo compartilhado: simples e compatível; latência maior.
- WASAPI modo exclusivo: latência mínima, mas bloqueia o dispositivo para outros apps.
- Saída para outros apps via dispositivo virtual (VB-Cable ou similar), instalado pelo usuário.
- Futuro: Audio Processing Object (APO) para tratar o microfone no sistema inteiro, mas é complexo e fica fora do escopo inicial.

## Metas de desempenho

- Callback de áudio com menos de 30% do tempo do bloco.
- RAM em repouso abaixo de 60 MB (UI incluída).
- Zero alocações no callback (verificar com testes e revisão).
