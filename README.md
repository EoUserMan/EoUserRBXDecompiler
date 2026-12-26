# EoUser RBX Decompiler

Ferramenta web independente para examinar arquivos de lugares e modelos Roblox que você criou ou tem autorização para analisar.

## Versão 0.4

- Interface web responsiva em português.
- Validação de um Place ID apenas como identificador; o ID não baixa o projeto.
- Leitura local de arquivos binários `.rbxl` e `.rbxm`.
- Leitura local de arquivos XML `.rbxlx` e `.rbxmx`.
- Inspeção da hierarquia, nomes, classes e propriedades que o leitor consegue interpretar.
- Localização de `Script`, `LocalScript` e `ModuleScript`.
- Download individual de cada fonte `Source` presente no arquivo.
- Exportação de todas as fontes encontradas em um ZIP, com manifesto e cópia da árvore JSON.
- Exportação da árvore de instâncias e propriedades para JSON.
- Download preservado do arquivo original com o nome `NomeDoJogo.<extensão>`.

A análise de projeto acontece localmente no navegador. O arquivo selecionado não é enviado para um servidor. O suporte binário usa o leitor de terceiros em `vendor/rbxBinaryParser.js`; formatos Roblox novos ou propriedades incomuns podem não ser reconhecidos.

## Motores de bytecode Luau

O painel de bytecode recebe **chunks brutos de bytecode** (`.luauc`, `.bin` ou `.luac`). Não é a etapa para enviar um arquivo `.rbxl`, `.rbxlx`, `.rbxm`, `.rbxmx` ou `.lua`.

| Motor | Situação |
|---|---|
| JTE | WebAssembly local. O projeto declara suporte a Lua 5.1–5.5, LuaJIT e Luau bytecode v3–14. |
| LuauCore | WebAssembly local, segundo motor independente. Seu parser atual reconhece versões Luau v3–8; o site executa esse comparador apenas nessa faixa. |
| LunaUX | API externa opcional. Só recebe bytecode quando a caixa de autorização está marcada. |
| LuauDecompiler / luauDec (C++) | Não distribuídos pelo site. Os repositórios consultados não trazem uma licença explícita compatível para redistribuição. |

O GitHub Actions compila JTE e LuauCore para WebAssembly em cada publicação do Pages e inclui as respectivas licenças junto aos arquivos gerados. A saída dos decompiladores é código reconstruído a partir do bytecode; comentários, nomes originais e outras informações que não foram preservadas na compilação podem estar ausentes.

### Diferença entre projeto e bytecode

- Um arquivo de projeto contém a hierarquia e propriedades que foram serializadas nele. Se um `Source` legível está presente, o site consegue exportá-lo; se estiver ausente ou protegido, o site não inventa nem recupera esse texto.
- Um Place ID identifica uma experiência, mas não fornece os arquivos do projeto nem scripts privados. Para analisar seu próprio projeto, exporte-o pelo Roblox Studio usando **File > Save to File / Download a Copy** e abra o arquivo na etapa 2.
- Bytecode é uma entrada separada. Para decompilá-lo, é necessário ter um arquivo bruto compatível; não basta renomear um projeto para `.luauc`.
- O site não tenta contornar permissões nem extrair conteúdo privado de experiências de terceiros.
- O site não converte o JSON exportado em um novo `.rbxl` jogável. O botão de baixar projeto preserva o arquivo original.

## Bibliotecas de terceiros

- Leitor binário: [MrSprinkleToes/rbxBinaryParser](https://github.com/MrSprinkleToes/rbxBinaryParser), licença MIT.
- Motor JTE: [jte/lua-decompiler](https://github.com/jte/lua-decompiler), licenças MIT/Apache-2.0.
- Motor LuauCore: [PumbaaDev/luau-decompiler](https://github.com/PumbaaDev/luau-decompiler), licença MIT.

As licenças originais são mantidas em `vendor/` no site publicado.

## Publicação

O workflow em `.github/workflows/pages.yml` valida o JavaScript, compila os motores WASM e publica o site no GitHub Pages. Nas configurações do repositório, mantenha Pages configurado para usar **GitHub Actions**.

Endereço: https://eouserman.github.io/EoUserRBXDecompiler/

## Uso responsável

Use a ferramenta somente em experiências próprias ou em projetos para os quais você tenha autorização de análise. Roblox é uma marca de seus respectivos proprietários; este projeto é independente.