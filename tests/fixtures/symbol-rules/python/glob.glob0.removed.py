import glob

glob.glob0(arg) # reported: call of glob.glob0
glob.glob1(arg) # reported: call of glob.glob1
glob.other(arg) # not reported: another name
note = "glob.glob0 is removed" # not reported: a string
