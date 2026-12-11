# mic-tuner

[![CI](https://github.com/yStaruck/mic-tuner/actions/workflows/ci.yml/badge.svg)](https://github.com/yStaruck/mic-tuner/actions/workflows/ci.yml)

Fundação de um **aplicativo para Windows que ajusta a entrada de áudio (microfone)** em tempo real, com baixa latência e baixo consumo.

> Status: em desenvolvimento (M1). O plano completo está em [docs/PLANO-V1.md](docs/PLANO-V1.md) e a fila diária em [docs/PROXIMOS-PASSOS.md](docs/PROXIMOS-PASSOS.md).

## Recursos planejados

- **Ganho** de entrada
- **Noise gate** (corta ruído de fundo quando você não fala)
- **Supressão de ruído** com RNNoise (`nnnoiseless`)
- **Equalizador** paramétrico
- **Compressor** (e limitador de segurança)
- **Presets** em JSON (`voz-clara`, `podcast`, `jogo-noturno`)
- **Medidor em tempo real** (pico/RMS)
- **Estúdio**: ouvir a própria voz (monitor) enquanto ajusta
- **Modificador de voz** (tom, robô, rádio)
- **Soundpad**: tocar MP3/WAV na entrada do microfone com atalho
- **Baixa latência** com WASAPI em modo compartilhado (meta de 30 a 45 ms ponta a ponta)

## Como funciona (resumo)

```
Microfone -> WASAPI (cpal) -> Ganho -> RNNoise -> Gate -> EQ -> Compressor -> Limitador -> Saída virtual
```

A saída precisa de um dispositivo de áudio virtual (por exemplo, VB-Cable) para que outros apps (Discord, OBS) usem o microfone tratado. Veja `docs/ARQUITETURA.md`.

## Documentação

| Documento | Conteúdo |
|-----------|----------|
| [docs/ARQUITETURA.md](docs/ARQUITETURA.md) | Pipeline de áudio (Mermaid), threads, latência |
| [docs/DSP.md](docs/DSP.md) | Cada etapa explicada de forma simples |
| [docs/STACK.md](docs/STACK.md) | Rust + cpal + nnnoiseless + Tauri |
| [ROADMAP.md](ROADMAP.md) | Marcos |
| [presets/](presets) | Presets de exemplo em JSON |
| [docs/PROXIMOS-PASSOS.md](docs/PROXIMOS-PASSOS.md) | Tarefas pequenas, uma por dia |

## Rodando

```bash
cargo run -p mic-tuner-cli
cargo test --workspace
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Licença

MIT. Veja [LICENSE](LICENSE).
