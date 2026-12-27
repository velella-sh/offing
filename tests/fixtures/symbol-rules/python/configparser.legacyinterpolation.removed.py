import configparser

configparser.LegacyInterpolation # reported: reference of configparser.LegacyInterpolation
configparser.other(arg) # not reported: another name
note = "configparser.LegacyInterpolation is removed" # not reported: a string
