# Nano Lua

## Parsing planning

### Fixed Lexemes in the Grammar

**Keywords**

`and`, `break`, `do`, `else`, `elseif`, `end`, 
`false`, `for`, `function`, `goto`, `if`, `in`, 
`local`, `nil`, `not`, `or`, `repeat`, `return`, 
`then`, `true`, `until`, `while`

**Tokens**

`+`, `-`, `*`, `/`, `%`, `^`, `#`, 
`&`, `~`, `|`, `<<`, `>>`, `//`, 
`==`, `~=`, `<=`, `>=`, `<`, `>`, `=`, 
`(`, `)`, `{`, `}`, `[`, `]`, `::`, 
`;`, `:`, `,`, `.`, `..`, `...`

### Other Lexemes
`Name`
`Numeral`
`LiteralString`

### Create Productions


- At max 1 look ahead. Because of Peekable
- Is a function.

**Examples**


- https://github.com/franko/luajit-lang-toolkit
    - https://github.com/franko/luajit-lang-toolkit/blob/master/lang/parser.lua
- https://github.com/rochus-keller/LjTools
    - https://github.com/rochus-keller/LjTools/blob/master/LuaParser.cpp
- https://github.com/mpeterv/luacheck/tree/master/src/luacheck
    - https://github.com/mpeterv/luacheck/blob/master/src/luacheck/parser.lua
