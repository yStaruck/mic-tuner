# mic-tuner

Fundação de um **aplicativo para Windows que ajusta a entrada de áudio (microfone)** em tempo real, com baixa latência e baixo consumo.

> Status: planejamento. Contém documentação, presets de exemplo e um esqueleto Rust mínimo com DSP básico.

## Recursos planejados

- **Ganho** de entrada
- **Noise gate** (corta ruído de fundo quando você não fala)
- **Supressão de ruído** com RNNoise (`nnnoiseless`)
- **Equalizador** paramétrico
- **Compressor** (e limitador de segurança)
- **Presets** em JSON (`voz-clara`, `podcast`, `jogo-noturno`)
- **Medidor em tempo real** (pico/RMS)
- **Baixa latência** com WASAPI (modo compartilhado e exclusivo)

## Como funciona (resumo)

```
Microfone -> WASAPI (cpal) -> Ganho -> Gate -> RNNoise -> EQ -> Compressor -> Limitador -> Saída virtual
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

## Rodando o esqueleto

```bash
cargo run
cargo test
cargo fmt --check
cargo check
```

## Licença

MIT. Veja [LICENSE](LICENSE).
