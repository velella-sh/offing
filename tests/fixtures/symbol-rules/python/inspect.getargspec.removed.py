import inspect

inspect.getargspec(arg) # reported: call of inspect.getargspec
inspect.formatargspec(arg) # reported: call of inspect.formatargspec
inspect.Signature.from_builtin(arg) # reported: call of inspect.Signature.from_builtin
inspect.Signature.from_function(arg) # reported: call of inspect.Signature.from_function
inspect.other(arg) # not reported: another name
note = "inspect.getargspec is removed" # not reported: a string
