import sysconfig

sysconfig.is_python_build(check_home=value) # reported: option of sysconfig.is_python_build
sysconfig.is_python_build() # not reported: without the option
sysconfig.other(arg) # not reported: another name
note = "sysconfig.is_python_build is removed" # not reported: a string
