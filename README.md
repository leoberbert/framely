<div align="center">

<img src="packaging/icons/hicolor/256x256/apps/framely.png" alt="Framely" width="160">

# Framely

### Capture. Edite. Compartilhe.
**Captura, anotação e gravação de tela para Linux (X11 e Wayland) e Windows.**

[![CI](https://github.com/leoberbert/framely/actions/workflows/ci.yml/badge.svg)](https://github.com/leoberbert/framely/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/leoberbert/framely?label=Release&color=34D399&labelColor=11151D)](https://github.com/leoberbert/framely/releases/latest)
[![AUR](https://img.shields.io/aur/version/framely?cacheSeconds=3600&label=AUR&color=34D399&labelColor=11151D&logo=archlinux&logoColor=white)](https://aur.archlinux.org/packages/framely)
![Rust](https://img.shields.io/badge/Rust-Macroquad-DEA584?logo=rust&logoColor=white&labelColor=11151D)
![Linux](https://img.shields.io/badge/Linux-X11%20%7C%20Wayland-A4AFBF?logo=linux&logoColor=white&labelColor=11151D)
![Windows](https://img.shields.io/badge/Windows-10%2B-A4AFBF?logo=windows&logoColor=white&labelColor=11151D)
![License](https://img.shields.io/badge/Licen%C3%A7a-MIT-34D399?labelColor=11151D)

<sub>Sem telemetria · Sem root · Um binário Rust · Interface em português</sub>

</div>

---

<p align="center">
  <img src="docs/images/barra.png" alt="Barra inicial do Framely" width="820">
</p>

Uma barra compacta com tudo o que se espera de uma ferramenta de captura: escolha janela, região ou tela inteira, anote no editor e envie para onde quiser (editor, área de transferência, arquivo ou impressora).

Framely foi reconstruído de forma independente a partir de evidências funcionais do FastStone Capture 8.2. Nenhum arquivo visual, marca ou código do aplicativo de referência foi incorporado.

> [!NOTE]
> **Validado no Niri 26.04** (CachyOS, XWayland). Em X11 os testes rodam sob Xvfb no CI; GNOME, KDE, Hyprland e sway ainda não foram exercitados de ponta a ponta. Veja a [compatibilidade](#compatibilidade).

## Destaques

|  |  |
| --- | --- |
| 🎯 **Captura completa** | Tela inteira, desktop virtual, janela ativa, janela/objeto por clique, retângulo, mão livre, tamanho fixo, rolagem e repetição da última captura. |
| 🪟 **Seletor do compositor** | No Niri, os botões de janela usam o seletor por clique do próprio compositor; janelas translúcidas saem com o fundo visível. |
| ✏️ **Editor de imagens** | Desenho, formas, texto, numeração, pixelização, recorte, rotação, redimensionamento, borda, marca d'água, desfazer/refazer e abas. |
| 🔎 **Ferramentas de tela** | Lupa, conta-gotas, mira e régua sobre uma imagem congelada da tela. |
| 🎥 **Gravador** | AVI MJPEG com áudio opcional do microfone; em X11 e, pelo `wf-recorder`, no niri, sway e Hyprland. |
| 📦 **Pacotes** | AUR, AppImage, Flatpak e zip portátil para Windows, todos gerados e verificados pelo CI. |

## Instalação

**Arch Linux e derivados (AUR)**, compilado a partir do código da release:

```bash
yay -S framely        # ou paru -S framely
```

**AppImage, Flatpak e Windows** estão na [página de releases](https://github.com/leoberbert/framely/releases/latest), com `SHA256SUMS.txt`:

| Arquivo | Como usar |
| --- | --- |
| `Framely-<versão>-x86_64.AppImage` | `chmod +x` e execute; `--install-desktop` cria o atalho do menu e os ícones |
| `Framely-<versão>-x86_64.flatpak` | `flatpak install --user Framely-<versão>-x86_64.flatpak`; leia [FLATPAK.md](docs/FLATPAK.md) |
| `Framely-<versão>-windows-x64-portable.zip` | Extraia e abra `Framely-portatil.cmd` (preferências na pasta `dados`) ou `Framely.exe` |

Passo a passo, dependências, compilação a partir do código e desinstalação: **[docs/INSTALL.md](docs/INSTALL.md)**.

## Uso

- Use os ícones da barra para escolher janela, objeto, retângulo, região livre, tamanho fixo, rolagem, tela inteira ou o gravador. A última captura usada fica destacada.
- Em seleções, solte o botão para concluir; `Esc` cancela.
- Se definir atraso, a barra mostra a contagem enquanto continua interativa; `Esc` cancela a captura agendada, mesmo com outro aplicativo em foco.
- Escolha o destino no botão de saída e ajuste tema, cursor, atraso, borda e formato nas configurações. Atalhos globais podem ser ativados e editados ali: selecione a ação pelos controles `−`/`+`, digite `Ctrl+Shift+F11` (por exemplo) e clique **Aplicar**. Para remover um atalho em conflito, apague o campo e clique **Aplicar**.
- No campo **Modelo** das configurações, use `$Y-$M-$D_$H$N$S` para data e hora locais ou `ScreenShot#####` para sequência `ScreenShot00001`, `ScreenShot00002` etc. Campo vazio conserva o esquema antigo de nomes. Não use separadores de diretório no modelo.
- No editor, passe o mouse sobre os botões para ver os atalhos.

### No Linux

- **Niri:** os dois botões de janela ocultam a barra e abrem o seletor do compositor; clique na janela desejada ou pressione `Esc`. A seleção é da janela inteira, não de controles internos. Janelas translúcidas saem com o fundo visível quando estão inteiras na tela. Para recortar uma área qualquer, use **Capturar como aparece na tela…** no menu de saída.
- **Sessões Wayland:** a janela do Framely usa XWayland. Submenus da barra abrem na mesma coluna, com **Voltar** ou `Esc` para retornar.
- **Lupa, conta-gotas, mira e régua** congelam uma imagem da tela, abrem em tela cheia e medem sobre ela; `Esc` fecha.
- **Bandeja:** usa StatusNotifierItem (KDE, waybar, noctalia, GNOME com a extensão AppIndicator). Sem um host desse protocolo não há ícone e “fechar para a bandeja” apenas minimiza.
- Configurações em `$XDG_CONFIG_HOME/framely/settings.json` (no Flatpak, em `~/.var/app/io.github.leoberbert.framely/config/framely`).

## Compatibilidade

| Ambiente | Estado |
| --- | --- |
| **Niri** (Wayland) | ✅ captura de tela inteira, seletor de janela por clique, janelas translúcidas, editor, ferramentas de tela e gravador com `wf-recorder` (validado no 26.04, nativo e Flatpak) |
| **X11** | ✅ captura direta, lista de janelas e gravador; testes automatizados sob Xvfb, sem validação manual em X11 real |
| **GNOME / KDE Plasma** (Wayland) | ⚠️ captura por `org.gnome.Shell.Screenshot` ou `spectacle`; janela ativa sem IPC; não exercitados |
| **Hyprland / sway** | ⚠️ janela ativa por `hyprctl`/`swaymsg` e captura por `grim`; não exercitados |
| **Windows 10+** | ✅ build e testes no CI; interação visual exige validação manual |

No Wayland, o gravador usa o `wf-recorder` (compositores com wlr-screencopy); GNOME e KDE ainda não gravam. A captura rolável exige sessão X11. Atalhos globais no Wayland só funcionam com uma janela X11 em foco. Detalhes por função: [FEATURE_PARITY.md](FEATURE_PARITY.md).

## Pendências

**Linux**
- Lupa, conta-gotas, mira e régua só existem sobre imagem congelada; falta o modo ao vivo para X11 real.
- Captura rolável só em sessão X11; gravador no GNOME e KDE (Wayland) depende de PipeWire e do portal de screencast.
- Atalhos globais no Wayland (portal GlobalShortcuts) e lista de janelas fora de X11/niri/Hyprland/sway.
- Janela ativa em GNOME e KDE (sem IPC implementado); no niri a captura de janela também vai para a área de transferência.
- HiDPI, vários monitores e X11 puro sem teste; Hyprland e sway sem teste.
- Distribuição: `.deb`/`.rpm`, ícone embutido no `.exe` do Windows e assinatura do executável.

**Paridade com a referência**
- Janelas de configuração das ferramentas de tela, editor de vídeo, escaneamento (WIA), auto-ocultar da barra, testes em 150%/200% de DPI e com vários monitores.

Mais em [FEATURE_PARITY.md](FEATURE_PARITY.md), [PENDENCIAS_PARIDADE.md](PENDENCIAS_PARIDADE.md) e [ROADMAP.md](ROADMAP.md).

## Desenvolvimento

```bash
cargo fmt --check
cargo build --release
xvfb-run -a cargo test --release      # os testes do gravador precisam de um servidor X
```

`--self-test resultado.json` valida sem interação; `--screenshot imagem.png` e `--screenshot-settings imagem.png` geram imagens da barra e das configurações. CI, releases, Flatpak e AUR: [docs/ci-cd.md](docs/ci-cd.md). Leia [AGENTS.md](AGENTS.md), [ARCHITECTURE.md](ARCHITECTURE.md) e o [CHANGELOG](CHANGELOG.md) antes de contribuir.

---

<div align="center">

Licença MIT · Feito por [Leonardo Berbert](https://www.leoberbert.dev)

</div>
