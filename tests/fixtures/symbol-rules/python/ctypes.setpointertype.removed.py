import ctypes

ctypes.SetPointerType(arg) # reported: call of ctypes.SetPointerType
ctypes.other(arg) # not reported: another name
note = "ctypes.SetPointerType is removed" # not reported: a string
