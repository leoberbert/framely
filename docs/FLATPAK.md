# Flatpak

O Flatpak do Framely é um **pacote de conveniência, não um sandbox**. Use o pacote do AUR ou o AppImage quando puder.

## Por que ele não é isolado

A captura e a gravação no Wayland, o seletor de janelas do niri, a área de transferência, a impressão e o som da captura dependem de ferramentas da sessão (`niri msg`, `gdbus` para `org.gnome.Shell.Screenshot`, `grim`, `spectacle`, `wf-recorder`, `wl-copy`, `xclip`, `lp`, `canberra-gtk-play`). Elas não existem no runtime e, mesmo que existissem, precisariam falar com o compositor do host. Por isso o manifesto concede `--talk-name=org.freedesktop.Flatpak` e o Framely roda essas ferramentas no host com `flatpak-spawn --host`. Essa permissão permite executar qualquer comando no host: o isolamento deixa de existir.

Arquivos trocados com essas ferramentas (a captura do niri, a imagem enviada à impressora, a imagem aberta no editor externo) passam por `$XDG_RUNTIME_DIR/app/io.github.leoberbert.framely`, a única pasta com o mesmo caminho dentro e fora do sandbox.

## O que ele concede

| Permissão | Motivo |
| --- | --- |
| `--socket=x11`, `--share=ipc`, `--device=dri` | a janela usa X11/XWayland com OpenGL |
| `--socket=wayland` | só para reconhecer uma sessão Wayland |
| `--socket=pulseaudio` | microfone do gravador (`parecord` e `pactl` do runtime) |
| `--filesystem=home` | salvar e abrir imagens; atalho de início com a sessão em `~/.config/autostart` |
| `--talk-name=org.freedesktop.Flatpak` | ferramentas do host, explicado acima |
| `--talk-name=org.kde.StatusNotifierWatcher`, `--own-name=org.kde.*` | ícone da bandeja |
| `--talk-name=org.freedesktop.FileManager1` | “mostrar na pasta” |

As preferências ficam em `~/.var/app/io.github.leoberbert.framely/config/framely`. O início com a sessão grava `Exec=flatpak run io.github.leoberbert.framely --minimized`.

## Compilar e instalar

```bash
flatpak install --user flathub org.freedesktop.Platform//26.08 org.freedesktop.Sdk//26.08 \
  org.freedesktop.Sdk.Extension.rust-stable//26.08
cd packaging/flatpak
flatpak-builder --user --force-clean --install --state-dir=/tmp/framely-state /tmp/framely-build \
  io.github.leoberbert.framely.yml
flatpak run io.github.leoberbert.framely
```

Use pastas de build fora do repositório: o manifesto copia o repositório inteiro como código-fonte. O build não tem rede; cada crate está listado com o checksum em `packaging/flatpak/cargo-sources.json`. Depois de mudar o `Cargo.lock`, regenere com `packaging/flatpak-sources.sh`.

## Evidência

Compilado, empacotado com `flatpak build-bundle`, instalado a partir do bundle e executado no Niri 26.04 (CachyOS), em 2026-12-22:

- `--self-test` passou nos três passos e `--screenshot` gerou a barra (410×66).
- Dentro do sandbox: `FLATPAK_ID` e a pasta de troca existem; `niri msg version`, `gdbus` (`org.gnome.Shell.Screenshot`), `niri msg action screenshot-window --path` na pasta de troca e `wl-copy` funcionaram pelo host.
- Clicar em **Tela inteira** na barra do Flatpak abriu o editor com a captura 1920×1080 da tela real.

Não exercitados no Flatpak: o seletor de janela por clique do niri (usa os mesmos comandos testados acima), GNOME, KDE, Hyprland e sway, impressão, gravador, bandeja e início com a sessão. O envio ao Flathub não foi feito: a permissão `org.freedesktop.Flatpak` costuma ser recusada pelos revisores.
