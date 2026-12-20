# Simulador

Simulador de vida em planetas procedurais por seed. Rust + Godot 4.4 (Vulkan).

## Jogar
1. Baixe `Simulador-win64.zip` em **Releases**.
2. Extraia a pasta inteira (exe, pck e dll juntos).
3. Abra `Simulador.exe`.

Poco X7 (Mali-G615) no Winlator: dá para usar o driver PanVK, por exemplo https://github.com/JimVulkan/mali-panvk/releases

## Compilar (sem depender de Actions)

Windows:
```
.\build.ps1
```

Linux/macOS e também dentro do Git Bash no Windows:
```
./build.sh
```

Os dois fazem a mesma coisa: `cargo build --release`, juntam as DLLs com os arquivos do Godot numa pasta `dist`, exportam `Simulador.exe` e geram `Simulador-win64.zip`.
Precisa de `cargo` e do Godot 4.4 no PATH. Se o Godot tiver outro nome, passe em `GODOT`:
```
GODOT=/caminho/godot ./build.sh
```

## Controles (padrão, tudo remapeável em **Controles** / **Teclas**)
- Botão esquerdo: usa a ferramenta (cria vida). Arrastar com o esquerdo também move (opção, bom para toque).
- Botão direito: arrastar move pelo planeta, clique remove a vida no ponto.
- Botão do meio (arrastar): inclina a câmera.
- Roda ou Q/E: zoom, até o chão. WASD: mover. Espaço: pausa. `[` `]`: velocidade. Z/X: ferramenta. P: painel do planeta. F5: salvar. Esc: menu.
- Botão **Planeta**: inclinação, lua, núcleo, nuvens, chuva e mutação.
- Tempo: pausa, 1x, 2x, 5x ou até 500x.
- Salva sozinho a cada 60 s e ao sair.

## Mundo microscópico
- Entra pelo botão **Microscópio** (ou zoom máximo sobre o líquido).
- **Moléculas**: a célula come, cresce e divide. Toda divisão tem erro de cópia.
- **Organelas**: núcleo, parede, matriz, adesão, cloroplastos, mitocôndrias, flagelo, cílios,
  receptores de luz, vesículas e armazenamento de água. Endossimbiose: ao comer uma célula,
  às vezes ela não é digerida e vira uma organela nova.
- **Adesão**: duas células com Moléculas de Adesão se grudam e a colônia cresce.
- **20 células** = vira **animal** e vai para o planeta. Com cloroplasto antes disso, **15 células** = vira **planta**.
- **Listas grandes**: 18 traços (olho, locomoção, sistema nervoso, digestão, respiração, esqueleto,
  caule, raiz, fotossíntese e outros), cada um com 5 a 23 passos. Ganhar um passo deixa o próximo mais provável.
- **Meio de origem**: cada mundo microscópico sorteia um meio (água, ácido sulfúrico, amônia,
  metano ou salmoura). Traços de meio só evoluem em quem nasceu nele.
