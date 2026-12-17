# Gramática de `scl_subset_v1` — BORRADOR (no aprobado)

**Estado:** aprobado explícitamente por el propietario el 2026-12-17 como contrato del parser local. El alcance se limita a este perfil; no afirma compatibilidad semántica Siemens ni habilita TIA o mutaciones. Cambiar la sintaxis después de congelarla exige una nueva versión del perfil.

**Alcance:** análisis sintáctico local y declaraciones/referencias reconocidas. No es validación semántica Siemens, no compila en TIA y no ejecuta código. `syntax_valid=true` solo significa que el parser aceptó la sintaxis reconocida.

## 1. Léxico

- Espacios: `' '`, `\t`, `\r`, `\n`. CRLF y LF se aceptan; no se normalizan para hashes ni rangos.
- Comentario de línea: `//` hasta fin de línea.
- Comentario de bloque: `(*` … `*)`, **anidable**. Sin cierre → `LEX_ERROR`.
- Identificador: `[A-Za-z_][A-Za-z0-9_]*`. Sin Unicode en identificadores (un carácter no ASCII → `LEX_ERROR`).
- Palabras clave (no distinguen mayúsculas en Siemens; este parser las reconoce en mayúsculas exactas): ver §5.
- Número: `[0-9]+` con parte fraccionaria opcional `\.[0-9]+`. Sin exponentes ni signos en el literal (el signo es operador unario).
- Cadena: `'…'` con escape `''` para comilla. Sin cierre → `LEX_ERROR`. El contenido es dato, no instrucción.
- Operadores: `:=  :  ;  ,  .  (  )  [  ]  +  -  *  /  =  <>  <  >  <=  >=`.
- Cualquier otro carácter → `LEX_ERROR` con rango en bytes UTF-8.

## 2. Gramática (notación EBNF)

```
program      = { block } ;
block        = function_block | function ;
function_block
             = "FUNCTION_BLOCK" ident
               { var_section | statement }
               "END_FUNCTION_BLOCK" [ ";" ] ;
function     = "FUNCTION" ident ":" ident
               { var_section | statement }
               "END_FUNCTION" [ ";" ] ;
var_section  = ( "VAR" | "VAR_INPUT" | "VAR_OUTPUT" | "VAR_IN_OUT" | "VAR_TEMP" )
               { decl_line } "END_VAR" [ ";" ] ;
decl_line    = ident { "," ident } ":" ident [ ":=" expr ] ";" ;
statement    = ";"
             | "IF" expr "THEN" stmt_list
               { "ELSIF" expr "THEN" stmt_list }
               [ "ELSE" stmt_list ] "END_IF" [ ";" ]
             | "RETURN" ";"
             | ident selectors ( ":=" expr | "(" [ expr { "," expr } ] ")" ) ";" ;
selectors    = { "." ident | "[" expr "]" } ;
stmt_list    = { statement } ;
expr         = unary { binop unary } ;   (* precedencia abajo *)
unary        = ( "-" | "NOT" ) unary | primary ;
primary      = ident selectors | number | string | "TRUE" | "FALSE"
             | "(" expr ")" ;
```

`FUNCTION` siempre requiere `: tipo_retorno`; el inicio y cierre de bloque
deben coincidir (`FUNCTION_BLOCK` con `END_FUNCTION_BLOCK`, `FUNCTION` con
`END_FUNCTION`). No se admiten cierres cruzados.

Las llamadas `ident(args)` solo se admiten como sentencias completas. No se
admiten como `primary`: por tanto `F(x);` se reconoce, pero `y := F(x);` da
`SYNTAX_ERROR`. Los argumentos de una llamada son expresiones, separados por
comas.

### Precedencia (de menor a mayor)

| Nivel | Operadores |
|---|---|
| 1 | `OR` |
| 2 | `XOR` |
| 3 | `AND` |
| 4 | `=  <>  <  >  <=  >=` |
| 5 | `+  -` |
| 6 | `*  /  MOD` |

Los operadores binarios se asocian a la izquierda en el parser; los unarios (`-`, `NOT`) son prefijos.

## 3. Límites (contrato, `src/limits.rs`)

| Límite | Valor | Resultado si se excede |
|---|---|---|
| Fuente | 256 KiB | `SOURCE_TOO_LARGE` (sin hash) |
| Líneas | 20 000 | `TOO_MANY_LINES` |
| Línea | 16 KiB | `LINE_TOO_LONG` |
| Profundidad (paréntesis, corchetes, comentarios anidados) | 128 | `NESTING_LIMIT` |
| Tiempo por llamada | 2 s | `TIME_LIMIT` (cooperativo) |

Un límite interrumpe el análisis: el resultado no se presenta como completo.

## 4. Qué se reporta y qué no

- **Reconocido y ejecutable en el subset:** declaraciones, asignaciones, llamadas, `IF/ELSIF/ELSE`, `RETURN`, expresiones.
- **Reconocido pero fuera del subset:** se marca `UNSUPPORTED_CONSTRUCT` (advertencia) y `complete=false`. No se ejecuta ni se descarta en silencio.
- **Error léxico/sintáctico:** diagnóstico con rango (salvo en EOF, que va sin rango) y `syntax_valid=false`. El `status` sigue siendo `OK`; `complete` describe cobertura, no validez de la fuente.

## 5. Palabras clave

Reconocidas por el léxico. Las marcadas *fuera del subset* generan `UNSUPPORTED_CONSTRUCT` si aparecen como sentencia o expresión.

- **En el subset:** `FUNCTION_BLOCK`, `END_FUNCTION_BLOCK`, `FUNCTION`, `END_FUNCTION`, `VAR`, `VAR_INPUT`, `VAR_OUTPUT`, `VAR_IN_OUT`, `VAR_TEMP`, `END_VAR`, `IF`, `THEN`, `ELSIF`, `ELSE`, `END_IF`, `RETURN`, `TRUE`, `FALSE`, `AND`, `OR`, `NOT`, `XOR`, `MOD`.
- **Fuera del subset:** `WHILE`, `END_WHILE`, `REPEAT`, `UNTIL`, `END_REPEAT`, `FOR`, `TO`, `BY`, `DO`, `END_FOR`, `CASE`, `OF`, `END_CASE`, `GOTO`, `EXIT`, `CONTINUE`, `TYPE`, `END_TYPE`, `STRUCT`, `END_STRUCT`, `PROGRAM`, `END_PROGRAM`, `DATA_BLOCK`, `END_DATA_BLOCK`.

## 6. Fuera del contrato congelado / ampliaciones futuras

1. Las llamadas a función dentro de expresiones (`y := F(x);`) quedan fuera; una ampliación requiere otro perfil/versionado.
2. No se afirma que la sensibilidad a mayúsculas/minúsculas coincida con SCL de Siemens.
3. La gramática no ha sido contrastada con documentación Siemens de la versión objetivo; no hay compatibilidad Siemens afirmada.
4. No aceptar sintaxis adicional bajo el mismo `scl_subset_v1` sin revisión y decisión explícita del propietario.
