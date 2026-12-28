import typing

typing.no_type_check_decorator # reported: reference of typing.no_type_check_decorator
typing.other(arg) # not reported: another name
note = "typing.no_type_check_decorator is removed" # not reported: a string
