# Próximos passos

Uma tarefa por dia, cada uma vira um commit pequeno. Use o Copilot/Claude Code, revise o diff e rode `cargo fmt --check && cargo check && cargo test`.

1. ✅ **Rampa de ganho**: `GainSmoother` em `dsp.rs` que interpola o ganho ao longo de ~10 ms, com teste.
2. ✅ **Limitar faixa do ganho**: função `clamp_gain_db` (-20 a +40 dB) com testes.
3. **Gate: modo "olhar à frente"**: documentar a ideia em `docs/DSP.md` e adicionar teste de que o começo da fala não é cortado.
4. ✅ **Biquad high-pass**: struct `Biquad` com coeficientes do cookbook (RBJ) e teste de resposta (atenua DC).
5. **Biquad peaking**: método `Biquad::peaking(freq, gain_db, q, sample_rate)` com teste de ganho no centro.
6. **Biquad shelves**: `lowshelf` e `highshelf` com testes.
7. **Cadeia de EQ**: `EqChain` que aplica uma lista de biquads em ordem.
8. **Compressor, parte 1**: detector de envelope (RMS ou pico) com ataque/release e teste com degrau.
9. **Compressor, parte 2**: curva de ganho (limiar, razão) e make-up; testar 4:1.
10. **Limitador**: teto fixo (ex.: -1 dBFS) com teste de que nenhum pico passa do teto.
11. **Parser de preset**: adicionar `serde`/`serde_json` e `src/preset.rs` com `struct Preset` lendo `presets/voz-clara.json`.
12. **Validação de preset**: rejeitar valores fora de faixa (ex.: `strength` fora de 0..1) com erros claros.
13. **Teste que carrega todos os presets**: `cargo test` falha se algum arquivo em `presets/` for inválido.
14. **Subcomando CLI `presets`**: listar nome e descrição dos presets encontrados.
15. **Gerador de sinais de teste**: `src/testsig.rs` (seno, ruído branco determinístico, degrau) usado nos testes.
16. **Listar dispositivos (cpal)**: subcomando `devices` que lista entradas e saídas (primeira dependência real).
17. **Passthrough**: capturar do microfone padrão e enviar à saída padrão, medindo o pico no terminal.
18. **Medidor no terminal**: barra ASCII em dBFS atualizada ~20 vezes por segundo.
19. **Documentar VB-Cable**: `docs/CONFIGURACAO-WINDOWS.md` com passos para usar o microfone tratado no Discord e no OBS.
20. **Badge de CI no README** e link para o roadmap.
