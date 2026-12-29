import importlib.abc

importlib.abc.ResourceReader # reported: reference of importlib.abc.ResourceReader
importlib.abc.Traversable # reported: reference of importlib.abc.Traversable
importlib.abc.TraversableResources # reported: reference of importlib.abc.TraversableResources
importlib.abc.other(arg) # not reported: another name
note = "importlib.abc.ResourceReader is removed" # not reported: a string
