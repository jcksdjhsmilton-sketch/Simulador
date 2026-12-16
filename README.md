# Simulador

Simulador de vida em planetas procedurais por seed. Rust + Godot 4.4 (Vulkan).

## Jogar
1. Baixe `Simulador-win64.zip` em **Releases**.
2. Extraia a pasta inteira (exe, pck e dll juntos).
3. Abra `Simulador.exe`.

Poco X7 (Mali-G615) no Winlator: dá para usar o driver PanVK, por exemplo https://github.com/JimVulkan/mali-panvk/releases

## Controles (padrão, tudo remapeável em **Controles** / **Teclas**)
- Botão esquerdo: usa a ferramenta (cria vida). Arrastar com o esquerdo também move (opção, bom para toque).
- Botão direito: arrastar move pelo planeta, clique remove a vida no ponto.
- Botão do meio (arrastar): inclina a câmera.
- Roda ou Q/E: zoom, até o chão. WASD: mover. Espaço: pausa. `[` `]`: velocidade. Z/X: ferramenta. P: painel do planeta. F5: salvar. Esc: menu.
- Botão **Planeta**: inclinação, lua, núcleo, nuvens, chuva e mutação.
- Tempo: pausa, 1x, 2x, 5x ou até 500x.
- Salva sozinho a cada 60 s e ao sair.
