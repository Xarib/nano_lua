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

All three of the examples use recursive decent. Generally these examples do not deviate much from the given [EBNF](https://www.lua.org/manual/5.4/manual.html#9) of the lua language. 
They adhere to the EBNF because it simplifies building the AST.

- https://github.com/franko/luajit-lang-toolkit
    - https://github.com/franko/luajit-lang-toolkit/blob/master/lang/parser.lua
- https://github.com/rochus-keller/LjTools
    - https://github.com/rochus-keller/LjTools/blob/master/LuaParser.cpp
- https://github.com/mpeterv/luacheck/tree/master/src/luacheck
    - https://github.com/mpeterv/luacheck/blob/master/src/luacheck/parser.lua

**Progress**
- [x] block
- [x] stat
- [x] attnamelist: inlined
- [x] attrib
- [x] retstat
- [x] label
- [x] funcname: inlined
- [x] varlist: different from EBNF
- [x] var: different from EBNF
- [x] explist
- [x] exp
- [x] prefixexp: different from EBNF
- [x] functioncall: different from EBNF
- [x] args: different from EBNF
- [x] functiondef
- [x] funcbody
- [x] parlist: inlined
- [x] tablconstructor
- [x] fieldlist: inlined
- [x] field: inlined
- [x] fieldsesp: inlined
- [x] binop
- [x] unop

**Expression**
```lua
-- assignment

foo = {}

function fn()
    return foo
end

foo[1], foo.a, fn().b, (fn()).c, (fn())['d'] = 1, 2, 3, 4, 5
(fn())[2 - 1] = 21
print(foo[1], foo.a, foo.b, foo.c, foo.d)
-- (thing) = "z" invalid syntax

a = {
    b = {
    },
    
    ["fn"] = function ()
        return a
    end,
    
    ["print"] = print
}

function fn_a()
    return a
end

a['b'][1] = 11
fn_a()['b'][2] = 12
(fn_a())['b'].c = 'abc'
print(a.b[1], a.b[2], a.b.c)

function a1()
    return function ()
        return function ()
            return a
        end
    end
end

a1()()().exmaple = "exmaple"
a1()()()["test"] = "test"
a1()()()["fn"]()["result1"] = "result1"
(a1()()())["fn"]()["result2"] = "result2"
print(a.exmaple, a.test, a.result1, a.result2)


b = nil
function b1()
    return b
end
--b1() = "a" invalid syntax
print(b)

-- function call

function p()
    return print
end

p()("Hello, p!")
p()("Hello, p!")

-- currying

function add(a)
    return function (b)
        return a + b
    end
end

print(add(1)(2))

function other(a)
    return function (b)
        return print(a, b)
    end
end
other("a")("b")

a.print("-")
a1()()()
a1()()().print("--")
a1()()()["print"]("---")
a1()()():print("----") -- unholy
; -- important or the next is treatet as fn args
(a1()()()).print("-----") -- valid synstax: attempt to call a nil value
; -- important or the next is treatet as fn args
(a1()()())["print"]("------") -- valid synstax: attempt to call a nil value

-- edge caseses

multi_print("a")("b")
multi_print"a""b"
multi_print{}"b"
multi_print"a"{}

getTable"a".a = true
getTable{}.a = true
```

### Error handling
**Lexing**

Notes:
- The lexer should only throw errors when there a issues within a lexeme. It must have no say whether the given input has syntax errors.
- Lexeme content validation is not implemented.
- Currently there are panics.
    - Single line string: When there is a newline.
    - Multi line string: When the delimiter is faulty or the ending delimiter is not found.

This is fixable but without [gen fn](https://github.com/rust-lang/rfcs/pull/3513) the implementaion would be a PITA + unreadable.
The following example is hard to implement:
```
s = [==
[content]==]
```
In this case the lexer should Create: Name("s"), Fix("="), Fix("["), Fix("=="), Fix("["), ...
When encountering `\n` the lexer must return Name("[") and Fix("==") simultaniously but `next()` only allows for one.

This should be implementable:
StringLiteral(&'a str) needs to be split into: 
- Fix(...) for " and ' 
- MultiLineStringDelim(level)
- StringContent(),

TODO 
- [x]: Lexeme content validation.
- [ ]: Split StringLiteral.
- [x]: Remove panics.

**Parsing**

TODO 
- [x]: Return result

### Implement Runtime
- [x]: Find motivation

Notes about the ParserVisitor
- There should be little logical coupling between the parser functions and the ParserVisitor.
- next() is usually called in the "next\_with" functions. There are some exceptions.
- Workings of a Runtime
    - Execute expressions
    - Maybe assign to expression / variable
    - Control flow
    - Keep in mind tables
    - Block can have returns. Top level cannot have returns for this implementation.
    - Exp: Operation to execute.
    - Statement: Unit to execute.
- Lua has sugar like 
    - "stat ::= function funcname funcbody" -> assign function to funcname
    - colon syntax above [3.4.12](https://www.lua.org/manual/5.4/manual.html#3.4.12)
