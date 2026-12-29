import pkgutil

pkgutil.ImpImporter # reported: reference of pkgutil.ImpImporter
pkgutil.ImpLoader # reported: reference of pkgutil.ImpLoader
pkgutil.other(arg) # not reported: another name
note = "pkgutil.ImpImporter is removed" # not reported: a string
