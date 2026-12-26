# EoUser RBX Decompiler

Decompilador e reconstruidor web de projetos Roblox que você criou ou tem autorização para analisar.

## Versão 0.5

- Interface web responsiva em português.
- Place ID é validado apenas como identificador; ele não baixa o conteúdo do jogo.
- Leitura local dos formatos binários `.rbxl` e `.rbxm`.
- Leitura local dos formatos XML `.rbxlx` e `.rbxmx`.
- Parser Roblox tipado baseado nas bibliotecas `rbx_binary`, `rbx_xml` e `rbx_dom_weak` do projeto Rojo.
- Inspeção da hierarquia, nomes, classes e propriedades disponíveis no DOM serializado.
- Localização de `Script`, `LocalScript` e `ModuleScript` e exportação das fontes `Source` presentes.
- Exportação de fontes em ZIP, incluindo manifesto e árvore de propriedades em JSON.
- Exportação da árvore completa para JSON.
- Reconstrução de um novo arquivo binário `.rbxl` (lugar) ou `.rbxm` (modelo) a partir do DOM interpretado.
- Download separado do arquivo original, preservando seus bytes.

A leitura e a reconstrução dos arquivos de projeto acontecem localmente no navegador via WebAssembly. O novo arquivo binário é regravado pelo serializador; não é uma cópia byte a byte. Propriedades ou tipos de dados mais novos que a base de reflexão da biblioteca podem precisar de atualização.

## Motores de bytecode Luau

O painel de bytecode recebe **chunks brutos de bytecode** (`.luauc`, `.bin` ou `.luac`). Não é a etapa para enviar um arquivo `.rbxl`, `.rbxlx`, `.rbxm`, `.rbxmx` ou `.lua`.

| Motor | Situação |
|---|---|
| JTE | WebAssembly local. Suporte declarado a Lua 5.1–5.5, LuaJIT e Luau bytecode v3–14. |
| LuauCore | Segundo motor WebAssembly local. O comparador é executado para Luau v3–8. |
| LunaUX | API externa opcional. Só recebe bytecode quando a caixa de autorização está marcada. |
| LuauDecompiler / luauDec (C++) | Não distribuídos pelo site porque os repositórios consultados não tinham licença explícita compatível para redistribuição. |

Os dois motores locais processam o mesmo bytecode em paralelo quando as versões são compatíveis. O resultado é código reconstruído a partir do bytecode; comentários, nomes originais e outras informações que não sobreviveram à compilação podem estar ausentes.

## Diferença entre projeto e bytecode

- Um arquivo de projeto contém a hierarquia e propriedades serializadas nele. Se uma fonte `Source` está presente e legível, o site consegue exportá-la; se está ausente ou protegida, o site não inventa nem recupera esse texto.
- Um Place ID identifica uma experiência, mas não fornece os arquivos do projeto nem scripts privados. Para analisar seu próprio projeto, exporte-o pelo Roblox Studio usando **File > Save to File / Download a Copy** e abra o arquivo na etapa 2.
- Bytecode é uma entrada separada. Para decompilá-lo, é necessário ter um arquivo bruto compatível; renomear um projeto para `.luauc` não o transforma em bytecode.
- O site não tenta contornar permissões nem extrair conteúdo privado de experiências de terceiros.
- A reconstrução gera um novo arquivo binário do DOM e de suas propriedades interpretadas. O botão de baixar original preserva o arquivo recebido.

## Bibliotecas de terceiros

- [Rojo rbx-dom](https://github.com/rojo-rbx/rbx-dom): `rbx_binary`, `rbx_xml`, `rbx_dom_weak` e base de reflexão; licença MIT. A cópia da licença está em `vendor/pumbaa/LICENSE-RBX-DOM-MIT` no pacote publicado.
- [JTE Lua Decompiler](https://github.com/jte/lua-decompiler): WebAssembly; licenças MIT/Apache-2.0.
- [PumbaaDev Luau Decompiler](https://github.com/PumbaaDev/luau-decompiler): WebAssembly; licença MIT.

## Publicação

O workflow em `.github/workflows/pages.yml` verifica o JavaScript da página e do worker, compila os motores e o leitor de projetos para WebAssembly, remove o cache de compilação e publica o GitHub Pages.

Endereço: https://eouserman.github.io/EoUserRBXDecompiler/

## Uso responsável

Use a ferramenta somente em experiências próprias ou em projetos para os quais você tenha autorização de análise. Roblox é uma marca de seus respectivos proprietários; este projeto é independente.