# CI, releases, Flatpak e AUR

## CI (`.github/workflows/ci.yml`)

A cada push na `main` e em pull requests:

| Job | O que faz |
|---|---|
| `linux` | `cargo fmt --check`, build release, testes e regressão gráfica com igualdade de pixels sob Xvfb |
| `windows` | build release e testes no Windows |
| `appimage` | build release, monta o AppImage, instala ícone/atalho em diretório temporário e roda o `--self-test` do pacote |

## Release (`.github/workflows/release.yml`)

Uma release é uma tag. Ao receber `vX.Y.Z` (ou `vX.Y.Z-rc.1`), o workflow:

1. `verify`: recusa a tag se ela for diferente da `version` do `Cargo.toml`, se o `CHANGELOG.md` não tiver a seção `## X.Y.Z` ou se o metainfo do Flatpak não tiver `<release version="X.Y.Z">`.
2. `linux`: `cargo fmt --check`, testes, regressão gráfica, build e `Framely-X.Y.Z-x86_64.AppImage`, com verificação da integração do desktop e autoteste do pacote (Ubuntu 22.04, glibc mais antiga).
3. `flatpak`: `Framely-X.Y.Z-x86_64.flatpak` a partir de `packaging/flatpak`, no contêiner `freedesktop-26.08` do Flathub (veja [FLATPAK.md](FLATPAK.md)).
4. `windows`: testes, build `x86_64-pc-windows-msvc` e `Framely-X.Y.Z-windows-x64-portable.zip` com `Framely.exe`, `Framely-portatil.cmd` (preferências na pasta `dados`), `LICENSE`, `README.md` e `CREDITS.md`.
5. `publish`: confere os checksums e cria a GitHub Release com os três pacotes, `SHA256SUMS.txt` e a seção do changelog como notas. Uma tag com hífen (`v0.4.0-rc.1`) vira pré-lançamento.

**Actions → Release → Run workflow** numa branch gera os mesmos artefatos e os anexa à execução, sem publicar nada: é a forma de testar o pipeline antes de criar a tag.

## AUR (`.github/workflows/aur.yml`)

Depois que o Release de uma tag estável termina com sucesso, o `Publish AUR`:

1. confere que a tag é igual à versão do `Cargo.toml`;
2. define `pkgver` e o `sha256sums` do tarball da tag em `packaging/arch/PKGBUILD`;
3. instala as dependências do PKGBUILD num contêiner `archlinux:base-devel`, roda `makepkg` (com `check()`, os testes sob `xvfb-run`) e gera o `.SRCINFO`;
4. envia `PKGBUILD` e `.SRCINFO` para `ssh://aur@aur.archlinux.org/framely.git`.

Ele precisa do segredo `AUR_SSH_KEY`: a chave privada cuja parte pública está na conta do mantenedor no AUR. Pré-lançamentos não vão para o AUR. Para republicar uma tag existente (por exemplo, depois de corrigir o PKGBUILD), rode o workflow à mão informando a tag.

Teste local, igual ao do workflow, com o código atual em vez da tag:

```bash
W=$(mktemp -d)
tar --exclude=./target --exclude=./dist --exclude=./.git --transform "s,^\.,framely-X.Y.Z," -czf "$W/framely-X.Y.Z.tar.gz" -C . .
cp packaging/arch/PKGBUILD "$W/" && sed -i 's|^source=.*|source=("framely-X.Y.Z.tar.gz")|' "$W/PKGBUILD"
docker run --rm -v "$W:/pkg" archlinux:base-devel bash -euc '
  pacman -Syu --noconfirm
  pacman -S --noconfirm --needed $(cd /pkg && source PKGBUILD && echo "${depends[@]} ${makedepends[@]} ${checkdepends[@]}")
  useradd -m builder && chown -R builder /pkg
  su builder -c "cd /pkg && makepkg -f --noconfirm"'
```

## Como lançar uma versão

1. No `Cargo.toml`, defina a nova `version` e rode `cargo build` para o `Cargo.lock` acompanhar. Se o `Cargo.lock` mudou, rode `packaging/flatpak-sources.sh`.
2. Em `packaging/flatpak/io.github.leoberbert.framely.metainfo.xml`, troque a linha `<release>` pela nova versão e data.
3. No `CHANGELOG.md`, renomeie `## Em desenvolvimento` para `## X.Y.Z - AAAA-MM-DD` e crie um `## Em desenvolvimento` vazio acima.
4. Faça o commit, envie para a `main` e espere o CI passar.
5. Crie e envie a tag:

   ```bash
   git tag -a vX.Y.Z -m "Framely X.Y.Z"
   git push origin vX.Y.Z
   ```

## Limites conhecidos

- O AppImage não embute X11 nem OpenGL: usa as bibliotecas do sistema (o Macroquad as carrega em tempo de execução).
- O Flatpak não é isolado (executa ferramentas no host) e não está no Flathub.
- O executável do Windows não é assinado e ainda não tem ícone embutido.
- Só x86_64; sem aarch64.
