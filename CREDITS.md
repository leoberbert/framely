# Créditos e proveniência

Nenhum arquivo do aplicativo original foi incorporado nesta compilação. A interface é desenhada com formas procedurais próprias; portanto, a frase obrigatória no início do README é um aviso de distribuição, não uma indicação de assets copiados.

- macroquad/miniquad — interface e renderização, licença MIT/Apache-2.0.
- `vendor/miniquad` — fontes do crate Miniquad 0.4.11, com licenças MIT e Apache-2.0 preservadas. Patches locais: invalidar bindings antes de `glDeleteTextures`, restringir reinicialização de display ao Android, proteger o texto do clipboard X11 com `Mutex` e não converter `EnterNotify` em clique; selecionado em `[patch.crates-io]`.
- `vendor/macroquad` — fontes do crate Macroquad 0.4.16, com licenças MIT e Apache-2.0 preservadas. Patch local: `src/text/atlas.rs` do commit upstream `8d602d3f` (crescimento indevido do atlas de fontes), ainda sem versão publicada; remover quando sair uma versão que o inclua. Selecionado em `[patch.crates-io]`.
- image — codificação e decodificação de imagens, licença MIT/Apache-2.0.
- serde / serde_json — relatório de autoteste, licença MIT/Apache-2.0.
- windows-sys — bindings oficiais da família Rust for Windows, licença MIT/Apache-2.0.
- `protocols/zkde-screencast-unstable-v1.xml` — protocolo de captura de tela do KDE Plasma (`plasma-wayland-protocols`, © 2020-2021 Aleix Pol Gonzalez), licença LGPL-2.1-or-later preservada no cabeçalho do arquivo. Usado só para gerar a ligação Wayland em tempo de compilação (`wayland-scanner`).
