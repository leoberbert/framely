# Changelog

## Em desenvolvimento

- Gravador de tela no KDE Plasma (Wayland): sem `wlr-screencopy`, o Framely pede ao próprio KWin os quadros da região (protocolo `zkde_screencast_unstable_v1`), sem janela de permissão, e o `gst-launch-1.0` (`gst-plugin-pipewire`) os entrega ao gravador. O `framely.desktop` declara o protocolo em `X-KDE-Wayland-Interfaces`, como o Spectacle, para versões do Plasma que o restrinjam. Só o KDE usa esse caminho, escolhido internamente; as demais sessões seguem como antes. Testado no KDE Plasma 6.8.

## 0.3.3 - 2026-12-23

- Texto: usar muitos tamanhos de fonte podia, ao acaso, multiplicar a memória das letras na placa de vídeo e até fechar o Framely. O espaço agora cresce só quando enche.

## 0.3.2 - 2026-12-23

- Captura rolável no Wayland. No niri, clique no botão de rolagem e depois na página: a janela inteira é capturada enquanto o conteúdo rola até o fim, a partir da posição atual. `Esc` ou `Espaço` interrompem e mantêm o que já foi capturado. **Rolar apenas uma área…**, no menu de saída, limita a captura a um retângulo; no sway e no Hyprland o botão abre essa seleção. Antes a função recusava sessões Wayland. No X11, a área também pode ser arrastada.
- Captura rolável: barra de título, cabeçalho e rodapé fixos e barra lateral aparecem uma vez só e não interrompem mais a junção; barras de rolagem e animações também não. Um botão flutuante sobre a página ainda se repete. Se nada rolar, o Framely avisa. No fim da página a captura termina sozinha e abre o destino.
- Editor: com zoom, a imagem não cobre mais a barra de título.
- Editor: ferramenta **Mão** (`Q`). Clique em um ponto para vê-lo em tamanho real e, de novo, para ampliar mais; o botão direito reduz; arraste para mover; `Shift`+clique mostra a imagem inteira. O ponteiro mostra uma lupa e, ao arrastar, uma mão.
- No niri, os botões de janela e de rolagem mostram a tela com a janela sob o cursor destacada em vermelho antes do clique. Na rolagem, arrastar escolhe só uma área. Se a posição das janelas não puder ser determinada, abre o seletor do compositor, como antes.
- Seleções de região (retângulo, mão livre, tamanho fixo e área de rolagem) aparecem em vermelho, e as dicas da barra estão todas em português.

## 0.3.1 - 2026-12-22

- Gravador de tela no Wayland: os quadros vêm do `wf-recorder` (niri, sway, Hyprland), inclusive pelo Flatpak. Antes a gravação recusava sessões Wayland.
- Áudio do gravador no Linux: `parecord` com latência de 20 ms; antes, trechos ainda em trânsito se perdiam na pausa e no fim (o áudio saía com metade da duração).

## 0.3.0 - 2026-12-22

Primeira versão publicada como Framely. As releases v0.2.0–v0.2.4 do ZashCapture foram removidas do GitHub; as seções abaixo desta mantêm o nome antigo.

- Projeto renomeado de ZashCapture para **Framely**: binário `framely`, configuração em `~/.config/framely`, identificador de janela/`app-id` `framely`, atalho `framely.desktop`, AppImage `Framely-<versão>-x86_64.AppImage`, variáveis `FRAMELY_*` e repositório `leoberbert/framely`.
- Novos pacotes: **AUR** (`yay -S framely`, compilado da tag com os testes) e **Flatpak** (`io.github.leoberbert.framely`). No Flatpak, captura no Wayland, seletor do niri, área de transferência, impressão e som rodam no host por `flatpak-spawn --host`; ver `docs/FLATPAK.md`.
- Releases passam a ser criadas por tag `vX.Y.Z`: o workflow valida versão, changelog e metadados, gera AppImage, Flatpak e zip do Windows com `SHA256SUMS.txt` e usa esta seção como notas. O workflow `Publish AUR` envia o PKGBUILD em seguida.
- Início com a sessão a partir do AppImage aponta para o arquivo `.AppImage`, não para o ponto de montagem temporário.
- Janela Sobre redesenhada: marca, versão, descrição, links clicáveis para o projeto (github.com/leoberbert/framely) e para o site do autor (www.leoberbert.dev), e botão Fechar. Também abre pelo menu Ajuda do editor.
- Visual "Graphite Emerald": superfícies em grafite neutro (#101216, #1B1E24, #20242B) e verde-esmeralda (#34D399) apenas em elementos interativos, ferramentas selecionadas e ações principais; o tema claro usa o mesmo tom neutro.
- Barra flutuante redesenhada: 410×66, logo em esmeralda, ícones em blocos de 34 px e destaque esmeralda na última captura usada. Ordem: abrir, janela, objeto, retângulo, mão livre, tamanho fixo, rolagem, tela cheia, gravação, saída e configurações.
- No Niri, a captura de janela translúcida sai com o fundo visível (sem quadriculado) quando a janela está inteira na tela; coberta ou fora dela, mantém a transparência.
- O menu de saída oferece **Capturar como aparece na tela…**, que abre a seleção retangular para preservar o fundo visível de janelas translúcidas.
- No Wayland, os submenus da barra abrem na mesma coluna, sem o retângulo vazio ao lado. A barra é ocultada antes de congelar a tela para seleção.
- No Niri, os dois botões de captura de janela ocultam a barra e abrem o seletor por clique do compositor. `Esc` cancela. O diálogo Sobre não menciona um sistema operacional exclusivo.
- Linux/X11: entrar com o ponteiro na barra recém-aberta deixa de gerar um clique falso que podia fechar o aplicativo imediatamente. O atalho do AppImage inicia sem depender de FUSE; o teste do pacote agora também exige que a inicialização normal permaneça aberta.
- AppImage: `--install-desktop` instala o ícone e o atalho de menu/dock no perfil do usuário, sem root; o CI verifica essa integração no pacote real. A release valida a regressão gráfica e os checksums antes de publicar a tag com AppImage e Windows portátil.
- UX: controles e títulos com melhor contraste e alvos maiores; configurações agrupadas em um painel central com ações explícitas; editor com comandos adaptados à largura disponível; ferramentas de tela com instruções, indicação de imagem congelada e botão para voltar à barra. Falhas ao copiar cores deixam de ser silenciosas.
- Corrigido descarte de texturas OpenGL no Miniquad: o cache mantinha identificadores apagados e podia deixar imagens novas sem pixels, incluindo o texto dos menus. Patch local do Miniquad 0.4.11 e regressão GPU com comparação de cores e crescimento do atlas.
- CI/CD: o CI agora também compila e testa no Windows e verifica o AppImage; o workflow manual `Release` valida a tag contra a versão do `Cargo.toml`, gera o AppImage (`packaging/build-appimage.sh`, verificado localmente com o autoteste) e o zip portátil do Windows, e publica a GitHub Release com `SHA256SUMS.txt`.

- Ícone do aplicativo (pico verde e vermelho sobre quadrado escuro): SVG e PNGs em `packaging/icons`, ícone da janela e da bandeja desenhados pelo mesmo código, `Icon=` no `.desktop`. CI no GitHub Actions (formatação, build e testes no Linux).
- Linux: janela ativa pelo IPC do compositor (niri, Hyprland, sway); editor e demais janelas redimensionáveis são remapeadas para o compositor ladrilhar em vez de flutuar fora da tela.

- Linux: lupa, conta-gotas, mira e régua implementadas sobre imagem congelada da tela, em tela cheia na janela principal (X11, Wayland e qualquer gerenciador); `Esc` fecha. Reaproveitam o modelo e os testes dos módulos Win32 (zoom, ticks, diálogo HSV, modos da mira); a régua ganhou `drag_rect` (com teste) para mover e redimensionar. Ícone de bandeja StatusNotifierItem com menu nativo do host. Modos automatizados: `--screenshot-tool magnifier|picker|crosshair|ruler` com `ZASHCAPTURE_TEST_POINTER=x,y` e `ZASHCAPTURE_TEST_CLICK=1`.

- Porte para Linux (X11/XWayland): camada `win_linux.rs` com geometria RandR, captura (X11 `GetImage` + cursor XFixes; Wayland por `org.gnome.Shell.Screenshot`, `grim`, `spectacle` ou `gnome-screenshot`), janela sem moldura/sobreposição/arrasto/redimensionamento, lista de janelas EWMH, teclado/ponteiro/roda sintética (XTest), atalhos globais (XGrabKey), área de transferência (`wl-copy`/`xclip`), impressão CUPS, início automático XDG, caminhos XDG, fontes via fontconfig e gravador com áudio via `parecord`. Lupa, conta-gotas, mira e régua, bandeja, gravador e captura rolável no Wayland ficam indisponíveis e informam isso. Verificado: `cargo test --release` (196 testes), `--self-test`, `--screenshot`, captura real em niri/XWayland e sobreposição em tela cheia. Windows não foi recompilado nesta sessão (sem alvo Windows no ambiente).

- Captura rolável real (costura tolerante a cursor e barra de rolagem), editor com abas, 10 menus, seleção retangular/elipse/livre, efeitos e diálogos; destinos e-mail, Office, FTP e impressora; barra com menus nativos, bandeja, arrastar/minimizar/fechar; janela Configurações; gravador AVI; lupa, conta-gotas, mira e régua.
- Correções: cliques perdidos por controle de acessibilidade sobreposto; botões da barra inertes; atalhos padrão trocados em relação ao programa real.
- Barra principal volta a ser movível pelo botão de arrastar; a posição é salva ao soltar. O arrasto segue o cursor quadro a quadro, sem laço modal interno (laço modal causava encerramento por reentrância do Macroquad).
- Janelas Configurações, caption, gravador e editor são sem moldura do sistema: a barra de título é desenhada pelo app com o mesmo layout da barra principal (minimizar e fechar), arrastável; o editor redimensiona pelas bordas. Continuam limitadas à área de trabalho do monitor mais próximo, inclusive ao reabrir. Régua, conta-gotas, lupa, mira e o aviso de rolagem seguem em GDI.
- Botão X: na barra ou no editor fecha para a bandeja quando a opção está ativa, senão encerra; em Configurações volta à barra; durante gravação, seleção e legenda é ignorado (use Parar).
- Aviso de atalhos indisponíveis na inicialização usa tom neutro em vez de vermelho.
- Ctrl+C e Ctrl+X no editor copiam de fato: o UI interno do Macroquad gravava texto vazio na área de transferência a cada quadro com Ctrl e C/X pressionados, apagando a imagem copiada no primeiro quadro (o botão Copiar não era afetado). Copiar e cortar por atalho agora rodam quando a tecla é solta. Verificado colando no Paint.
- "Capturar janela ativa" pela barra falhava com "Nenhuma janela ativa encontrada" quando o próprio ZashCapture estava em primeiro plano, que é o caso após qualquer clique na barra. Agora, nesse caso, captura a última janela externa que esteve em primeiro plano. Verificado com o Bloco de notas.
- A janela do conta-gotas (resultado) deixa de usar a moldura e as cores nativas do Windows: usa a faixa de título do app, tema escuro/claro e botões no estilo das demais telas; arrasta pela faixa, minimiza e fecha pelo ×.
- Menu da engrenagem: clicar em Aparência fechava o menu quando a barra estava encostada na borda direita da tela, porque a janela se deslocava ao abrir o submenu. Agora o submenu abre à esquerda nesse caso e o menu fica no lugar. Verificado: Clara e Escura trocam o tema.
- A barra saía da posição quando Configurações era aberta pelo menu da engrenagem: a posição salva passava a ser a da janela do menu, e a barra voltava deslocada ao fechar. Agora só a barra no tamanho normal tem a posição salva. Verificado: a barra volta a 1549,24 após OK.
- Captura de região mostra cursor em cruz; captura de janela mostra cursor de mão; ao sair da captura volta à seta.
- Editor abre centralizado na área de trabalho do monitor da barra, em vez de manter a posição anterior.
- Removidos os destinos Word, Excel, PowerPoint, Web (FTP) e e-mail, o menu Enviar da barra (com seus atalhos Alt+W, Alt+E, Alt+P e Alt+T), o botão E-mail e a aba FTP das Configurações (agora com 6 abas).
- Removido o aviso "Atalhos indisponíveis" ao abrir o app; um atalho que não pode ser registrado agora falha em silêncio.
- Editor: painel flutuante "Estilo do texto" (arrastável) ao usar a ferramenta Texto ou ao selecionar um texto: fonte (famílias instaladas no Windows), tamanho em px, negrito, itálico, sublinhado, alinhamento (esquerda, centro, direita, justificado) e cor. Alterações valem para o texto selecionado ou em digitação e para os próximos textos; duplo clique em um texto com a ferramenta Mover reabre a edição. Verificado no app com cliques reais.

- Conectado o registro de atalhos globais Win32 a preferências JSON, com editor visual e ativação; combinações inválidas ou duplicadas são rejeitadas.
- Validado disparo global fora de foco com configuração isolada e PNG real; eventos pendentes são descartados quando os atalhos são desativados. Registrados conflitos de `PrintScreen` com outros aplicativos na regressão.
- Alinhada ao manual da referência a remoção de atalhos conflitantes: campo vazio agora desregistra o atalho e persiste a remoção.
- Confrontado o manual do FastStone com sete atalhos padrão: região fixa agora usa `Ctrl+Shift+Alt+PrintScreen`; gravador e repetição deixam de reservar combinações não verificadas em instalações novas.
- Adicionado aviso persistente no painel para o atalho da ação selecionada quando o registro global encontra conflito, com teste dos sete padrões documentados.
- Corrigido tema escuro da barra: antes a renderização forçava cores claras mesmo com a preferência ativada.
- Salvamento automático e arquivo usado para impressão agora reservam o nome atomicamente; duas capturas simultâneas não sobrescrevem arquivos existentes.
- Preferências deixam de ser regravadas a cada quadro com o painel aberto; a opção “+ copiar” agora persiste ao alternar e erros de salvamento são exibidos.
- Adicionado modelo editável de nomes com os tokens de data e numeração documentados na referência; gravação sequencial atômica, validação de nomes Windows e compatibilidade com preferências antigas.
- Atraso de captura deixou de bloquear a interface; contagem visível na barra e cancelamento por Esc, inclusive fora de foco.
- Corrigida a identidade ZashCapture no título e na barra; atualizados os limites reais da arquitetura.

## 0.2.0 - 2026-11-30

- Restaurado o ponto de entrada Macroquad; o projeto voltou a compilar e executar.
- Conectadas captura de janela/objeto, região livre, tamanho fixo, clipboard, impressão e editor completo.
- Adicionadas configurações persistentes de tema, cursor, atraso, borda, formato e destino.
- Corrigido o diálogo de redimensionamento do editor, que antes encerrava com erro.
- Validada a compilação, 13 testes unitários, autoteste funcional e captura automatizada.

## 0.1.0 - 2026-11-30

- Criada a barra compacta com identidade ZashCapture.
- Implementadas capturas reais de tela inteira, janela e região retangular.
- Adicionados salvamento PNG, feedback, screenshot automatizado e autoteste.
- Documentada a análise estática do FastStone Capture 8.2 e toda lacuna conhecida.

