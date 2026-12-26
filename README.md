# EoUser RBX Decompiler

Ferramenta web para examinar arquivos de experiências Roblox que você criou ou tem autorização para analisar.

## Versão 0.3

- Interface web responsiva em português.
- Identificação de Place ID a partir de um número ou link `roblox.com/games/...`.
- Leitura local de arquivos binários `.rbxl` com o leitor JavaScript incluído em `vendor/rbxBinaryParser.js`.
- Leitura local de arquivos XML `.rbxlx`.
- Exibição da hierarquia de instâncias e resumo por classe.
- Localização de Script, LocalScript e ModuleScript.
- Download individual das fontes Luau que realmente estão presentes no arquivo.
- Exportação da árvore lida para JSON.
- Para um arquivo de entrada binário `.rbxl`, o download preserva os bytes originais e usa o nome `NomeDoJogo.rbxl`. Para XML, mantém a extensão correta `.rbxlx`.


## Motor de bytecode Luau — v0.3

- Integração do motor JTE por WebAssembly, executado localmente em um Web Worker no navegador.
- Upload separado de arquivos de bytecode `.luauc` e `.bin`.
- O parser também verifica, quando presentes como bytes no objeto serializado, propriedades de bytecode associadas a scripts.
- Comparação opcional com a API LunaUX. O bytecode só é enviado ao serviço externo quando a caixa de autorização está marcada; por padrão, o processamento fica local.
- O workflow do GitHub Pages compila o JTE no deploy e inclui as licenças MIT/Apache do projeto na pasta gerada.

### Situação dos quatro motores pesquisados

| Motor | Situação no site |
|---|---|
| JTE | Integrado como WebAssembly local. |
| LunaUX | Integração opcional por API externa, com autorização explícita antes do envio. |
| LuauDecompiler (C++) | Não embutido: o repositório consultado não declara uma licença de redistribuição. |
| luauDec (C++) | Não embutido: o repositório consultado não declara uma licença de redistribuição. |

Os dois projetos C++ podem ser reavaliados quando houver uma licença explícita compatível ou autorização dos autores. Não copiamos nem distribuímos código/binários sem essa permissão.

### Limitações do bytecode

- Um arquivo `.rbxl/.rbxlx` normalmente fornece as fontes serializadas que o próprio arquivo contém. A existência de um script na hierarquia não significa que haja bytecode compilado salvo nele.
- O motor JTE trabalha com chunks de bytecode suportados; ele não baixa experiências por Place ID e não recupera scripts que não estejam presentes no arquivo.
- A saída da decompilação é uma reconstrução do código equivalente ao bytecode, não necessariamente a fonte original, nomes ou comentários.
- LunaUX é um serviço externo. Quando autorizado, o bytecode selecionado sai do navegador e é enviado a `lunaux-decompiler.dev`.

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
