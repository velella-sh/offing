import platform

platform.java_ver(arg) # reported: call of platform.java_ver
platform.other(arg) # not reported: another name
note = "platform.java_ver is removed" # not reported: a string
