import ast

ast.Bytes # reported: reference of ast.Bytes
ast.Ellipsis # reported: reference of ast.Ellipsis
ast.NameConstant # reported: reference of ast.NameConstant
ast.Num # reported: reference of ast.Num
ast.Str # reported: reference of ast.Str
ast.other(arg) # not reported: another name
note = "ast.Bytes is removed" # not reported: a string
