import pkgutil

pkgutil.get_loader(arg) # reported: call of pkgutil.get_loader
pkgutil.find_loader(arg) # reported: call of pkgutil.find_loader
pkgutil.other(arg) # not reported: another name
note = "pkgutil.get_loader is removed" # not reported: a string
