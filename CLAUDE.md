# mic-tuner — guia para sessões do Claude Code

App **desktop para Windows** (não é SaaS) em Rust que trata o microfone em tempo real:
volume sem estalos, supressão de ruído (RNNoise), "Estúdio" com monitor/EQ/compressor,
soundpad com atalhos globais e modificador de voz. Saída para outros apps via VB-Cable.

## Onde está tudo
- Plano completo (marcos M0–M6, threads, latência, presets v2, CI, licenças): `docs/PLANO-V1.md`
- Fila de tarefas diárias (uma por commit): `docs/PROXIMOS-PASSOS.md`
- Arquitetura e DSP explicados: `docs/ARQUITETURA.md`, `docs/DSP.md`, `docs/STACK.md` (corrigir conforme a tarefa 6)
- Código atual: workspace com `crates/core` (DSP puro: `dsp.rs` com ganho, GainSmoother, clamp, NoiseGate; `biquad.rs` com passa-altas; `meter.rs`) e `crates/cli` (`main.rs`)
- Presets de exemplo: `presets/*.json`

## Estado (10/12/2026)
- Branch `feat/dsp-ganho-e-filtro`, **PR #1 aberto** (tarefas 1, 2 e 4 feitas + plano). 13 testes passando.
- Próximas: **tarefa 5** (mesclar o PR #1 com *merge commit*, nunca squash) e **tarefa 6** (alinhar docs).
- Depois: M1 (workspace `crates/core` + `crates/cli`, cpal, passthrough, medidor).

## Regras
- O dono não é desenvolvedor experiente: responder em PT-BR, curto e simples.
- Uma tarefa por vez, citando o ID do plano (ex.: "M1.06"); cada commit passa em
  `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.
- Commits em inglês (Conventional Commits); corpo do PR em PT-BR.
- Código de tempo real: sem alocação, sem lock, sem `unwrap()` no callback de áudio.
- Não redistribuir o VB-Cable; não copiar código GPL.
