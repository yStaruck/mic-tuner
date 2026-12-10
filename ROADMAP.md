# Roadmap

## M0: Fundação (atual)

- [x] Documentação (arquitetura, DSP, stack)
- [x] Presets de exemplo
- [x] Esqueleto Rust com ganho e gate básicos
- [ ] CI com `cargo fmt --check` e `cargo check`

## M1: Captura e saída

- [ ] Listar dispositivos de entrada e saída (cpal)
- [ ] Capturar do microfone e reproduzir na saída (passthrough)
- [ ] Medir latência real e anotar em `docs/`

## M2: DSP básico

- [ ] Ganho com rampa suave
- [ ] Noise gate com ataque, release e histerese
- [ ] Medidor de pico/RMS em dBFS
- [ ] Testes unitários com sinais sintéticos

## M3: Ruído e EQ

- [ ] Integração com `nnnoiseless` (quadros de 480 amostras)
- [ ] Equalizador com biquads (high-pass, shelf, peaking)
- [ ] Controle de intensidade da supressão

## M4: Dinâmica

- [ ] Compressor com make-up gain
- [ ] Limitador de segurança

## M5: Presets

- [ ] Carregar e validar presets JSON
- [ ] Aplicar preset com transição suave
- [ ] Salvar presets do usuário

## M6: Interface (Tauri)

- [ ] Janela com medidor em tempo real
- [ ] Controles por etapa e seleção de dispositivos
- [ ] Ícone na bandeja e início automático opcional

## M7: Distribuição

- [ ] Instalador assinado
- [ ] Guia de configuração com dispositivo virtual
- [ ] Documentação de usuário em pt-BR

## Ideias futuras

- Modo exclusivo WASAPI
- APO para efeito em todo o sistema
- Detecção automática de ruído para ajuste do gate
