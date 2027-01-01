# Instalação

Escolha uma forma. Todas instalam o mesmo programa, `framely`.

## Arch Linux e derivados (AUR)

```bash
yay -S framely        # ou paru -S framely
```

O pacote compila o código da release, roda os testes (com `xvfb-run`) e instala o binário em `/usr/bin/framely`, o atalho do menu e os ícones. O índice de busca do AUR pode levar alguns minutos para listar uma versão nova.

## AppImage

Baixe `Framely-<versão>-x86_64.AppImage` da [página de releases](https://github.com/leoberbert/framely/releases/latest) e confira com `SHA256SUMS.txt`:

```bash
sha256sum -c --ignore-missing SHA256SUMS.txt
chmod +x Framely-<versão>-x86_64.AppImage
./Framely-<versão>-x86_64.AppImage
```

Para o ícone aparecer no menu e no dock (incluindo Niri), guarde o AppImage em uma pasta permanente e execute `./Framely-<versão>-x86_64.AppImage --install-desktop`. Isso instala o atalho e os ícones no perfil do usuário, sem root. Se mover o arquivo, execute de novo.

Sem FUSE disponível, use `./Framely-<versão>-x86_64.AppImage --appimage-extract-and-run` (também antes de `--install-desktop`). O atalho instalado já usa esse modo.

O AppImage usa as bibliotecas X11 e OpenGL do sistema (veja [Requisitos](#requisitos-no-linux)).

## Flatpak

Baixe `Framely-<versão>-x86_64.flatpak` da mesma página. O runtime vem do Flathub:

```bash
flatpak install --user flathub org.freedesktop.Platform//26.08
flatpak install --user Framely-<versão>-x86_64.flatpak
flatpak run io.github.leoberbert.framely
```

O Flatpak executa as ferramentas do desktop no host e, por isso, **não é isolado**. Leia [FLATPAK.md](FLATPAK.md) antes de instalar.

## Windows

Baixe `Framely-<versão>-windows-x64-portable.zip`, extraia e abra:

- `Framely-portatil.cmd` para guardar as preferências na pasta `dados`, ao lado do programa;
- `Framely.exe` para usar `%APPDATA%`.

O executável não é assinado; o Windows SmartScreen pode pedir confirmação.

## A partir do código

Requer Rust estável e Git.

```bash
git clone https://github.com/leoberbert/framely
cd framely
cargo build --release
./target/release/framely
```

Para instalar só para o seu usuário, com atalho e ícones:

```bash
install -Dm755 target/release/framely ~/.local/bin/framely
install -Dm644 packaging/framely.desktop -t ~/.local/share/applications
cp -r packaging/icons/hicolor ~/.local/share/icons/
```

## Requisitos no Linux

A janela usa o backend X11 do Macroquad; em sessões Wayland precisa de XWayland. Bibliotecas de execução: `libx11`, `libxi` e `libgl`/`libegl`, carregadas em tempo de execução.

Ferramentas opcionais (o pacote do AUR as lista como dependências opcionais):

| Função | Ferramenta |
| --- | --- |
| Área de transferência | `wl-clipboard` (Wayland) ou `xclip` (X11) |
| Captura no Wayland | serviço `org.gnome.Shell.Screenshot` (GNOME, niri), `grim` (wlroots), `spectacle` (KDE) ou `gnome-screenshot`; em X11 a captura é direta |
| Impressão | CUPS (`lp`, `lpstat`) |
| Gravador no Wayland | `wf-recorder` (niri, sway, Hyprland); KDE: `gst-plugin-pipewire` (sem `wf-recorder`) |
| Áudio do gravador | `parecord` e `pactl` (PulseAudio/PipeWire) |
| Som da captura | `canberra-gtk-play` ou `paplay` |
| Abrir pastas e links | `xdg-open` |
| Fontes do painel de texto | `fc-match`; Arial, Times New Roman e Courier New usam as fontes Liberation equivalentes |

## Atualizar e desinstalar

```bash
yay -Syu framely                                    # AUR
flatpak update io.github.leoberbert.framely         # Flatpak
```

```bash
sudo pacman -Rns framely                            # AUR
flatpak uninstall --user io.github.leoberbert.framely
rm ~/.local/bin/framely ~/.local/share/applications/framely.desktop   # instalação manual
```

As preferências ficam em `~/.config/framely` (no Flatpak, em `~/.var/app/io.github.leoberbert.framely`). Apague a pasta para zerar a configuração.
