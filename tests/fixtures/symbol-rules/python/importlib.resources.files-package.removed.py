import importlib.resources

importlib.resources.files(package=value) # reported: option of importlib.resources.files
importlib.resources.files() # not reported: without the option
importlib.resources.other(arg) # not reported: another name
note = "importlib.resources.files is removed" # not reported: a string
