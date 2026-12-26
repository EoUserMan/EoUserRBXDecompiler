# EoUser RBX Decompiler

Ferramenta web para analisar arquivos de experiências Roblox que você criou ou tem autorização para examinar.

## Estado atual — versão 0.1

- Interface web em português, responsiva e com tema escuro.
- Identificação de Place ID a partir de um número ou link `roblox.com/games/...`.
- Leitura local de arquivos `.rbxlx` (XML).
- Prévia da hierarquia de instâncias.
- Identificação de Script, LocalScript e ModuleScript.
- Download individual de fontes Luau que estejam presentes no arquivo.

## Limitações importantes

- Um Place ID ou link público não fornece acesso aos scripts internos de uma experiência.
- Esta versão não extrai nem contorna proteções de jogos publicados.
- Arquivos binários `.rbxl` ainda não são suportados pelo leitor inicial.
- A análise acontece no navegador; os arquivos selecionados não são enviados a um servidor.
- Conteúdo ausente, protegido ou não incluído no arquivo original não pode ser reconstruído.

## Publicação

O workflow em `.github/workflows/pages.yml` publica o conteúdo deste repositório no GitHub Pages. Nas configurações do repositório, confirme que Pages está configurado para usar **GitHub Actions**.

Quando a publicação terminar, o endereço esperado será:

`https://eouserman.github.io/EoUserRBXDecompiler/`

## Uso responsável

Use a ferramenta somente em experiências próprias ou em projetos para os quais você tenha autorização de análise. Roblox é uma marca de seus respectivos proprietários; este projeto é independente.
