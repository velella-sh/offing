import importlib.abc

importlib.abc.Finder # reported: reference of importlib.abc.Finder
importlib.abc.other(arg) # not reported: another name
note = "importlib.abc.Finder is removed" # not reported: a string
