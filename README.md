# EoUser RBX Decompiler

Ferramenta web para examinar arquivos de experiências Roblox que você criou ou tem autorização para analisar.

## Versão 0.2

- Interface web responsiva em português.
- Identificação de Place ID a partir de um número ou link `roblox.com/games/...`.
- Leitura local de arquivos binários `.rbxl` com o leitor JavaScript incluído em `vendor/rbxBinaryParser.js`.
- Leitura local de arquivos XML `.rbxlx`.
- Exibição da hierarquia de instâncias e resumo por classe.
- Localização de Script, LocalScript e ModuleScript.
- Download individual das fontes Luau que realmente estão presentes no arquivo.
- Exportação da árvore lida para JSON.
- Para um arquivo de entrada binário `.rbxl`, o download preserva os bytes originais e usa o nome `NomeDoJogo.rbxl`. Para XML, mantém a extensão correta `.rbxlx`.

## Limites importantes

- Colar somente um Place ID ou link público **não** dá acesso ao projeto completo, a scripts privados ou a conteúdo interno não publicado para download.
- O site não tenta contornar permissões nem extrair conteúdo privado de experiências de terceiros.
- O leitor binário é um parser de terceiros e pode não reconhecer variantes futuras do formato Roblox.
- O site analisa os dados que existem no arquivo fornecido. Fontes ausentes, protegidas ou não serializadas não podem ser recuperadas.
- Esta versão não converte XML `.rbxlx` em binário `.rbxl`. Não renomeia um XML para uma extensão binária inválida.
- A análise ocorre no navegador; os arquivos selecionados não são enviados a um servidor.

## Biblioteca de terceiros

O leitor binário vem de [MrSprinkleToes/rbxBinaryParser](https://github.com/MrSprinkleToes/rbxBinaryParser), distribuído sob licença MIT. A licença original está em `vendor/LICENSE-rbxBinaryParser.txt`.

## Publicação

O workflow em `.github/workflows/pages.yml` publica este repositório no GitHub Pages. Nas configurações do repositório, confirme que Pages está configurado para usar **GitHub Actions**.

Endereço esperado: `https://eouserman.github.io/EoUserRBXDecompiler/`

## Uso responsável

Use a ferramenta somente em experiências próprias ou em projetos para os quais você tenha autorização de análise. Roblox é uma marca de seus respectivos proprietários; este projeto é independente.
