import argparse

argparse.BooleanOptionalAction(type=value) # reported: option of argparse.BooleanOptionalAction
argparse.BooleanOptionalAction() # not reported: without the option
argparse.BooleanOptionalAction(choices=value) # reported: option of argparse.BooleanOptionalAction
argparse.BooleanOptionalAction(metavar=value) # reported: option of argparse.BooleanOptionalAction
argparse.other(arg) # not reported: another name
note = "argparse.BooleanOptionalAction is removed" # not reported: a string
